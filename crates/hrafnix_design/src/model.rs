use crate::common;
use crate::connection::{self, ConnectionSlots};
use crate::history::{self, History};
use crate::project::{Project, ProjectData};
use crate::{ConnectionSelection, DocumentHistory, DocumentStatus, HistoryStateId};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_domain::constant;
use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, ConnectionLine, ForegroundDecoration,
    Metadata, Position, Translations,
};
use hrafnix_domain::editable;
use hrafnix_domain::{minimum_version::MinimumVersion, port::PortType};
use hrafnix_files::cache::FileWriteMode;
use hrafnix_files::data::model::ModelFile;
use hrafnix_files::formats::model::model_file_exists;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageCategory};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use parking_lot::{Mutex, RwLock};
use std::sync::Arc;

/// One operation in a model edit. Operations see the results of earlier
/// operations in the same edit.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ModelOperation {
    /// Inserts a new component, rejecting an occupied ID.
    AddComponent(ComponentInstance),
    /// Replaces an existing component with the same ID.
    UpdateComponent(ComponentInstance),
    /// Renames an instance and rewrites its incident endpoints.
    RenameComponent {
        /// Current instance ID.
        id: ComponentKey,
        /// New instance ID.
        new_id: ComponentKey,
    },
    /// Removes a component and its incident connections.
    RemoveComponent(ComponentKey),
    /// Appends a connection with its supplied route, checking endpoints and duplicates.
    AddConnection(Connection),
    /// Replaces the bend points of a wire selected in the original snapshot.
    RerouteConnection {
        /// Wire selection from before the batch.
        selection: ConnectionSelection,
        /// Replacement bend points; empty clears the route.
        corner_points: Vec<Position>,
    },
    /// Removes exactly the selected wire from the original snapshot.
    RemoveSelectedConnection(ConnectionSelection),
    /// Removes the first connection matching the directed endpoints.
    RemoveConnection {
        /// Source component and port.
        from: (ComponentKey, PortKey),
        /// Destination component and port.
        to: (ComponentKey, PortKey),
    },
}

/// An ordered group of operations to record as one undoable user action.
#[derive(Debug, Clone)]
pub struct ModelEdit {
    /// Translation key for the action displayed in history.
    label_key: &'static str,
    /// Operations to apply in order.
    operations: Vec<ModelOperation>,
}

impl ModelEdit {
    /// Creates a batch with an action label key from the frontend's translation
    /// catalog (for example, `model_history_paste_selection`).
    #[must_use]
    pub const fn new(label_key: &'static str, operations: Vec<ModelOperation>) -> Self {
        Self {
            label_key,
            operations,
        }
    }
}

/// Values swapped by one model edit, retaining only affected fields.
#[derive(Debug, PartialEq)]
enum ModelChange {
    /// Descriptive metadata.
    Metadata(Metadata),
    /// Foreground decorations.
    Foreground(Vec<ForegroundDecoration>),
    /// Background decorations.
    Background(Vec<BackgroundDecoration>),
    /// Frozen global settings.
    GlobalSettings(GlobalObjectFrozen),
    /// Nested instances.
    Components(Vec<ComponentInstance>, &'static str),
    /// Connections.
    Connections(Vec<Connection>, &'static str),
    /// Source text and translations.
    Translations(Translations),
    /// Parameter definitions.
    Parameters(ParameterObjectDefinition),
    /// Variable definitions.
    Variables(VariableObjectDefinition),
    /// Several fields changed by one atomic command.
    Batch(Vec<Self>, &'static str),
}

impl ModelChange {
    /// Identifies the action independently of its current swap direction.
    const fn label_key(&self) -> &'static str {
        match self {
            Self::Metadata(_) => "model_history_edit_metadata",
            Self::Foreground(_) => "model_history_edit_foreground",
            Self::Background(_) => "model_history_edit_background",
            Self::GlobalSettings(_) => "model_history_edit_global_settings",
            Self::Translations(_) => "model_history_edit_translations",
            Self::Parameters(_) => "model_history_edit_parameters",
            Self::Variables(_) => "model_history_edit_variables",
            Self::Components(_, key) | Self::Connections(_, key) | Self::Batch(_, key) => key,
        }
    }
}

/// Shared constant model snapshots with an independent lock for each state field.
#[derive(Debug, Clone)]
pub(crate) struct ModelData {
    /// Serializes mutations, coherent snapshots, and saves across clones.
    history: Arc<Mutex<History<ModelChange>>>,
    /// Destination policy or last published version, shared across clones.
    destination: Arc<Mutex<FileWriteMode>>,
    /// Validated local filename used for persistence.
    file_name: Arc<Utf8PathBuf>,
    /// Forks exclusively create their destination on the first successful save.
    /// Shared project resources.
    project_data: ProjectData,
    /// Absolute path of the model file.
    file_path: Arc<Utf8PathBuf>,
    /// Hash of the initial snapshot, unaffected by edits.
    source_hash: [u8; 32],
    /// Descriptive metadata.
    metadata: Arc<RwLock<Metadata>>,
    /// Text and images in front of the model contents.
    foreground_decorations: Arc<RwLock<Vec<ForegroundDecoration>>>,
    /// Shapes behind the model contents.
    background_decorations: Arc<RwLock<Vec<BackgroundDecoration>>>,
    /// Frozen global settings, edited by thawing and merging back.
    global_settings: Arc<RwLock<GlobalObjectFrozen>>,
    /// Ordered immutable component instance snapshots.
    components: Arc<RwLock<Vec<ComponentInstance>>>,
    /// Directed connections and their drawing paths.
    connections: Arc<RwLock<Vec<Connection>>>,
    /// Source language and translated text.
    translations: Arc<RwLock<Translations>>,
    /// Ordered parameter definitions, including defaults and descriptions.
    parameter_definition: Arc<RwLock<ParameterObjectDefinition>>,
    /// Ordered variable definitions, including defaults and descriptions.
    variable_definition: Arc<RwLock<VariableObjectDefinition>>,
}

impl ModelData {
    /// Changes a selected original wire at its expected revision.
    fn edit_selected_connection<R>(
        &self,
        selection: ConnectionSelection,
        update: impl FnOnce(&mut Vec<Connection>, usize) -> Result<R, Message>,
        label: &'static str,
    ) -> Result<R, Message> {
        let mut history = self.history.lock();
        let index =
            selection.resolve(history.status().revision(), self.connections.read().len())?;
        history.try_edit(
            &self.connections,
            |wires| update(wires, index),
            |before| ModelChange::Connections(before, label),
        )
    }

    /// Applies staged operations atomically with one labeled undo entry.
    pub(crate) fn apply_edit(
        &self,
        expected_revision: u64,
        edit: ModelEdit,
    ) -> Result<bool, Message> {
        let mut history = self.history.lock();
        if history.status().revision() != expected_revision {
            return Err(Message::error_with_param(
                MessageCategory::Component,
                "model_edit_stale_revision",
                "revision",
                expected_revision.to_string(),
            ));
        }
        if edit.operations.is_empty() {
            return Ok(false);
        }
        let mut components = self.components();
        let mut connections = self.connections();
        let mut slots = ConnectionSlots::new(connections.len());
        for operation in edit.operations {
            match operation {
                ModelOperation::AddComponent(component) => {
                    self.insert_instance(
                        &self.foreground_decorations.read(),
                        &self.background_decorations.read(),
                        &mut components,
                        component,
                    )?;
                }
                ModelOperation::UpdateComponent(component) => {
                    let index = self.replace_instance(&mut components, component)?;
                    if let Some(updated) = components.get(index) {
                        slots.remove_dangling(&mut connections, updated);
                    }
                }
                ModelOperation::RenameComponent { id, new_id } => {
                    self.rename_instance(
                        &self.foreground_decorations.read(),
                        &self.background_decorations.read(),
                        &mut components,
                        &mut connections,
                        &id,
                        new_id,
                    )?;
                }
                ModelOperation::RemoveComponent(id) => {
                    let index =
                        common::component_index(&components, &id, "model_component_not_found")?;
                    components.remove(index);
                    slots.remove_incident(&mut connections, &id);
                }
                ModelOperation::AddConnection(connection) => {
                    let (from_type, to_type) =
                        Self::connection_port_types(&components, &connection)?;
                    common::add_connection(
                        &mut connections,
                        connection,
                        from_type,
                        to_type,
                        self.shared_string_store(),
                    )?;
                }
                ModelOperation::RemoveConnection { from, to } => {
                    let index = common::first_connection_index(
                        &connections,
                        (&from.0, &from.1),
                        (&to.0, &to.1),
                        "model_connection_not_found",
                    )?;
                    slots.remove(index);
                    connections.remove(index);
                }
                ModelOperation::RerouteConnection {
                    selection,
                    corner_points,
                } => {
                    let index = slots.resolve(selection, expected_revision)?;
                    connection::reroute(&mut connections, index, corner_points)?;
                }
                ModelOperation::RemoveSelectedConnection(selection) => {
                    let index = slots.resolve(selection, expected_revision)?;
                    slots.remove(index);
                    connections.remove(index);
                }
            }
        }
        let changed_components = *self.components.read() != components;
        let changed_connections = *self.connections.read() != connections;
        let change = match (changed_components, changed_connections) {
            (false, false) => return Ok(false),
            (true, false) => ModelChange::Components(components, edit.label_key),
            (false, true) => ModelChange::Connections(connections, edit.label_key),
            (true, true) => ModelChange::Batch(
                vec![
                    ModelChange::Components(components, edit.label_key),
                    ModelChange::Connections(connections, edit.label_key),
                ],
                edit.label_key,
            ),
        };
        history.record(self.swap_change(change));
        Ok(true)
    }

    /// Updates the selected route only at the expected document revision.
    pub(crate) fn update_connection(
        &self,
        from: (&ComponentKey, &PortKey),
        to: (&ComponentKey, &PortKey),
        index: Option<usize>,
        expected_revision: u64,
        corner_points: Vec<Position>,
    ) -> Result<(), Message> {
        let mut history = self.history.lock();
        if history.status().revision() != expected_revision {
            return Err(Message::error_with_param(
                MessageCategory::Component,
                "model_connection_stale_revision",
                "revision",
                expected_revision.to_string(),
            ));
        }
        let matches = |wire: &Connection| common::connection_matches(wire, from, to);
        let mut connections = self.connections.write();
        let index = if let Some(index) = index {
            let wire = connections.get(index).ok_or_else(|| {
                common::connection_index_out_of_bounds(
                    index,
                    "model_connection_index_out_of_bounds",
                )
            })?;
            if !matches(wire) {
                return Err(Message::error_with_param(
                    MessageCategory::Component,
                    "model_connection_index_endpoint_mismatch",
                    "index",
                    index.to_string(),
                ));
            }
            index
        } else {
            let mut candidates = connections
                .iter()
                .enumerate()
                .filter(|(_, wire)| matches(wire));
            let (index, _) = candidates.next().ok_or_else(|| {
                common::connection_endpoint_error(from, to, "model_connection_not_found")
            })?;
            if candidates.next().is_some() {
                return Err(common::connection_endpoint_error(
                    from,
                    to,
                    "model_connection_ambiguous",
                ));
            }
            index
        };
        let before = connections.clone();
        connection::reroute(&mut connections, index, corner_points)?;
        if *connections != before {
            history.record(ModelChange::Connections(
                before,
                "model_history_update_connection",
            ));
        }
        Ok(())
    }

    /// Samples reachable history states and their action labels.
    pub(crate) fn history(&self) -> DocumentHistory {
        self.history.lock().snapshot(ModelChange::label_key)
    }

    /// Navigates atomically, rejecting unavailable history destinations.
    fn navigate_history(&self, target: HistoryStateId, undo: bool) -> Result<bool, Message> {
        self.history
            .lock()
            .navigate(target, undo, |change| self.swap_change(change))
            .ok_or_else(|| {
                Message::error_with_param(
                    MessageCategory::Component,
                    if undo {
                        "model_history_undo_target_unavailable"
                    } else {
                        "model_history_redo_target_unavailable"
                    },
                    "revision",
                    target.creation_revision().to_string(),
                )
            })
    }

    /// Initializes editable state from a file snapshot at a validated filename.
    fn from_file(project_data: ProjectData, file_name: &Utf8Path, file: &ModelFile) -> Self {
        Self {
            history: Arc::new(Mutex::new(History::new())),
            destination: Arc::new(Mutex::new(FileWriteMode::Replace)),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.models_dir().join(file_name)),
            source_hash: file.file_hash(),
            metadata: Arc::new(RwLock::new(file.metadata().into())),
            foreground_decorations: Arc::new(RwLock::new(file.foreground_decorations().to_vec())),
            background_decorations: Arc::new(RwLock::new(file.background_decorations().to_vec())),
            global_settings: Arc::new(RwLock::new(file.global_settings().clone())),
            components: Arc::new(RwLock::new(
                file.components().iter().map(Into::into).collect(),
            )),
            connections: Arc::new(RwLock::new(
                file.connections().iter().map(Into::into).collect(),
            )),
            translations: Arc::new(RwLock::new(file.translations().into())),
            parameter_definition: Arc::new(RwLock::new(file.parameter_definition().clone())),
            variable_definition: Arc::new(RwLock::new(file.variable_definition().clone())),
            project_data,
        }
    }

    /// Detaches coherent document state and history while sharing project resources.
    ///
    /// # Errors
    ///
    /// Rejects invalid filenames and the current destination without accessing disk.
    pub(crate) fn fork(&self, file_name: &Utf8Path) -> Result<Self, Message> {
        hrafnix_files::formats::model::validate_file_name(file_name)?;
        common::ensure_fork_destination(&self.file_name, file_name)?;
        let _history = self.history.lock();
        Ok(Self {
            history: Arc::new(Mutex::new(History::unsaved())),
            destination: Arc::new(Mutex::new(FileWriteMode::Create)),
            file_name: Arc::new(file_name.to_owned()),
            project_data: self.project_data.clone(),
            file_path: Arc::new(self.project_data.models_dir().join(file_name)),
            source_hash: self.source_hash,
            metadata: Arc::new(RwLock::new(self.metadata())),
            foreground_decorations: Arc::new(RwLock::new(self.foreground_decorations())),
            background_decorations: Arc::new(RwLock::new(self.background_decorations())),
            global_settings: Arc::new(RwLock::new(self.global_settings())),
            components: Arc::new(RwLock::new(self.components())),
            connections: Arc::new(RwLock::new(self.connections())),
            translations: Arc::new(RwLock::new(self.translations())),
            parameter_definition: Arc::new(RwLock::new(self.parameter_definition())),
            variable_definition: Arc::new(RwLock::new(self.variable_definition())),
        })
    }

    /// Copies only document data into the target project, without reading or writing files.
    ///
    /// # Errors
    ///
    /// Returns the standard localized error for an invalid destination filename.
    pub(crate) fn copy_to_project(
        &self,
        project_data: ProjectData,
        file_name: &Utf8Path,
    ) -> Result<Self, Message> {
        hrafnix_files::formats::model::validate_file_name(file_name)?;
        let mut snapshot = self.snapshot_with_status().1;
        snapshot.launder(project_data.shared_string_store());
        Ok(Self {
            history: Arc::new(Mutex::new(History::unsaved())),
            destination: Arc::new(Mutex::new(FileWriteMode::Replace)),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.models_dir().join(file_name)),
            source_hash: self.source_hash,
            metadata: Arc::new(RwLock::new(snapshot.metadata().clone())),
            foreground_decorations: Arc::new(RwLock::new(
                snapshot.foreground_decorations().to_vec(),
            )),
            background_decorations: Arc::new(RwLock::new(
                snapshot.background_decorations().to_vec(),
            )),
            global_settings: Arc::new(RwLock::new(snapshot.global_settings().clone())),
            components: Arc::new(RwLock::new(snapshot.components().to_vec())),
            connections: Arc::new(RwLock::new(snapshot.connections().to_vec())),
            translations: Arc::new(RwLock::new(snapshot.translations().clone())),
            parameter_definition: Arc::new(RwLock::new(snapshot.parameter_definition().clone())),
            variable_definition: Arc::new(RwLock::new(snapshot.variable_definition().clone())),
            project_data,
        })
    }

    /// Returns the absolute document destination.
    #[must_use]
    pub(crate) fn file_path(&self) -> &Utf8Path {
        self.file_path.as_path()
    }

    /// Returns the initial snapshot's hash.
    #[must_use]
    pub(crate) const fn source_hash(&self) -> [u8; 32] {
        self.source_hash
    }

    /// Returns the project's shared string store for interning edited values.
    #[must_use]
    pub(crate) const fn shared_string_store(&self) -> &SharedStringStore {
        self.project_data.shared_string_store()
    }

    /// Returns a detached descriptive metadata snapshot.
    #[must_use]
    pub(crate) fn metadata(&self) -> Metadata {
        self.metadata.read().clone()
    }

    /// Replaces descriptive metadata with a constant snapshot.
    pub(crate) fn set_metadata(&self, mut metadata: Metadata) {
        metadata.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.metadata,
            |value| *value = metadata,
            ModelChange::Metadata,
        );
    }

    /// Returns the model's display name.
    #[must_use]
    pub(crate) fn name(&self) -> ShareableString {
        self.metadata.read().display_name().clone()
    }

    /// Sets the display name without changing other metadata fields.
    pub(crate) fn set_name<S: Into<ShareableString>>(&self, name: S) {
        let name = name.into();
        self.update_metadata(|metadata| metadata.set_display_name(name));
    }

    /// Returns the model's description.
    #[must_use]
    pub(crate) fn description(&self) -> ShareableString {
        self.metadata.read().description().clone()
    }

    /// Sets the description without changing other metadata fields.
    pub(crate) fn set_description<S: Into<ShareableString>>(&self, description: S) {
        let description = description.into();
        self.update_metadata(|metadata| metadata.set_description(description));
    }

    /// Returns the model's author.
    #[must_use]
    pub(crate) fn author(&self) -> ShareableString {
        self.metadata.read().author().clone()
    }

    /// Sets the author without changing other metadata fields.
    pub(crate) fn set_author<S: Into<ShareableString>>(&self, author: S) {
        let author = author.into();
        self.update_metadata(|metadata| metadata.set_author(author));
    }

    /// Returns the model metadata's minimum Hrafnix version requirement.
    ///
    /// Recomputed from child component requirements when constructing a [`ModelFile`] on save.
    #[must_use]
    pub(crate) fn minimum_version(&self) -> MinimumVersion {
        self.metadata.read().minimum_version()
    }

    /// Publishes a constant snapshot while holding the lock across a metadata edit.
    fn update_metadata(&self, update: impl FnOnce(&mut editable::Metadata)) {
        self.history.lock().edit(
            &self.metadata,
            |metadata| {
                common::update_metadata(metadata, self.shared_string_store(), update);
            },
            ModelChange::Metadata,
        );
    }

    /// Returns detached foreground decoration snapshots.
    #[must_use]
    pub(crate) fn foreground_decorations(&self) -> Vec<ForegroundDecoration> {
        self.foreground_decorations.read().clone()
    }

    /// Returns one detached foreground decoration snapshot by its unique ID.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous.
    pub(crate) fn foreground_decoration(&self, id: &str) -> Result<ForegroundDecoration, Message> {
        let decorations = self.foreground_decorations.read();
        let index =
            common::decoration_index(&decorations, id, "model_foreground_decoration_not_found")?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "model_foreground_decoration_not_found")
        })
    }

    /// Inserts one foreground decoration without colliding with any document object ID.
    pub(crate) fn add_foreground_decoration(
        &self,
        mut decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.edit(
            "model_history_edit_foreground",
            || {
                vec![ModelChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                let mut foreground = self.foreground_decorations.write();
                let background = self.background_decorations.read();
                let components = self.components.read();
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &[],
                    decoration.id().as_str(),
                )?;
                decoration.launder(self.shared_string_store());
                foreground.push(decoration);
                Ok(())
            },
        )
    }

    /// Replaces only the foreground decoration matching the snapshot's ID.
    pub(crate) fn update_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.edit(
            "model_history_edit_foreground",
            || {
                vec![ModelChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                common::update_decoration(
                    &mut self.foreground_decorations.write(),
                    decoration,
                    self.shared_string_store(),
                    "model_foreground_decoration_not_found",
                )
            },
        )
    }

    /// Renames a foreground decoration ID without colliding with any document object ID.
    pub(crate) fn rename_foreground_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        self.edit(
            "model_history_edit_foreground",
            || {
                vec![ModelChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                let mut foreground = self.foreground_decorations.write();
                let background = self.background_decorations.read();
                let components = self.components.read();
                let index = common::decoration_index(
                    &foreground,
                    id,
                    "model_foreground_decoration_not_found",
                )?;
                if id == new_id.as_str() {
                    return Ok(());
                }
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &[],
                    new_id.as_str(),
                )?;
                let existing = foreground.get_mut(index).ok_or_else(|| {
                    common::decoration_not_found(id, "model_foreground_decoration_not_found")
                })?;
                let new_id = self.shared_string_store().launder(&new_id);
                *existing = common::DecorationItem::with_id(existing, new_id);
                Ok(())
            },
        )
    }

    /// Removes and returns one foreground decoration by its unique ID.
    pub(crate) fn remove_foreground_decoration(
        &self,
        id: &str,
    ) -> Result<ForegroundDecoration, Message> {
        self.edit(
            "model_history_edit_foreground",
            || {
                vec![ModelChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                common::remove_decoration(
                    &mut self.foreground_decorations.write(),
                    id,
                    "model_foreground_decoration_not_found",
                )
            },
        )
    }

    /// Replaces foreground decorations with constant snapshots.
    pub(crate) fn set_foreground_decorations(&self, mut decorations: Vec<ForegroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.foreground_decorations,
            |value| *value = decorations,
            ModelChange::Foreground,
        );
    }

    /// Returns detached background decoration snapshots.
    #[must_use]
    pub(crate) fn background_decorations(&self) -> Vec<BackgroundDecoration> {
        self.background_decorations.read().clone()
    }

    /// Returns one detached background decoration snapshot by its unique ID.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous.
    pub(crate) fn background_decoration(&self, id: &str) -> Result<BackgroundDecoration, Message> {
        let decorations = self.background_decorations.read();
        let index =
            common::decoration_index(&decorations, id, "model_background_decoration_not_found")?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "model_background_decoration_not_found")
        })
    }

    /// Inserts one background decoration without colliding with any document object ID.
    pub(crate) fn add_background_decoration(
        &self,
        mut decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.edit(
            "model_history_edit_background",
            || {
                vec![ModelChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                let foreground = self.foreground_decorations.read();
                let mut background = self.background_decorations.write();
                let components = self.components.read();
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &[],
                    decoration.id().as_str(),
                )?;
                decoration.launder(self.shared_string_store());
                background.push(decoration);
                Ok(())
            },
        )
    }

    /// Replaces only the background decoration matching the snapshot's ID.
    pub(crate) fn update_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.edit(
            "model_history_edit_background",
            || {
                vec![ModelChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                common::update_decoration(
                    &mut self.background_decorations.write(),
                    decoration,
                    self.shared_string_store(),
                    "model_background_decoration_not_found",
                )
            },
        )
    }

    /// Renames a background decoration ID without colliding with any document object ID.
    pub(crate) fn rename_background_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        self.edit(
            "model_history_edit_background",
            || {
                vec![ModelChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                let foreground = self.foreground_decorations.read();
                let mut background = self.background_decorations.write();
                let components = self.components.read();
                let index = common::decoration_index(
                    &background,
                    id,
                    "model_background_decoration_not_found",
                )?;
                if id == new_id.as_str() {
                    return Ok(());
                }
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &[],
                    new_id.as_str(),
                )?;
                let existing = background.get_mut(index).ok_or_else(|| {
                    common::decoration_not_found(id, "model_background_decoration_not_found")
                })?;
                let new_id = self.shared_string_store().launder(&new_id);
                *existing = common::DecorationItem::with_id(existing, new_id);
                Ok(())
            },
        )
    }

    /// Removes and returns one background decoration by its unique ID.
    pub(crate) fn remove_background_decoration(
        &self,
        id: &str,
    ) -> Result<BackgroundDecoration, Message> {
        self.edit(
            "model_history_edit_background",
            || {
                vec![ModelChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                common::remove_decoration(
                    &mut self.background_decorations.write(),
                    id,
                    "model_background_decoration_not_found",
                )
            },
        )
    }

    /// Replaces background decorations with constant snapshots.
    pub(crate) fn set_background_decorations(&self, mut decorations: Vec<BackgroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.background_decorations,
            |value| *value = decorations,
            ModelChange::Background,
        );
    }

    /// Returns a detached frozen global settings snapshot.
    #[must_use]
    pub(crate) fn global_settings(&self) -> GlobalObjectFrozen {
        self.global_settings.read().clone()
    }

    /// Replaces the complete frozen settings schema and values as one edit.
    pub(crate) fn set_global_settings(&self, mut settings: GlobalObjectFrozen) {
        settings.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.global_settings,
            |value| *value = settings,
            ModelChange::GlobalSettings,
        );
    }

    /// Merges compatible frozen global edits while preserving current definitions.
    ///
    /// Thaw a copy with [`GlobalObjectFrozen::thaw`], edit and freeze it, then
    /// pass it here. Uses [`GlobalObjectFrozen::merge_from`].
    pub(crate) fn merge_global_settings(&self, settings: &GlobalObjectFrozen) {
        self.history.lock().edit(
            &self.global_settings,
            |value| {
                value.merge_from(settings);
                value.launder(self.shared_string_store());
            },
            ModelChange::GlobalSettings,
        );
    }

    /// Returns detached component instance snapshots.
    #[must_use]
    pub(crate) fn components(&self) -> Vec<ComponentInstance> {
        self.components.read().clone()
    }

    /// Returns one detached component snapshot by its unique ID.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous.
    pub(crate) fn component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        let components = self.components.read();
        let index = common::component_index(&components, id, "model_component_not_found")?;
        components
            .get(index)
            .cloned()
            .ok_or_else(|| common::component_not_found(id, "model_component_not_found"))
    }

    /// Replaces only the component matching the snapshot's ID and removes its
    /// connections whose port no longer exists.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous, without modifying state.
    pub(crate) fn update_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.edit(
            "model_history_update_component",
            || {
                vec![
                    ModelChange::Components(
                        self.components.read().clone(),
                        "model_history_update_component",
                    ),
                    ModelChange::Connections(
                        self.connections.read().clone(),
                        "model_history_update_component",
                    ),
                ]
            },
            || {
                let mut components = self.components.write();
                let mut connections = self.connections.write();
                let index = self.replace_instance(&mut components, component)?;
                if let Some(updated) = components.get(index) {
                    common::remove_dangling_connections(&mut connections, updated);
                }
                Ok(())
            },
        )
    }

    /// Replaces a uniquely identified component and returns its index.
    fn replace_instance(
        &self,
        components: &mut [ComponentInstance],
        mut component: ComponentInstance,
    ) -> Result<usize, Message> {
        let index =
            common::component_index(components, component.id(), "model_component_not_found")?;
        let existing = components.get_mut(index).ok_or_else(|| {
            common::component_not_found(component.id(), "model_component_not_found")
        })?;
        component.launder(self.shared_string_store());
        *existing = component;
        Ok(index)
    }

    /// Replaces component instances with constant snapshots.
    pub(crate) fn set_components(&self, mut components: Vec<ComponentInstance>) {
        for component in &mut components {
            component.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.components,
            |value| *value = components,
            |before| ModelChange::Components(before, "model_history_replace_components"),
        );
    }

    /// Returns detached connection snapshots.
    #[must_use]
    pub(crate) fn connections(&self) -> Vec<Connection> {
        self.connections.read().clone()
    }

    /// Appends an interned connection after atomically checking duplicate endpoints.
    ///
    /// # Errors
    ///
    /// Returns a localized error for missing or ambiguous endpoints, or a duplicate
    /// pair unless either endpoint is an input multiport. Does not modify state on error.
    pub(crate) fn add_connection(
        &self,
        from_component: ComponentKey,
        from_port: PortKey,
        to_component: ComponentKey,
        to_port: PortKey,
    ) -> Result<usize, Message> {
        self.edit(
            "model_history_add_connection",
            || {
                vec![ModelChange::Connections(
                    self.connections.read().clone(),
                    "model_history_add_connection",
                )]
            },
            || {
                // Keep endpoint types stable through the duplicate check and append.
                let components = self.components.read();
                let connection = Connection::new(
                    from_component,
                    from_port,
                    to_component,
                    to_port,
                    ConnectionLine::new(Vec::new()),
                );
                let (from_type, to_type) = Self::connection_port_types(&components, &connection)?;
                common::add_connection(
                    &mut self.connections.write(),
                    connection,
                    from_type,
                    to_type,
                    self.shared_string_store(),
                )
            },
        )
    }

    /// Resolves both endpoint types against the supplied component state.
    fn connection_port_types(
        components: &[ComponentInstance],
        connection: &Connection,
    ) -> Result<(PortType, PortType), Message> {
        let resolve = |id, port| {
            common::connection_port_type(
                components,
                &[],
                &[],
                id,
                port,
                "model_component_not_found",
            )
        };
        Ok((
            resolve(connection.from_component(), connection.from_port())?,
            resolve(connection.to_component(), connection.to_port())?,
        ))
    }

    /// Removes and returns only the first connection matching all four directed endpoint IDs.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists, without modifying state.
    pub(crate) fn remove_connection(
        &self,
        from_component: &ComponentKey,
        from_port: &PortKey,
        to_component: &ComponentKey,
        to_port: &PortKey,
    ) -> Result<Connection, Message> {
        self.edit(
            "model_history_remove_connection",
            || {
                vec![ModelChange::Connections(
                    self.connections.read().clone(),
                    "model_history_remove_connection",
                )]
            },
            || {
                common::remove_connection(
                    &mut self.connections.write(),
                    from_component,
                    from_port,
                    to_component,
                    to_port,
                    "model_connection_not_found",
                )
            },
        )
    }

    /// Returns one detached connection snapshot by its current list index.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the index is out of bounds.
    pub(crate) fn connection(&self, index: usize) -> Result<Connection, Message> {
        self.connections.read().get(index).cloned().ok_or_else(|| {
            common::connection_index_out_of_bounds(index, "model_connection_index_out_of_bounds")
        })
    }

    /// Replaces connections with constant snapshots.
    pub(crate) fn set_connections(&self, mut connections: Vec<Connection>) {
        for connection in &mut connections {
            connection.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.connections,
            |value| *value = connections,
            |before| ModelChange::Connections(before, "model_history_replace_connections"),
        );
    }

    /// Returns a detached translations snapshot.
    #[must_use]
    pub(crate) fn translations(&self) -> Translations {
        self.translations.read().clone()
    }

    /// Replaces translations with a constant snapshot.
    pub(crate) fn set_translations(&self, mut translations: Translations) {
        translations.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.translations,
            |value| *value = translations,
            ModelChange::Translations,
        );
    }

    /// Returns a detached parameter definition snapshot.
    #[must_use]
    pub(crate) fn parameter_definition(&self) -> ParameterObjectDefinition {
        self.parameter_definition.read().clone()
    }

    /// Replaces parameter definitions with a definition snapshot.
    pub(crate) fn set_parameter_definition(&self, mut definition: ParameterObjectDefinition) {
        definition.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.parameter_definition,
            |value| *value = definition,
            ModelChange::Parameters,
        );
    }

    /// Returns a detached variable definition snapshot.
    #[must_use]
    pub(crate) fn variable_definition(&self) -> VariableObjectDefinition {
        self.variable_definition.read().clone()
    }

    /// Replaces variable definitions with a definition snapshot.
    pub(crate) fn set_variable_definition(&self, mut definition: VariableObjectDefinition) {
        definition.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.variable_definition,
            |value| *value = definition,
            ModelChange::Variables,
        );
    }

    /// Returns a coherent snapshot of the current editing state.
    pub(crate) fn snapshot(&self) -> constant::Model {
        let _history = self.history.lock();
        self.snapshot_locked()
    }

    /// Returns all current values; callers must hold the mutation lock.
    fn snapshot_locked(&self) -> constant::Model {
        constant::Model::new(
            self.metadata(),
            self.foreground_decorations(),
            self.background_decorations(),
            self.global_settings(),
            self.components(),
            self.connections(),
            self.translations(),
            self.parameter_definition(),
            self.variable_definition(),
        )
    }

    /// Saves exactly one coherent editing state through the project's write-through cache.
    pub(crate) fn save(&self, overwrite: bool) -> Result<(), MessageCollector> {
        let mut history = self.history.lock();
        let mut destination = self.destination.lock();
        let file = ModelFile::from(&self.snapshot_locked());
        file.validate_for_write()?;
        let mode = if overwrite && *destination != FileWriteMode::Create {
            FileWriteMode::Replace
        } else {
            *destination
        };
        if !matches!(mode, FileWriteMode::IfUnchanged(_))
            && (overwrite || !history.has_saved_state())
        {
            common::create_document_directory(&self.project_data.models_dir())?;
        }
        let version = match self.project_data.file_cache().write_model_file_mode(
            file,
            self.project_data.working_directory(),
            &self.file_name,
            mode,
        ) {
            Ok(version) => version,
            Err(failure) => {
                if let Some(version) = failure.published_version {
                    *destination = FileWriteMode::IfUnchanged(version);
                }
                return Err(failure.error);
            }
        };
        *destination = FileWriteMode::IfUnchanged(version);
        history.mark_saved();
        Ok(())
    }

    /// Inserts one instance without implicitly replacing an existing identifier.
    pub(crate) fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.edit(
            "model_history_add_component",
            || {
                vec![ModelChange::Components(
                    self.components.read().clone(),
                    "model_history_add_component",
                )]
            },
            || {
                let foreground = self.foreground_decorations.read();
                let background = self.background_decorations.read();
                self.insert_instance(
                    &foreground,
                    &background,
                    &mut self.components.write(),
                    component,
                )
            },
        )
    }

    /// Checks and interns a component before inserting it.
    fn insert_instance(
        &self,
        foreground: &[ForegroundDecoration],
        background: &[BackgroundDecoration],
        components: &mut Vec<ComponentInstance>,
        mut component: ComponentInstance,
    ) -> Result<(), Message> {
        common::ensure_component_id_available(
            foreground,
            background,
            components,
            &[],
            component.id(),
        )?;
        component.launder(self.shared_string_store());
        components.push(component);
        Ok(())
    }

    /// Renames an instance and its connection endpoints atomically.
    pub(crate) fn rename_component(
        &self,
        id: &ComponentKey,
        new_id: ComponentKey,
    ) -> Result<(), Message> {
        self.edit(
            "model_history_rename_component",
            || {
                vec![
                    ModelChange::Components(
                        self.components.read().clone(),
                        "model_history_rename_component",
                    ),
                    ModelChange::Connections(
                        self.connections.read().clone(),
                        "model_history_rename_component",
                    ),
                ]
            },
            || {
                let foreground = self.foreground_decorations.read();
                let background = self.background_decorations.read();
                let mut components = self.components.write();
                let mut connections = self.connections.write();
                self.rename_instance(
                    &foreground,
                    &background,
                    &mut components,
                    &mut connections,
                    id,
                    new_id,
                )
            },
        )
    }

    /// Renames an instance without moving its wires.
    fn rename_instance(
        &self,
        foreground: &[ForegroundDecoration],
        background: &[BackgroundDecoration],
        components: &mut [ComponentInstance],
        connections: &mut [Connection],
        id: &ComponentKey,
        mut new_id: ComponentKey,
    ) -> Result<(), Message> {
        let index = common::component_index(components, id, "model_component_not_found")?;
        if id == &new_id {
            return Ok(());
        }
        common::ensure_component_id_available(foreground, background, components, &[], &new_id)?;
        let instance = components
            .get_mut(index)
            .ok_or_else(|| common::component_not_found(id, "model_component_not_found"))?;
        new_id.launder(self.shared_string_store());
        let mut component: editable::ComponentInstance = instance.clone().into();
        component.set_id(new_id.clone());
        *instance = component.into();
        common::rename_connection_node(connections, id, &new_id);
        Ok(())
    }

    /// Removes an instance and all its incident connections atomically.
    pub(crate) fn remove_component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        self.edit(
            "model_history_remove_component",
            || {
                vec![
                    ModelChange::Components(
                        self.components.read().clone(),
                        "model_history_remove_component",
                    ),
                    ModelChange::Connections(
                        self.connections.read().clone(),
                        "model_history_remove_component",
                    ),
                ]
            },
            || {
                let mut components = self.components.write();
                let index = common::component_index(&components, id, "model_component_not_found")?;
                let mut connections = self.connections.write();
                let removed = components.remove(index);
                Self::remove_incident_connections(&mut connections, id);
                Ok(removed)
            },
        )
    }

    /// Removes all incoming and outgoing connections of an instance.
    fn remove_incident_connections(connections: &mut Vec<Connection>, id: &ComponentKey) {
        connections.retain(|wire| wire.from_component() != id && wire.to_component() != id);
    }
    /// Returns a coherent snapshot paired with its history status.
    pub(crate) fn snapshot_with_status(&self) -> (DocumentStatus, constant::Model) {
        let history = self.history.lock();
        (history.status(), self.snapshot_locked())
    }

    /// Swaps a retained command without recording another edit.
    fn swap_change(&self, change: ModelChange) -> ModelChange {
        match change {
            ModelChange::Batch(changes, key) => ModelChange::Batch(
                changes
                    .into_iter()
                    .map(|change| self.swap_change(change))
                    .collect(),
                key,
            ),
            ModelChange::Metadata(value) => {
                ModelChange::Metadata(history::swap(&self.metadata, value))
            }
            ModelChange::Foreground(value) => {
                ModelChange::Foreground(history::swap(&self.foreground_decorations, value))
            }
            ModelChange::Background(value) => {
                ModelChange::Background(history::swap(&self.background_decorations, value))
            }
            ModelChange::GlobalSettings(value) => {
                ModelChange::GlobalSettings(history::swap(&self.global_settings, value))
            }
            ModelChange::Components(value, key) => {
                ModelChange::Components(history::swap(&self.components, value), key)
            }
            ModelChange::Connections(value, key) => {
                ModelChange::Connections(history::swap(&self.connections, value), key)
            }
            ModelChange::Translations(value) => {
                ModelChange::Translations(history::swap(&self.translations, value))
            }
            ModelChange::Parameters(value) => {
                ModelChange::Parameters(history::swap(&self.parameter_definition, value))
            }
            ModelChange::Variables(value) => {
                ModelChange::Variables(history::swap(&self.variable_definition, value))
            }
        }
    }

    /// Returns coherent frontend-visible history status.
    pub(crate) fn status(&self) -> DocumentStatus {
        self.history.lock().status()
    }

    /// Undoes one retained command.
    pub(crate) fn undo(&self) -> bool {
        self.history.lock().undo(|change| self.swap_change(change))
    }

    /// Redoes one retained command.
    pub(crate) fn redo(&self) -> bool {
        self.history.lock().redo(|change| self.swap_change(change))
    }

    /// Records only changed fields, treating a multi-field command as one undo step.
    fn edit<R>(
        &self,
        label: &'static str,
        capture: impl Fn() -> Vec<ModelChange>,
        update: impl FnOnce() -> R,
    ) -> R {
        let mut history = self.history.lock();
        let before = capture();
        let result = update();
        let changes: Vec<_> = before
            .into_iter()
            .zip(capture())
            .filter_map(|(before, after)| (before != after).then_some(before))
            .collect();
        if !changes.is_empty() {
            history.record(ModelChange::Batch(changes, label));
        }
        result
    }
}

/// Top-level interface to an open simulation model and its shared resources.
///
/// Clones share edits, revisions, and up to 100 undoable commands.
/// Fields have independent read locks; commands and coherent snapshots are serialized.
/// Separate getter calls are not a transaction; use [`Self::snapshot`]
/// for a coherent frontend view. No lock guards escape this interface.
/// Use [`Self::fork`] instead of [`Clone::clone`] for independent editing state.
///
/// Loading checks filenames and schema but does not run full semantic or canvas
/// validation, so invalid documents can be opened and repaired. Bulk `set_*` methods
/// publish snapshots without validating the document or repairing related fields.
/// Single-item commands check their documented preconditions, not the entire document.
/// Use [`Self::validate`] for full validation. [`Self::save`] rejects write-scope
/// semantic and canvas errors, but allows unsatisfied required connections.
///
/// Stored values are constant snapshots. Edit a separate copy, convert it back,
/// and apply it through a setter:
///
/// ```
/// use hrafnix_design::model::Model;
/// use hrafnix_domain::editable;
///
/// fn rename(model: &Model) {
///     let mut metadata: editable::Metadata = model.metadata().into();
///     metadata.set_display_name("Edited".into());
///     model.set_metadata(metadata.into());
/// }
/// ```
///
/// Editable values cannot be stored directly:
///
/// ```compile_fail
/// use hrafnix_design::model::Model;
/// use hrafnix_domain::editable;
///
/// fn apply(model: &Model, metadata: editable::Metadata) {
///     model.set_metadata(metadata);
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Model {
    /// Shared, independently lockable model state.
    data: ModelData,
}

impl Model {
    /// Saves with explicit replacement, while forks still exclusively create their first file.
    ///
    /// # Errors
    ///
    /// Returns validation or I/O diagnostics.
    pub fn save_overwriting(&self) -> Result<(), MessageCollector> {
        self.data.save(true)
    }

    /// Applies an edit or navigates history atomically.
    ///
    /// # Errors
    ///
    /// Rejects stale revisions, invalid edits, or unavailable destinations without changes.
    pub fn apply_edit(&self, expected_revision: u64, edit: ModelEdit) -> Result<bool, Message> {
        self.data.apply_edit(expected_revision, edit)
    }

    /// Lists reachable undo and redo states with their action labels.
    #[must_use]
    pub fn history(&self) -> DocumentHistory {
        self.data.history()
    }

    /// Undoes through the selected reachable history state.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the destination is not reachable.
    pub fn undo_to(&self, target: HistoryStateId) -> Result<bool, Message> {
        self.data.navigate_history(target, true)
    }

    /// Redoes through the selected reachable history state.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the destination is not reachable.
    pub fn redo_to(&self, target: HistoryStateId) -> Result<bool, Message> {
        self.data.navigate_history(target, false)
    }

    /// Copies document data into an independent handle owned by `project`.
    ///
    /// Performs no file/cache I/O and does not inspect or merge an existing destination.
    /// Strings use the target project's store. The copy starts dirty at revision zero
    /// with empty history. Saving creates or replaces the target file outright.
    /// Nested references and expressions are unchanged; assets and project metadata
    /// are not copied. Original source hashes remain available.
    ///
    /// # Errors
    ///
    /// Returns a localized error for an invalid single `.hxm` destination filename.
    pub fn copy_to_project(
        &self,
        project: &Project,
        file_name: &Utf8Path,
    ) -> Result<Self, Message> {
        Ok(Self {
            data: self
                .data
                .copy_to_project(project.data().clone(), file_name)?,
        })
    }

    /// Copies coherent state into an independently editable, unsaved model.
    ///
    /// Requires a different single `.hxm` filename in the same project. No disk
    /// or cache access occurs. The fork is dirty at revision zero with empty history.
    /// Its first save exclusively creates the destination; later saves update it.
    /// Source hashes and project resources are retained, but document locks are independent.
    ///
    /// # Errors
    ///
    /// Returns a localized error for invalid filenames or the current destination.
    pub fn fork(&self, file_name: &Utf8Path) -> Result<Self, Message> {
        Ok(Self {
            data: self.data.fork(file_name)?,
        })
    }

    /// Creates and persists an empty document without overwriting an existing path.
    ///
    /// # Errors
    ///
    /// Returns localized filename, validation, or I/O errors.
    pub fn create(
        project: &Project,
        file_name: &Utf8Path,
        metadata: Metadata,
    ) -> Result<Self, MessageCollector> {
        hrafnix_files::formats::model::validate_file_name(file_name)?;
        let file = ModelFile::from(&constant::Model::empty(metadata));
        common::create_document_directory(&project.models_dir())?;
        project.data().file_cache().create_model_file(
            file,
            project.working_directory(),
            file_name,
        )?;
        Self::open(project, file_name).map_err(Into::into)
    }

    /// Returns the shared revision, dirty state, and history lengths.
    #[must_use]
    pub fn status(&self) -> DocumentStatus {
        self.data.status()
    }

    /// Returns a coherent snapshot paired with its history status.
    #[must_use]
    pub fn snapshot_with_status(&self) -> (DocumentStatus, constant::Model) {
        self.data.snapshot_with_status()
    }

    /// Undoes one edit; empty history leaves revision unchanged.
    #[must_use]
    pub fn undo(&self) -> bool {
        self.data.undo()
    }

    /// Redoes one edit; a new effective edit clears redo history.
    #[must_use]
    pub fn redo(&self) -> bool {
        self.data.redo()
    }

    /// Opens a model, starting an unsaved empty document if its path is missing.
    ///
    /// # Errors
    /// Returns localized filename, I/O, or schema errors.
    pub fn open(project: &Project, file_name: &Utf8Path) -> Result<Self, Message> {
        Self::open_with_data(project.data().clone(), file_name)
    }

    /// Returns a coherent immutable snapshot of the current editing state.
    #[must_use]
    pub fn snapshot(&self) -> constant::Model {
        self.data.snapshot()
    }

    /// Validates current state, including required connections, without touching disk.
    ///
    /// # Errors
    ///
    /// Returns all semantic and canvas errors from the file validator.
    pub fn validate(&self) -> Result<(), MessageCollector> {
        ModelFile::from(&self.snapshot()).validate()
    }

    /// Verifies the current snapshot without touching disk.
    ///
    /// Evaluates parameter and variable defaults, model global settings, and the parameter
    /// expressions of immediate instances in that order. Does not load referenced component
    /// sources. If an expression stage fails, dependent stages are skipped.
    ///
    /// # Errors
    ///
    /// Returns the collected file and expression diagnostics if verification fails.
    pub fn verify(&self) -> Result<(), MessageCollector> {
        let snapshot = self.snapshot();
        let mut diagnostics = ModelFile::from(&snapshot)
            .validate()
            .err()
            .unwrap_or_default();
        crate::verification::verify_expressions(
            snapshot.parameter_definition(),
            snapshot.variable_definition(),
            Some(snapshot.global_settings()),
            snapshot.components(),
            &mut diagnostics,
        );
        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }

    /// Atomically writes current state to the model's path and refreshes the project's cache.
    ///
    /// Loaded documents reject external changes since opening or the last save.
    /// Forks exclusively create their first file; project copies initially replace
    /// their destination. Creates `models/` when needed for an initial save.
    /// Use [`Self::save_overwriting`] to explicitly replace an externally changed file.
    /// Rejects write-scope semantic and canvas errors.
    /// Unsatisfied required connections are allowed so incomplete drafts can be saved.
    ///
    /// # Errors
    ///
    /// Returns external-change conflicts, write-scope validation, or I/O errors.
    pub fn save(&self) -> Result<(), MessageCollector> {
        self.data.save(false)
    }

    /// Inserts a constant instance atomically.
    ///
    /// # Errors
    ///
    /// Rejects duplicate identifiers without modifying state.
    pub fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.data.add_component(component)
    }

    /// Renames an instance ID and rewrites both ends of its incident connections
    /// atomically. Keeps connection order, ports, and bend points.
    /// Does not rewrite expressions or change the component definition.
    ///
    /// Renaming a uniquely identified instance to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous source ID or an occupied destination ID
    /// without changing the model.
    pub fn rename_component(&self, id: &ComponentKey, new_id: ComponentKey) -> Result<(), Message> {
        self.data.rename_component(id, new_id)
    }

    /// Removes an instance and its incident connections atomically.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous identifiers without modifying state.
    pub fn remove_component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        self.data.remove_component(id)
    }

    /// Loads the project model if present on disk, or starts with an empty snapshot.
    pub(crate) fn open_with_data(
        project_data: ProjectData,
        file_name: &Utf8Path,
    ) -> Result<Self, Message> {
        let root = project_data.working_directory();
        let data = if model_file_exists(root, file_name)? {
            let cached = project_data.file_cache().read_model_file(root, file_name)?;
            {
                let data = ModelData::from_file(project_data, file_name, cached.file());
                *data.destination.lock() = FileWriteMode::IfUnchanged(cached.version());
                data
            }
        } else {
            project_data.file_cache().invalidate_model(root, file_name);
            let metadata = Metadata::new(
                file_name.file_stem().unwrap_or(file_name.as_str()).into(),
                "".into(),
                "".into(),
                MinimumVersion::CURRENT,
            );
            let mut file = ModelFile::from(&constant::Model::empty(metadata));
            file.launder(project_data.shared_string_store());
            let data = ModelData::from_file(project_data, file_name, &file);
            *data.history.lock() = History::new_unsaved();
            data
        };
        Ok(Self { data })
    }

    /// Returns the absolute path where the model is saved.
    #[must_use]
    pub fn file_path(&self) -> &Utf8Path {
        self.data.file_path()
    }

    /// Returns the hash of the initial snapshot, whether loaded or newly initialized.
    #[must_use]
    pub const fn source_hash(&self) -> [u8; 32] {
        self.data.source_hash()
    }

    /// Returns the project's shared string store for interning edited values.
    #[must_use]
    pub const fn shared_string_store(&self) -> &SharedStringStore {
        self.data.shared_string_store()
    }

    /// Returns the model's display name, independent of its file name.
    #[must_use]
    pub fn name(&self) -> ShareableString {
        self.data.name()
    }

    /// Sets the display name without renaming the source file.
    pub fn set_name<S: Into<ShareableString>>(&self, name: S) {
        self.data.set_name(name);
    }

    /// Returns the model's description.
    #[must_use]
    pub fn description(&self) -> ShareableString {
        self.data.description()
    }

    /// Sets the model's description.
    pub fn set_description<S: Into<ShareableString>>(&self, description: S) {
        self.data.set_description(description);
    }

    /// Returns the model's author.
    #[must_use]
    pub fn author(&self) -> ShareableString {
        self.data.author()
    }

    /// Sets the model's author.
    pub fn set_author<S: Into<ShareableString>>(&self, author: S) {
        self.data.set_author(author);
    }

    /// Returns the model metadata's minimum Hrafnix version requirement.
    ///
    /// Reflects the currently stored metadata value; the file-level requirement is
    /// recomputed from child component requirements when saved.
    #[must_use]
    pub fn minimum_version(&self) -> MinimumVersion {
        self.data.minimum_version()
    }

    /// Returns a detached descriptive metadata snapshot.
    #[must_use]
    pub fn metadata(&self) -> Metadata {
        self.data.metadata()
    }

    /// Replaces descriptive metadata with a constant snapshot.
    pub fn set_metadata(&self, metadata: Metadata) {
        self.data.set_metadata(metadata);
    }

    /// Returns detached foreground decoration snapshots.
    #[must_use]
    pub fn foreground_decorations(&self) -> Vec<ForegroundDecoration> {
        self.data.foreground_decorations()
    }

    /// Returns a detached snapshot of one foreground decoration by its ID.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous.
    pub fn foreground_decoration(&self, id: &str) -> Result<ForegroundDecoration, Message> {
        self.data.foreground_decoration(id)
    }

    /// Inserts a constant foreground decoration atomically.
    ///
    /// # Errors
    ///
    /// Rejects identifiers already used by any foreground decoration, background
    /// decoration, or component instance without modifying state.
    pub fn add_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.data.add_foreground_decoration(decoration)
    }

    /// Updates one existing foreground decoration, matching the constant snapshot's ID.
    ///
    /// Does not insert a decoration or rename its ID; use
    /// [`Self::rename_foreground_decoration`] to rename. Other decorations are unchanged.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous, without modifying state.
    pub fn update_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.data.update_foreground_decoration(decoration)
    }

    /// Renames a foreground decoration ID atomically.
    ///
    /// Renaming a uniquely identified decoration to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous source ID, or a destination ID already used by
    /// any decoration or component instance, without modifying state.
    pub fn rename_foreground_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        self.data.rename_foreground_decoration(id, new_id)
    }

    /// Removes and returns one foreground decoration by its ID atomically.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous identifiers without modifying state.
    pub fn remove_foreground_decoration(&self, id: &str) -> Result<ForegroundDecoration, Message> {
        self.data.remove_foreground_decoration(id)
    }

    /// Replaces foreground decorations with constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_foreground_decorations(&self, decorations: Vec<ForegroundDecoration>) {
        self.data.set_foreground_decorations(decorations);
    }

    /// Returns detached background decoration snapshots.
    #[must_use]
    pub fn background_decorations(&self) -> Vec<BackgroundDecoration> {
        self.data.background_decorations()
    }

    /// Returns a detached snapshot of one background decoration by its ID.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous.
    pub fn background_decoration(&self, id: &str) -> Result<BackgroundDecoration, Message> {
        self.data.background_decoration(id)
    }

    /// Inserts a constant background decoration atomically.
    ///
    /// # Errors
    ///
    /// Rejects identifiers already used by any foreground decoration, background
    /// decoration, or component instance without modifying state.
    pub fn add_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.data.add_background_decoration(decoration)
    }

    /// Updates one existing background decoration, matching the constant snapshot's ID.
    ///
    /// Does not insert a decoration or rename its ID; use
    /// [`Self::rename_background_decoration`] to rename. Other decorations are unchanged.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous, without modifying state.
    pub fn update_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.data.update_background_decoration(decoration)
    }

    /// Renames a background decoration ID atomically.
    ///
    /// Renaming a uniquely identified decoration to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous source ID, or a destination ID already used by
    /// any decoration or component instance, without modifying state.
    pub fn rename_background_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        self.data.rename_background_decoration(id, new_id)
    }

    /// Removes and returns one background decoration by its ID atomically.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous identifiers without modifying state.
    pub fn remove_background_decoration(&self, id: &str) -> Result<BackgroundDecoration, Message> {
        self.data.remove_background_decoration(id)
    }

    /// Replaces background decorations with constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_background_decorations(&self, decorations: Vec<BackgroundDecoration>) {
        self.data.set_background_decorations(decorations);
    }

    /// Returns a detached frozen global settings snapshot for reading or thawing.
    #[must_use]
    pub fn global_settings(&self) -> GlobalObjectFrozen {
        self.data.global_settings()
    }

    /// Replaces the complete frozen global-settings schema and values.
    ///
    /// Use [`Self::merge_global_settings`] to edit values while retaining current definitions.
    pub fn set_global_settings(&self, settings: GlobalObjectFrozen) {
        self.data.set_global_settings(settings);
    }

    /// Merges compatible frozen global edits while preserving current definitions.
    ///
    /// Thaw a copy with [`GlobalObjectFrozen::thaw`], edit and freeze it, then
    /// pass it here. Uses [`GlobalObjectFrozen::merge_from`].
    pub fn merge_global_settings(&self, settings: &GlobalObjectFrozen) {
        self.data.merge_global_settings(settings);
    }

    /// Returns detached component instance snapshots.
    #[must_use]
    pub fn components(&self) -> Vec<ComponentInstance> {
        self.data.components()
    }

    /// Returns a detached snapshot of one component by its ID.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous.
    pub fn component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        self.data.component(id)
    }

    /// Updates one existing component, matching the constant snapshot's ID.
    ///
    /// Does not insert a component or rename its ID; use [`Self::rename_component`] to rename.
    /// Other components are unchanged. Connections to ports the updated instance no
    /// longer has are removed in the same step; other connections keep their order.
    /// Edits must first convert back to a constant snapshot:
    ///
    /// ```
    /// use hrafnix_design::model::Model;
    /// use hrafnix_domain::editable;
    /// use hrafnix_keys::ComponentKey;
    /// use hrafnix_message::message::Message;
    ///
    /// fn move_component(model: &Model, id: &ComponentKey) -> Result<(), Message> {
    ///     let mut component: editable::ComponentInstance = model.component(id)?.into();
    ///     component.set_position(editable::Position::new(10, 20));
    ///     model.update_component(component.into())
    /// }
    /// ```
    ///
    /// Editable snapshots cannot be applied directly:
    ///
    /// ```compile_fail
    /// use hrafnix_design::model::Model;
    /// use hrafnix_domain::editable;
    ///
    /// fn apply(model: &Model, component: editable::ComponentInstance) {
    ///     model.update_component(component);
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous, without modifying state.
    pub fn update_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.data.update_component(component)
    }

    /// Replaces component instances with constant snapshots.
    ///
    /// Not checked and leaves connections untouched, so invalid drafts can be repaired
    /// in place. [`Self::validate`] reports problems and [`Self::save`] rejects
    /// write-scope errors.
    pub fn set_components(&self, components: Vec<ComponentInstance>) {
        self.data.set_components(components);
    }

    /// Returns detached connection snapshots.
    #[must_use]
    pub fn connections(&self) -> Vec<Connection> {
        self.data.connections()
    }

    /// Appends a directed connection identified by its four endpoint IDs.
    ///
    /// The new connection has no bend points. Returns its current list index for
    /// inspection through [`Self::connection`]. Duplicate endpoint pairs are rejected
    /// in either direction, unless either saved port type is `InputMulti`.
    /// This resolves endpoint IDs and checks duplicates, but does not perform full
    /// semantic or canvas validation.
    ///
    /// ```
    /// use hrafnix_design::model::Model;
    /// use hrafnix_keys::{ComponentKey, PortKey, component_key, port_key};
    /// use hrafnix_message::message::Message;
    ///
    /// fn connect_then_disconnect(model: &Model) -> Result<(), Message> {
    ///     let from: ComponentKey = component_key!("first").into();
    ///     let output: PortKey = port_key!("out").into();
    ///     let to: ComponentKey = component_key!("second").into();
    ///     let input: PortKey = port_key!("in").into();
    ///     let index = model.add_connection(
    ///         from.clone(), output.clone(), to.clone(), input.clone(),
    ///     )?;
    ///     assert_eq!(model.connection(index)?.line().midpoints(), &[]);
    ///     let removed = model.remove_connection(&from, &output, &to, &input)?;
    ///     assert_eq!(removed.from_component(), &from);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a localized error for missing or ambiguous endpoints, or a duplicate
    /// pair unless either endpoint is an input multiport. Does not modify state on error.
    pub fn add_connection(
        &self,
        from_component: ComponentKey,
        from_port: PortKey,
        to_component: ComponentKey,
        to_port: PortKey,
    ) -> Result<usize, Message> {
        self.data
            .add_connection(from_component, from_port, to_component, to_port)
    }

    /// Changes only the bend points of an existing directed connection.
    ///
    /// Pass the revision from [`Self::snapshot_with_status`] used to select the
    /// connection. `index` is the index in that snapshot's full connection list.
    /// Without an index, the endpoint pair must identify exactly one connection.
    /// Passing the existing bend points is a no-op; an empty list clears them.
    ///
    /// # Errors
    ///
    /// Rejects stale revisions, missing or ambiguous connections, and indices that
    /// are out of range or whose endpoints differ. Errors leave the model unchanged.
    pub fn update_connection(
        &self,
        from: (&ComponentKey, &PortKey),
        to: (&ComponentKey, &PortKey),
        index: Option<usize>,
        expected_revision: u64,
        corner_points: Vec<Position>,
    ) -> Result<(), Message> {
        self.data
            .update_connection(from, to, index, expected_revision, corner_points)
    }

    /// Replaces the selected wire's bend points; an empty list clears the route.
    ///
    /// # Errors
    ///
    /// A stale selection or invalid index leaves the document unchanged.
    pub fn reroute_connection(
        &self,
        selection: ConnectionSelection,
        corner_points: Vec<Position>,
    ) -> Result<(), Message> {
        self.data.edit_selected_connection(
            selection,
            |wires, index| connection::reroute(wires, index, corner_points),
            "model_history_update_connection",
        )
    }

    /// Removes and returns exactly the selected wire.
    ///
    /// # Errors
    ///
    /// A stale selection or invalid index leaves the document unchanged.
    pub fn remove_selected_connection(
        &self,
        selection: ConnectionSelection,
    ) -> Result<Connection, Message> {
        self.data.edit_selected_connection(
            selection,
            |wires, index| Ok(wires.remove(index)),
            "model_history_remove_connection",
        )
    }

    /// Removes and returns the first connection matching all four directed endpoint IDs.
    ///
    /// Repeated connections are removed one at a time, in list order, matching
    /// Hopsan's first-match removal behavior. Other connections retain their order.
    /// Removing an entry shifts the indices of all subsequent connections.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists, without modifying state.
    pub fn remove_connection(
        &self,
        from_component: &ComponentKey,
        from_port: &PortKey,
        to_component: &ComponentKey,
        to_port: &PortKey,
    ) -> Result<Connection, Message> {
        self.data
            .remove_connection(from_component, from_port, to_component, to_port)
    }

    /// Returns a detached snapshot of one connection by its current list index.
    ///
    /// Indices are not stable identities: removing a connection or replacing the
    /// full connection list can change which connection an index identifies.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the index is out of bounds.
    pub fn connection(&self, index: usize) -> Result<Connection, Message> {
        self.data.connection(index)
    }

    /// Replaces connections with constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_connections(&self, connections: Vec<Connection>) {
        self.data.set_connections(connections);
    }

    /// Returns a detached translations snapshot.
    #[must_use]
    pub fn translations(&self) -> Translations {
        self.data.translations()
    }

    /// Replaces translations with a constant snapshot.
    pub fn set_translations(&self, translations: Translations) {
        self.data.set_translations(translations);
    }

    /// Returns a detached parameter definition snapshot.
    #[must_use]
    pub fn parameter_definition(&self) -> ParameterObjectDefinition {
        self.data.parameter_definition()
    }

    /// Replaces parameter definitions with a definition snapshot.
    pub fn set_parameter_definition(&self, definition: ParameterObjectDefinition) {
        self.data.set_parameter_definition(definition);
    }

    /// Returns a detached variable definition snapshot.
    #[must_use]
    pub fn variable_definition(&self) -> VariableObjectDefinition {
        self.data.variable_definition()
    }

    /// Replaces variable definitions with a definition snapshot.
    pub fn set_variable_definition(&self, definition: VariableObjectDefinition) {
        self.data.set_variable_definition(definition);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;
    use hrafnix_datastore::definition::{GlobalObjectDefinition, StringDefinition};
    use hrafnix_domain::constant::Position;
    use hrafnix_domain::editable;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::{GlobalKey, component_key, port_key};
    use hrafnix_message::message::MessageCategory;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Minimal model exercising all top-level fields.
    const MODEL: &str = r#"{
        "file-version": "1",
        "model": {
            "metadata": {
                "display-name": "Example",
                "description": "A model",
                "author": "Hrafnix",
                "minimum-version-major": 0,
                "minimum-version-minor": 1
            },
            "foreground_decorations": [],
            "background_decorations": [],
            "global_settings": [],
            "components": [],
            "connections": [],
            "translations": {"language": "en", "translations": {}},
            "parameter_definition": [],
            "variable_definition": []
        }
    }"#;

    /// Isolated project directory for model lifecycle tests.
    struct TestDirectory {
        /// Directory owned by this fixture.
        path: Utf8PathBuf,
    }

    impl TestDirectory {
        /// Creates a uniquely named project directory.
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = Utf8PathBuf::try_from(std::env::temp_dir())
                .unwrap()
                .join(format!(
                    "hrafnix-design-model-{}-{}",
                    std::process::id(),
                    NEXT_ID.fetch_add(1, Ordering::Relaxed)
                ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }

        /// Creates a project containing the minimal model.
        fn project(&self) -> Project {
            let project = Project::create(self.path.clone(), "test-project").unwrap();
            fs::create_dir(project.models_dir()).unwrap();
            fs::write(project.models_dir().join("example.hxm"), MODEL).unwrap();
            project
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.path).unwrap();
        }
    }

    /// Creates an unresolved component snapshot for single-item editing tests.
    fn test_component(model: &Model, id: ComponentKey, position: Position) -> ComponentInstance {
        use hrafnix_domain::constant::{
            Dimension, GuiMetadata, Port, PortGuiMetadata, PortLocation, Rotation,
        };
        use hrafnix_domain::icon::Icon;

        ComponentInstance::new(
            id,
            hrafnix_domain::source::ComponentSource::File {
                path: "child.hxc".into(),
            },
            model.metadata(),
            position,
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            vec![
                Port::new(
                    port_key!("out").into(),
                    "Output".into(),
                    PortType::Output(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(9, 5)),
                    false,
                ),
                Port::new(
                    port_key!("in").into(),
                    "Input".into(),
                    PortType::Input(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(0, 5)),
                    false,
                ),
            ],
            hrafnix_datastore::frozen::ParameterObjectFrozen::new(
                ParameterObjectDefinition::builder().finish(),
            ),
            Vec::new(),
        )
    }

    /// Installs resolved endpoint snapshots for connection-addition tests.
    fn set_connection_components(model: &Model) {
        let components = [
            (component_key!("first"), Position::new(0, 0)),
            (component_key!("second"), Position::new(20, 0)),
            (component_key!("third"), Position::new(40, 0)),
            (component_key!("fourth"), Position::new(60, 0)),
            (component_key!("fifth"), Position::new(80, 0)),
            (component_key!("sixth"), Position::new(100, 0)),
        ]
        .map(|(id, position)| test_component(model, id.into(), position));
        model.set_components(components.into());
    }

    /// Changes the second component's input role for duplicate-rule tests.
    fn set_second_input_type(model: &Model, port_type: PortType) {
        let id = component_key!("second").into();
        let mut component: editable::ComponentInstance = model.component(&id).unwrap().into();
        component
            .ports_mut()
            .iter_mut()
            .find(|port| port.id().as_str() == "in")
            .unwrap()
            .set_port_type(port_type);
        model.update_component(component.into()).unwrap();
    }

    /// Creates a connection whose route distinguishes it from other list entries.
    fn test_connection(midpoint: Position) -> Connection {
        Connection::new(
            component_key!("first").into(),
            port_key!("out").into(),
            component_key!("second").into(),
            port_key!("in").into(),
            ConnectionLine::new(vec![midpoint]),
        )
    }

    #[test]
    fn single_component_updates_publish_only_the_selected_constant_snapshot() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let first_id: ComponentKey = component_key!("first").into();
        let first = test_component(&model, first_id.clone(), Position::new(10, 10));
        let second = test_component(
            &model,
            component_key!("second").into(),
            Position::new(20, 20),
        );
        model.set_components(vec![first.clone(), second.clone()]);
        let clone = model.clone();
        let snapshot = model.component(&first_id).unwrap();
        assert!(model.data.components.try_write().is_some());
        let mut component: editable::ComponentInstance = snapshot.clone().into();
        component.set_position(editable::Position::new(80, 80));
        component
            .metadata_mut()
            .set_display_name("Updated first".into());
        assert_eq!(clone.component(&first_id).unwrap(), first);

        model.update_component(component.into()).unwrap();

        let updated = clone.component(&first_id).unwrap();
        assert_eq!(updated.position(), Position::new(80, 80));
        assert_eq!(updated.metadata().display_name(), "Updated first");
        assert_eq!(clone.components(), vec![updated.clone(), second]);
        assert_eq!(snapshot, first);
        assert!(
            updated
                .metadata()
                .display_name()
                .ptr_eq(&project.shared_string_store().get("Updated first"))
        );
        assert!(
            updated
                .id()
                .as_shareable_string()
                .ptr_eq(&project.shared_string_store().get("first"))
        );
    }

    #[test]
    fn missing_and_ambiguous_component_selections_leave_state_unchanged() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let first_id: ComponentKey = component_key!("first").into();
        let first = test_component(&model, first_id.clone(), Position::new(10, 10));
        for (components, id, key) in [
            (Vec::new(), first_id.clone(), "model_component_not_found"),
            (
                vec![first.clone()],
                component_key!("missing").into(),
                "model_component_not_found",
            ),
            (
                vec![first.clone(), first.clone()],
                first_id,
                "files_duplicate_component_id",
            ),
        ] {
            model.set_components(components.clone());
            let error = model.component(&id).unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
            let mut component: editable::ComponentInstance = first.clone().into();
            component.set_id(id);
            component.set_position(editable::Position::new(80, 80));
            let error = model.update_component(component.into()).unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
            assert_eq!(model.components(), components);
        }
    }

    #[test]
    fn single_connection_snapshots_are_detached() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        model.set_connections(vec![first.clone(), second.clone()]);
        let clone = model.clone();
        let snapshot = model.connection(1).unwrap();
        assert!(model.data.connections.try_write().is_some());
        let mut connection: editable::Connection = snapshot.clone().into();
        connection
            .line_mut()
            .set_midpoints(vec![editable::Position::new(80, 80)]);
        connection.set_to_component(component_key!("third").into());
        assert_eq!(clone.connection(1).unwrap(), second);
        let edited: Connection = connection.into();
        assert_eq!(edited.line().midpoints(), &[Position::new(80, 80)]);
        assert_eq!(edited.to_component().as_str(), "third");
        assert_eq!(clone.connections(), vec![first, second.clone()]);
        assert_eq!(snapshot, second);
    }

    #[test]
    fn invalid_connection_indices_leave_state_unchanged() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        for connections in [Vec::new(), vec![test_connection(Position::new(10, 10))]] {
            model.set_connections(connections.clone());
            for index in [connections.len(), usize::MAX] {
                let error = model.connection(index).unwrap_err();
                assert_eq!(
                    error.translate_data().message_key().as_str(),
                    "model_connection_index_out_of_bounds"
                );
                assert_eq!(model.connections(), connections);
            }
        }
    }

    #[test]
    fn adding_connections_preserves_existing_entries_and_interns_all_four_ids() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let clone = model.clone();
        let original = Connection::new(
            component_key!("third").into(),
            port_key!("out").into(),
            component_key!("fourth").into(),
            port_key!("in").into(),
            ConnectionLine::new(vec![Position::new(80, 80)]),
        );
        model.set_connections(vec![original.clone()]);
        let index = clone
            .add_connection(
                ComponentKey::new("first".to_owned().into()).unwrap(),
                PortKey::new("out".to_owned().into()).unwrap(),
                ComponentKey::new("second".to_owned().into()).unwrap(),
                PortKey::new("in".to_owned().into()).unwrap(),
            )
            .unwrap();
        assert_eq!(index, 1);
        let added = model.connection(index).unwrap();
        for (key, text) in [
            (added.from_component().as_shareable_string(), "first"),
            (added.from_port().as_shareable_string(), "out"),
            (added.to_component().as_shareable_string(), "second"),
            (added.to_port().as_shareable_string(), "in"),
        ] {
            assert_eq!(key.as_str(), text);
            assert!(key.ptr_eq(&project.shared_string_store().get(text)));
        }
        assert_eq!(added.line().midpoints(), &[]);
        assert_eq!(model.connections(), vec![original, added]);
    }

    #[test]
    fn duplicate_connection_adds_reject_both_orientations_without_changes() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let original = test_connection(Position::new(10, 10));
        model.set_connections(vec![original.clone()]);
        for (from_component, from_port, to_component, to_port) in [
            (
                original.from_component(),
                original.from_port(),
                original.to_component(),
                original.to_port(),
            ),
            (
                original.to_component(),
                original.to_port(),
                original.from_component(),
                original.from_port(),
            ),
        ] {
            let error = model
                .add_connection(
                    from_component.clone(),
                    from_port.clone(),
                    to_component.clone(),
                    to_port.clone(),
                )
                .unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_connection_duplicate"
            );
            assert_eq!(model.connections(), vec![original.clone()]);
        }
        let index = model
            .add_connection(
                component_key!("first").into(),
                port_key!("in").into(),
                component_key!("second").into(),
                port_key!("out").into(),
            )
            .unwrap();
        assert_eq!(index, 1);
        assert_eq!(model.connection(0).unwrap(), original);
        assert_eq!(model.connections().len(), 2);
    }

    #[test]
    fn input_multi_connection_adds_allow_repeated_pairs_in_either_orientation() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        set_second_input_type(&model, PortType::InputMulti(SignalKind::Scalar));
        let endpoints = test_connection(Position::new(10, 10));
        for (expected_index, reverse) in [false, false, true].into_iter().enumerate() {
            let (from_component, from_port, to_component, to_port) = if reverse {
                (
                    endpoints.to_component(),
                    endpoints.to_port(),
                    endpoints.from_component(),
                    endpoints.from_port(),
                )
            } else {
                (
                    endpoints.from_component(),
                    endpoints.from_port(),
                    endpoints.to_component(),
                    endpoints.to_port(),
                )
            };
            let index = model
                .add_connection(
                    from_component.clone(),
                    from_port.clone(),
                    to_component.clone(),
                    to_port.clone(),
                )
                .unwrap();
            assert_eq!(index, expected_index);
            let added = model.connection(index).unwrap();
            assert_eq!(added.from_component(), from_component);
            assert_eq!(added.from_port(), from_port);
            assert_eq!(added.to_component(), to_component);
            assert_eq!(added.to_port(), to_port);
            assert_eq!(added.line().midpoints(), &[]);
        }
        assert_eq!(model.connections().len(), 3);
    }

    #[test]
    fn connection_adds_reject_missing_and_ambiguous_endpoint_ids() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        for (from_component, from_port, to_component, to_port, key) in [
            (
                component_key!("missing"),
                port_key!("out"),
                component_key!("second"),
                port_key!("in"),
                "model_component_not_found",
            ),
            (
                component_key!("first"),
                port_key!("out"),
                component_key!("missing"),
                port_key!("in"),
                "model_component_not_found",
            ),
            (
                component_key!("first"),
                port_key!("missing"),
                component_key!("second"),
                port_key!("in"),
                "files_connection_unknown_port",
            ),
            (
                component_key!("first"),
                port_key!("out"),
                component_key!("second"),
                port_key!("missing"),
                "files_connection_unknown_port",
            ),
        ] {
            let error = model
                .add_connection(
                    from_component.into(),
                    from_port.into(),
                    to_component.into(),
                    to_port.into(),
                )
                .unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
            assert_eq!(model.connections(), Vec::<Connection>::new());
        }
        let first = model.component(&component_key!("first").into()).unwrap();
        let second = model.component(&component_key!("second").into()).unwrap();
        let add = || {
            model.add_connection(
                component_key!("first").into(),
                port_key!("out").into(),
                component_key!("second").into(),
                port_key!("in").into(),
            )
        };
        model.set_components(vec![first.clone(), first.clone(), second.clone()]);
        let error = add().unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(model.connections(), Vec::<Connection>::new());

        let mut ambiguous: editable::ComponentInstance = first.into();
        let duplicate = ambiguous.ports().first().unwrap().clone();
        ambiguous.ports_mut().push(duplicate);
        model.set_components(vec![ambiguous.into(), second]);
        let error = add().unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_port_id"
        );
        assert_eq!(model.connections(), Vec::<Connection>::new());
    }

    #[test]
    fn concurrent_connection_adds_apply_the_duplicate_rule_atomically() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        for multi in [false, true] {
            let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
            set_connection_components(&model);
            if multi {
                set_second_input_type(&model, PortType::InputMulti(SignalKind::Scalar));
            }
            let barrier = Barrier::new(2);
            let results = std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for _ in 0..2 {
                    let model = model.clone();
                    let barrier = &barrier;
                    handles.push(scope.spawn(move || {
                        barrier.wait();
                        model.add_connection(
                            component_key!("first").into(),
                            port_key!("out").into(),
                            component_key!("second").into(),
                            port_key!("in").into(),
                        )
                    }));
                }
                handles
                    .into_iter()
                    .map(|handle| handle.join().unwrap())
                    .collect::<Vec<_>>()
            });
            let mut indices = Vec::new();
            for result in results {
                match result {
                    Ok(index) => indices.push(index),
                    Err(error) => {
                        assert!(!multi);
                        assert_eq!(
                            error.translate_data().message_key().as_str(),
                            "files_connection_duplicate"
                        );
                    }
                }
            }
            indices.sort_unstable();
            if multi {
                assert_eq!(indices, vec![0, 1]);
            } else {
                assert_eq!(indices, vec![0]);
            }
            assert_eq!(model.connections().len(), indices.len());
        }
    }

    #[test]
    fn removing_connections_takes_the_first_match_and_preserves_other_entries() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        let third = test_connection(Position::new(30, 30));
        let mut unrelated: editable::Connection = test_connection(Position::new(40, 40)).into();
        unrelated.set_to_port(port_key!("other").into());
        let unrelated: Connection = unrelated.into();
        model.set_connections(vec![
            unrelated.clone(),
            first.clone(),
            second.clone(),
            unrelated.clone(),
            third.clone(),
        ]);

        let removed = clone
            .remove_connection(
                first.from_component(),
                first.from_port(),
                first.to_component(),
                first.to_port(),
            )
            .unwrap();
        assert_eq!(removed, first);
        assert_eq!(
            model.connections(),
            vec![
                unrelated.clone(),
                second.clone(),
                unrelated.clone(),
                third.clone(),
            ]
        );
        assert_eq!(model.connection(1).unwrap(), second);

        for expected in [&second, &third] {
            let removed = model
                .remove_connection(
                    expected.from_component(),
                    expected.from_port(),
                    expected.to_component(),
                    expected.to_port(),
                )
                .unwrap();
            assert_eq!(&removed, expected);
        }
        let remaining = vec![unrelated.clone(), unrelated];
        assert_eq!(clone.connections(), remaining);
        let error = model
            .remove_connection(
                first.from_component(),
                first.from_port(),
                first.to_component(),
                first.to_port(),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "model_connection_not_found"
        );
        assert_eq!(model.connections(), remaining);
    }

    #[test]
    fn removing_connections_requires_all_four_directed_ids_and_reports_missing_matches() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let original = test_connection(Position::new(10, 10));
        let error = model
            .remove_connection(
                original.from_component(),
                original.from_port(),
                original.to_component(),
                original.to_port(),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "model_connection_not_found"
        );
        assert_eq!(model.connections(), Vec::<Connection>::new());

        model.set_connections(vec![original.clone()]);
        let other_component: ComponentKey = component_key!("other").into();
        let other_port: PortKey = port_key!("other").into();
        for (from_component, from_port, to_component, to_port) in [
            (
                other_component.clone(),
                original.from_port().clone(),
                original.to_component().clone(),
                original.to_port().clone(),
            ),
            (
                original.from_component().clone(),
                other_port.clone(),
                original.to_component().clone(),
                original.to_port().clone(),
            ),
            (
                original.from_component().clone(),
                original.from_port().clone(),
                other_component,
                original.to_port().clone(),
            ),
            (
                original.from_component().clone(),
                original.from_port().clone(),
                original.to_component().clone(),
                other_port,
            ),
            (
                original.to_component().clone(),
                original.to_port().clone(),
                original.from_component().clone(),
                original.from_port().clone(),
            ),
        ] {
            let error = model
                .remove_connection(&from_component, &from_port, &to_component, &to_port)
                .unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "model_connection_not_found"
            );
            assert_eq!(model.connections(), vec![original.clone()]);
        }
    }

    #[test]
    fn concurrent_addition_and_first_match_removals_preserve_unrelated_connections() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        let mut unrelated: editable::Connection = test_connection(Position::new(30, 30)).into();
        unrelated.set_from_component(component_key!("third").into());
        unrelated.set_to_component(component_key!("fourth").into());
        let unrelated: Connection = unrelated.into();
        let addition = Connection::new(
            component_key!("fifth").into(),
            port_key!("out").into(),
            component_key!("sixth").into(),
            port_key!("in").into(),
            ConnectionLine::new(Vec::new()),
        );
        model.set_connections(vec![first.clone(), unrelated.clone(), second.clone()]);
        let barrier = Barrier::new(3);
        let removed = std::thread::scope(|scope| {
            let mut removals = Vec::new();
            for _ in 0..2 {
                let model = model.clone();
                let barrier = &barrier;
                let endpoints = first.clone();
                removals.push(scope.spawn(move || {
                    barrier.wait();
                    model
                        .remove_connection(
                            endpoints.from_component(),
                            endpoints.from_port(),
                            endpoints.to_component(),
                            endpoints.to_port(),
                        )
                        .unwrap()
                }));
            }
            let add_model = model.clone();
            let add_barrier = &barrier;
            let addition = addition.clone();
            let append = scope.spawn(move || {
                add_barrier.wait();
                add_model.add_connection(
                    addition.from_component().clone(),
                    addition.from_port().clone(),
                    addition.to_component().clone(),
                    addition.to_port().clone(),
                )
            });
            let removed: Vec<_> = removals
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect();
            append.join().unwrap().unwrap();
            removed
        });
        assert!(removed.contains(&first));
        assert!(removed.contains(&second));
        assert_eq!(model.connections(), vec![unrelated, addition]);
    }

    #[test]
    fn concurrent_single_component_updates_preserve_unrelated_changes() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let first_id: ComponentKey = component_key!("first").into();
        let second_id: ComponentKey = component_key!("second").into();
        let third = test_component(
            &model,
            component_key!("third").into(),
            Position::new(30, 30),
        );
        model.set_components(vec![
            test_component(&model, first_id.clone(), Position::new(10, 10)),
            test_component(&model, second_id.clone(), Position::new(20, 20)),
            third.clone(),
        ]);
        let connections = vec![
            test_connection(Position::new(10, 10)),
            test_connection(Position::new(20, 20)),
            test_connection(Position::new(30, 30)),
        ];
        model.set_connections(connections.clone());
        let barrier = Barrier::new(2);
        std::thread::scope(|scope| {
            for (id, position) in [
                (first_id.clone(), editable::Position::new(80, 80)),
                (second_id.clone(), editable::Position::new(90, 90)),
            ] {
                let model = model.clone();
                let barrier = &barrier;
                scope.spawn(move || {
                    let mut component: editable::ComponentInstance =
                        model.component(&id).unwrap().into();
                    component.set_position(position);
                    barrier.wait();
                    model.update_component(component.into()).unwrap();
                });
            }
        });
        assert_eq!(
            model.component(&first_id).unwrap().position(),
            Position::new(80, 80)
        );
        assert_eq!(
            model.component(&second_id).unwrap().position(),
            Position::new(90, 90)
        );
        assert_eq!(model.component(third.id()).unwrap(), third);
        assert_eq!(model.connections(), connections);
    }

    #[test]
    fn opening_initializes_every_field_from_the_cached_snapshot() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let cached = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), Utf8Path::new("example.hxm"))
            .unwrap();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let source = cached.file();
        assert_eq!(model.file_path(), project.models_dir().join("example.hxm"));
        assert_eq!(model.source_hash(), source.file_hash());
        assert_eq!(model.metadata(), Metadata::from(source.metadata()));
        assert_eq!(
            model.foreground_decorations(),
            Vec::<ForegroundDecoration>::new()
        );
        assert_eq!(
            model.background_decorations(),
            Vec::<BackgroundDecoration>::new()
        );
        assert_eq!(model.global_settings(), *source.global_settings());
        assert_eq!(model.components(), Vec::<ComponentInstance>::new());
        assert_eq!(model.connections(), Vec::<Connection>::new());
        assert_eq!(
            model.translations(),
            Translations::from(source.translations())
        );
        assert_eq!(model.parameter_definition(), *source.parameter_definition());
        assert_eq!(model.variable_definition(), *source.variable_definition());
    }

    #[test]
    fn clones_share_every_editable_field_and_independent_fields_do_not_block() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();
        for shared in [
            Arc::ptr_eq(&model.data.metadata, &clone.data.metadata),
            Arc::ptr_eq(
                &model.data.foreground_decorations,
                &clone.data.foreground_decorations,
            ),
            Arc::ptr_eq(
                &model.data.background_decorations,
                &clone.data.background_decorations,
            ),
            Arc::ptr_eq(&model.data.global_settings, &clone.data.global_settings),
            Arc::ptr_eq(&model.data.components, &clone.data.components),
            Arc::ptr_eq(&model.data.connections, &clone.data.connections),
            Arc::ptr_eq(&model.data.translations, &clone.data.translations),
            Arc::ptr_eq(
                &model.data.parameter_definition,
                &clone.data.parameter_definition,
            ),
            Arc::ptr_eq(
                &model.data.variable_definition,
                &clone.data.variable_definition,
            ),
        ] {
            assert!(shared);
        }
        let metadata = model.data.metadata.write();
        assert!(clone.data.metadata.try_read().is_none());
        assert!(clone.data.metadata.try_write().is_none());
        assert!(clone.data.foreground_decorations.try_write().is_some());
        assert!(clone.data.background_decorations.try_write().is_some());
        assert!(clone.data.global_settings.try_write().is_some());
        assert!(clone.data.components.try_write().is_some());
        assert!(clone.data.connections.try_write().is_some());
        assert!(clone.data.translations.try_write().is_some());
        assert!(clone.data.parameter_definition.try_write().is_some());
        assert!(clone.data.variable_definition.try_write().is_some());
        drop(metadata);
        let mut metadata: editable::Metadata = model.metadata().into();
        metadata.set_display_name("Edited".into());
        model.set_metadata(metadata.into());
        let mut translations: editable::Translations = clone.translations().into();
        translations.set_language("nl".into());
        clone.set_translations(translations.into());
        assert_eq!(clone.metadata().display_name(), "Edited");
        assert_eq!(model.translations().language(), "nl");
        let first = model.metadata();
        let second = clone.metadata();
        assert_eq!(first, second);
    }

    #[test]
    fn cloned_handles_can_edit_from_another_thread_without_changing_the_cache() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Model>();
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let original_hash = model.source_hash();
        let clone = model.clone();
        std::thread::spawn(move || {
            let mut metadata: editable::Metadata = clone.metadata().into();
            metadata.set_description("Edited on another thread".into());
            clone.set_metadata(metadata.into());
            let mut connections = clone.connections();
            connections.push(Connection::new(
                component_key!("first").into(),
                port_key!("outlet").into(),
                component_key!("second").into(),
                port_key!("inlet").into(),
                ConnectionLine::new(vec![Position::new(10, 20)]),
            ));
            clone.set_connections(connections);
        })
        .join()
        .unwrap();
        assert_eq!(model.metadata().description(), "Edited on another thread");
        assert_eq!(model.connections().len(), 1);
        assert_eq!(model.source_hash(), original_hash);
        let fresh = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        assert_eq!(fresh.metadata().description(), "A model");
        assert_eq!(fresh.connections(), Vec::<Connection>::new());
        assert_eq!(fs::read_to_string(model.file_path()).unwrap(), MODEL);
    }

    #[test]
    fn frozen_global_edits_merge_back_and_preserve_definitions() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let definition = GlobalObjectDefinition::builder()
            .with(
                GlobalKey::new("g_label".into()).unwrap(),
                StringDefinition::new_with_default("Label", "original"),
            )
            .finish();
        *model.data.global_settings.write() = GlobalObjectFrozen::new(definition.clone());
        let mut edited = model.global_settings().thaw();
        edited
            .get_mut("g_label")
            .unwrap()
            .get_mut_string()
            .unwrap()
            .set("edited");
        model.merge_global_settings(&edited.freeze());
        let settings = model.global_settings();
        assert_eq!(settings.definition(), &definition);
        assert_eq!(
            settings
                .get("g_label")
                .unwrap()
                .get_string()
                .unwrap()
                .value(),
            "edited"
        );
    }

    #[test]
    fn invalid_filenames_keep_localized_file_errors() {
        let directory = TestDirectory::new();
        let project = directory.project();
        for name in [
            "../example.hxm",
            "nested/example.hxm",
            "example.hxc",
            "./example.hxm",
        ] {
            let error = project.open_model(Utf8Path::new(name)).unwrap_err();
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_invalid_file_name"
            );
        }
    }

    #[test]
    fn opening_a_missing_model_leaves_it_in_memory_until_saved() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let file_name = Utf8Path::new("missing.hxm");
        let model = project.open_model(file_name).unwrap();
        assert_eq!(model.name(), "missing");
        assert_eq!(model.snapshot(), constant::Model::empty(model.metadata()));
        assert_eq!(model.file_path(), project.models_dir().join(file_name));
        assert!(!project.models_dir().exists());

        model.set_name("Saved model");
        assert_eq!(project.open_model(file_name).unwrap().name(), "missing");
        model.save().unwrap();

        assert!(model.file_path().is_file());
        assert_eq!(project.open_model(file_name).unwrap().name(), "Saved model");
    }

    #[test]
    fn opening_a_deleted_model_does_not_load_its_cached_snapshot() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let file_name = Utf8Path::new("example.hxm");
        let loaded = project.open_model(file_name).unwrap();
        assert_eq!(loaded.name(), "Example");
        fs::remove_file(loaded.file_path()).unwrap();

        let new_model = project.open_model(file_name).unwrap();
        assert_eq!(new_model.name(), "example");
        assert!(!new_model.file_path().exists());

        let recreated = MODEL.replace("\"Example\"", "\"Recreated\"");
        fs::write(loaded.file_path(), recreated).unwrap();
        assert_eq!(project.open_model(file_name).unwrap().name(), "Recreated");
    }

    #[test]
    fn invalid_save_does_not_create_missing_models_directory() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let model = project.open_model(Utf8Path::new("invalid.hxm")).unwrap();
        let duplicate = test_component(&model, component_key!("dup").into(), Position::new(0, 0));
        model.set_components(vec![duplicate.clone(), duplicate]);

        assert!(model.save().is_err());
        assert!(!project.models_dir().exists());
    }

    #[test]
    fn opening_a_malformed_model_returns_the_read_error() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let file_name = Utf8Path::new("broken.hxm");
        fs::write(project.models_dir().join(file_name), "not JSON").unwrap();

        let error = project.open_model(file_name).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_json_syntax"
        );
    }

    #[test]
    fn edits_stay_detached_until_constant_snapshots_are_applied() {
        use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
        use hrafnix_domain::Icon;
        use hrafnix_domain::constant::{
            BackgroundDecorationKind, Dimension, FontSize, ForegroundDecorationKind, GuiMetadata,
            Rotation, TextDecoration,
        };
        use hrafnix_keys::{ParameterKey, VariableKey};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();
        let mut metadata: editable::Metadata = model.metadata().into();
        metadata.set_display_name("Detached edit".into());
        assert_eq!(model.metadata().display_name(), "Example");
        model.set_metadata(metadata.into());
        assert_eq!(clone.metadata().display_name(), "Detached edit");
        assert!(
            clone
                .metadata()
                .display_name()
                .ptr_eq(&project.shared_string_store().get("Detached edit"))
        );

        model.set_foreground_decorations(vec![ForegroundDecoration::new(
            "label".into(),
            Position::new(0, 0),
            Dimension::new(10, 10),
            ForegroundDecorationKind::Text(TextDecoration::new(
                "Label".into(),
                FontSize::new(1000),
            )),
        )]);
        model.set_background_decorations(vec![BackgroundDecoration::new(
            "frame".into(),
            Position::new(20, 20),
            Dimension::new(10, 10),
            BackgroundDecorationKind::Frame,
        )]);
        assert_eq!(clone.foreground_decorations().len(), 1);
        assert_eq!(clone.background_decorations().len(), 1);

        model.set_components(vec![ComponentInstance::new(
            component_key!("child").into(),
            hrafnix_domain::source::ComponentSource::File {
                path: "child.hxc".into(),
            },
            model.metadata(),
            Position::new(40, 40),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            Vec::new(),
            hrafnix_datastore::frozen::ParameterObjectFrozen::new(
                ParameterObjectDefinition::builder().finish(),
            ),
            Vec::new(),
        )]);
        let mut component: editable::ComponentInstance =
            model.components().first().unwrap().clone().into();
        component.set_position(editable::Position::new(80, 80));
        assert_eq!(
            clone.components().first().unwrap().position(),
            Position::new(40, 40)
        );
        model.set_components(vec![component.into()]);
        assert_eq!(
            clone.components().first().unwrap().position(),
            Position::new(80, 80)
        );

        model.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    ParameterKey::new("p_label".into()).unwrap(),
                    StringDefinition::new("Label"),
                )
                .finish(),
        );
        model.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    VariableKey::new("v_label".into()).unwrap(),
                    StringDefinition::new("Label"),
                )
                .finish(),
        );
        assert_eq!(clone.parameter_definition().count(), 1);
        assert_eq!(clone.variable_definition().count(), 1);
    }

    #[test]
    fn public_snapshots_release_every_model_data_lock() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let metadata = model.metadata();
        let foreground = model.foreground_decorations();
        let background = model.background_decorations();
        let settings = model.global_settings();
        let components = model.components();
        let connections = model.connections();
        let translations = model.translations();
        let parameters = model.parameter_definition();
        let variables = model.variable_definition();

        assert!(model.data.metadata.try_write().is_some());
        assert!(model.data.foreground_decorations.try_write().is_some());
        assert!(model.data.background_decorations.try_write().is_some());
        assert!(model.data.global_settings.try_write().is_some());
        assert!(model.data.components.try_write().is_some());
        assert!(model.data.connections.try_write().is_some());
        assert!(model.data.translations.try_write().is_some());
        assert!(model.data.parameter_definition.try_write().is_some());
        assert!(model.data.variable_definition.try_write().is_some());

        model.set_name("Updated");
        assert_eq!(metadata.display_name(), "Example");
        assert_eq!(model.name(), "Updated");
        assert_eq!(foreground, Vec::<ForegroundDecoration>::new());
        assert_eq!(background, Vec::<BackgroundDecoration>::new());
        assert_eq!(settings, model.global_settings());
        assert_eq!(components, Vec::<ComponentInstance>::new());
        assert_eq!(connections, Vec::<Connection>::new());
        assert_eq!(translations.language(), "en");
        assert_eq!(parameters.count(), 0);
        assert_eq!(variables.count(), 0);
    }

    #[test]
    fn metadata_interface_preserves_other_fields_and_interns_edits() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();
        let original = model.metadata();
        let path = model.file_path().to_path_buf();
        let hash = model.source_hash();

        model.set_name("New name");
        clone.set_description("New description");
        model.set_author("New author");
        assert_eq!(clone.name(), "New name");
        assert_eq!(model.description(), "New description");
        assert_eq!(clone.author(), "New author");
        assert_eq!(model.minimum_version(), original.minimum_version());
        assert_eq!(model.file_path(), path);
        assert_eq!(model.source_hash(), hash);
        assert_eq!(original.display_name(), "Example");
        for (value, text) in [
            (model.name(), "New name"),
            (model.description(), "New description"),
            (model.author(), "New author"),
        ] {
            assert!(value.ptr_eq(&project.shared_string_store().get(text)));
        }
    }

    #[test]
    fn concurrent_metadata_field_updates_do_not_overwrite_other_fields() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let name_model = model.clone();
        let name_barrier = Arc::clone(&barrier);
        let name = std::thread::spawn(move || {
            name_barrier.wait();
            name_model.set_name("Concurrent name");
        });
        let description_model = model.clone();
        let description = std::thread::spawn(move || {
            barrier.wait();
            description_model.set_description("Concurrent description");
        });
        name.join().unwrap();
        description.join().unwrap();
        assert_eq!(model.name(), "Concurrent name");
        assert_eq!(model.description(), "Concurrent description");
        assert_eq!(model.author(), "Hrafnix");
    }

    #[test]
    fn renaming_and_removing_a_component_updates_its_connections() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let position = Position::new(10, 10);
        let first: ComponentKey = component_key!("first").into();
        let second: ComponentKey = component_key!("second").into();
        let renamed: ComponentKey = component_key!("renamed").into();
        let component = test_component(&model, first.clone(), position);
        model.add_component(component.clone()).unwrap();
        assert!(model.add_component(component).is_err());
        model
            .add_component(test_component(
                &model,
                second.clone(),
                Position::new(100, 100),
            ))
            .unwrap();
        let wire = test_connection(position);
        model.set_connections(vec![wire.clone()]);

        assert!(model.rename_component(&first, second).is_err());
        assert_eq!(model.connections(), vec![wire]);
        model.rename_component(&first, renamed.clone()).unwrap();
        let wire = model.connection(0).unwrap();
        assert_eq!(wire.from_component(), &renamed);
        assert_eq!(wire.line().midpoints(), &[position]);
        assert!(model.component(&first).is_err());

        assert_eq!(model.remove_component(&renamed).unwrap().id(), &renamed);
        assert_eq!(model.components().len(), 1);
        assert_eq!(model.connections(), Vec::<Connection>::new());
    }

    #[test]
    fn updating_a_component_removes_connections_to_removed_ports() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let first: ComponentKey = component_key!("first").into();
        let second: ComponentKey = component_key!("second").into();
        let third: ComponentKey = component_key!("third").into();
        let output: PortKey = port_key!("out").into();
        let input: PortKey = port_key!("in").into();
        model
            .add_connection(first.clone(), output.clone(), second.clone(), input.clone())
            .unwrap();
        model
            .add_connection(second.clone(), output.clone(), third.clone(), input.clone())
            .unwrap();
        model.add_connection(third, output, first, input).unwrap();
        let kept = model.connections();

        let mut component: editable::ComponentInstance = model.component(&second).unwrap().into();
        component
            .ports_mut()
            .retain(|port| port.id().as_str() != "in");
        model.update_component(component.into()).unwrap();

        assert_eq!(model.connections(), kept[1..].to_vec());
        assert_eq!(model.component(&second).unwrap().ports().len(), 1);
    }

    #[test]
    fn save_persists_edits_and_refreshes_cached_snapshots() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let file_name = Utf8Path::new("example.hxm");
        let model = project.open_model(file_name).unwrap();
        model.set_name("Saved");
        model.validate().unwrap();
        assert_eq!(project.open_model(file_name).unwrap().name(), "Example");

        model.save().unwrap();

        let on_disk =
            hrafnix_files::formats::model::read_model_file(project.working_directory(), file_name)
                .unwrap();
        assert_eq!(on_disk.metadata().display_name(), "Saved");
        assert_eq!(project.open_model(file_name).unwrap().name(), "Saved");
    }

    #[test]
    fn concurrent_saves_persist_the_latest_edit_across_clones() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let file_name = Utf8Path::new("example.hxm");
        let model = project.open_model(file_name).unwrap();
        let barrier = Barrier::new(16);

        std::thread::scope(|scope| {
            for index in 0..16 {
                let model = model.clone();
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    for iteration in 0..8 {
                        model.set_name(format!("Saved {index}-{iteration}"));
                        model.save().unwrap();
                    }
                });
            }
        });

        let on_disk =
            hrafnix_files::formats::model::read_model_file(project.working_directory(), file_name)
                .unwrap();
        assert_eq!(on_disk.metadata().display_name(), &model.name());
        assert_eq!(project.open_model(file_name).unwrap().name(), model.name());
    }

    /// Creates a foreground text decoration snapshot for editing tests.
    fn test_foreground_decoration(
        id: &str,
        position: Position,
        text: &str,
    ) -> ForegroundDecoration {
        use hrafnix_domain::constant::{
            Dimension, FontSize, ForegroundDecorationKind, TextDecoration,
        };

        ForegroundDecoration::new(
            id.to_owned().into(),
            position,
            Dimension::new(10, 10),
            ForegroundDecorationKind::Text(TextDecoration::new(
                text.to_owned().into(),
                FontSize::new(1000),
            )),
        )
    }

    /// Creates a background frame decoration snapshot for editing tests.
    fn test_background_decoration(id: &str, position: Position) -> BackgroundDecoration {
        use hrafnix_domain::constant::{BackgroundDecorationKind, Dimension};

        BackgroundDecoration::new(
            id.to_owned().into(),
            position,
            Dimension::new(20, 20),
            BackgroundDecorationKind::Frame,
        )
    }

    #[test]
    fn foreground_decoration_crud_interns_and_preserves_other_entries() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();

        let first = test_foreground_decoration("title", Position::new(10, 10), "Title");
        let second = test_foreground_decoration("note", Position::new(40, 40), "Note");
        model.add_foreground_decoration(first.clone()).unwrap();
        model.add_foreground_decoration(second.clone()).unwrap();

        let snapshot = model.foreground_decoration("title").unwrap();
        assert!(model.data.foreground_decorations.try_write().is_some());
        assert!(
            snapshot
                .id()
                .ptr_eq(&project.shared_string_store().get("title"))
        );

        let mut edited: editable::ForegroundDecoration = snapshot.clone().into();
        edited.set_position(editable::Position::new(80, 80));
        edited.set_kind(editable::ForegroundDecorationKind::Text(
            editable::TextDecoration::new(
                "Updated title".to_owned().into(),
                editable::FontSize::new(1200),
            ),
        ));
        assert_eq!(clone.foreground_decoration("title").unwrap(), first);

        model.update_foreground_decoration(edited.into()).unwrap();
        let updated = clone.foreground_decoration("title").unwrap();
        assert_eq!(updated.position(), Position::new(80, 80));
        assert_eq!(
            clone.foreground_decorations(),
            vec![updated.clone(), second.clone()]
        );
        assert_eq!(snapshot, first);
        if let hrafnix_domain::constant::ForegroundDecorationKind::Text(text) = updated.kind() {
            assert!(
                text.text()
                    .ptr_eq(&project.shared_string_store().get("Updated title"))
            );
        } else {
            panic!("expected text decoration");
        }

        // Self-rename is a no-op.
        model
            .rename_foreground_decoration("title", "title")
            .unwrap();
        model
            .rename_foreground_decoration("title", "heading".to_owned())
            .unwrap();
        assert!(model.foreground_decoration("title").is_err());
        let renamed = clone.foreground_decoration("heading").unwrap();
        assert_eq!(renamed.position(), Position::new(80, 80));
        assert!(
            renamed
                .id()
                .ptr_eq(&project.shared_string_store().get("heading"))
        );

        let removed = model.remove_foreground_decoration("heading").unwrap();
        assert_eq!(removed, renamed);
        assert_eq!(clone.foreground_decorations(), vec![second]);
    }

    #[test]
    fn background_decoration_crud_interns_and_preserves_other_entries() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();

        let first = test_background_decoration("frame_a", Position::new(10, 10));
        let second = test_background_decoration("frame_b", Position::new(40, 40));
        model.add_background_decoration(first.clone()).unwrap();
        model.add_background_decoration(second.clone()).unwrap();

        let snapshot = model.background_decoration("frame_a").unwrap();
        assert!(model.data.background_decorations.try_write().is_some());
        assert!(
            snapshot
                .id()
                .ptr_eq(&project.shared_string_store().get("frame_a"))
        );

        let mut edited: editable::BackgroundDecoration = snapshot.clone().into();
        edited.set_position(editable::Position::new(90, 90));
        assert_eq!(clone.background_decoration("frame_a").unwrap(), first);

        model.update_background_decoration(edited.into()).unwrap();
        let updated = clone.background_decoration("frame_a").unwrap();
        assert_eq!(updated.position(), Position::new(90, 90));
        assert_eq!(
            clone.background_decorations(),
            vec![updated, second.clone()]
        );
        assert_eq!(snapshot, first);

        // Self-rename is a no-op.
        model
            .rename_background_decoration("frame_a", "frame_a")
            .unwrap();
        model
            .rename_background_decoration("frame_a", "frame_main".to_owned())
            .unwrap();
        assert!(model.background_decoration("frame_a").is_err());
        let renamed = clone.background_decoration("frame_main").unwrap();
        assert_eq!(renamed.position(), Position::new(90, 90));
        assert!(
            renamed
                .id()
                .ptr_eq(&project.shared_string_store().get("frame_main"))
        );

        let removed = model.remove_background_decoration("frame_main").unwrap();
        assert_eq!(removed, renamed);
        assert_eq!(clone.background_decorations(), vec![second]);
    }

    #[test]
    fn main_single_item_commands_participate_in_history() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        model
            .add_foreground_decoration(test_foreground_decoration(
                "label",
                Position::new(0, 0),
                "Label",
            ))
            .unwrap();
        let before = model.snapshot();
        model
            .rename_foreground_decoration("label", "caption")
            .unwrap();
        let renamed = model.snapshot();
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);
        let status = model.status();
        model
            .rename_foreground_decoration("label", "label")
            .unwrap();
        assert_eq!(model.status(), status);
        assert!(model.redo());
        assert_eq!(model.snapshot(), renamed);
        model.remove_foreground_decoration("caption").unwrap();
        assert!(model.undo());
        assert_eq!(model.snapshot(), renamed);
    }

    #[test]
    fn decoration_and_component_ids_share_one_document_namespace() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();

        let fg = test_foreground_decoration("fg_id", Position::new(0, 0), "Label");
        let bg = test_background_decoration("bg_id", Position::new(30, 0));
        let comp = test_component(
            &model,
            component_key!("comp_id").into(),
            Position::new(60, 0),
        );
        model.add_foreground_decoration(fg.clone()).unwrap();
        model.add_background_decoration(bg.clone()).unwrap();
        model.add_component(comp.clone()).unwrap();

        // Foreground add/rename collides with foreground, background, and component IDs.
        for occupied in ["fg_id", "bg_id", "comp_id"] {
            let err = model
                .add_foreground_decoration(test_foreground_decoration(
                    occupied,
                    Position::new(100, 0),
                    "Dup",
                ))
                .unwrap_err();
            assert_eq!(
                err.translate_data().message_key().as_str(),
                "files_duplicate_document_id"
            );
            if occupied != "fg_id" {
                let err = model
                    .rename_foreground_decoration("fg_id", occupied)
                    .unwrap_err();
                assert_eq!(
                    err.translate_data().message_key().as_str(),
                    "files_duplicate_document_id"
                );
            }
        }

        // Background add/rename collides with foreground, background, and component IDs.
        for occupied in ["fg_id", "bg_id", "comp_id"] {
            let err = model
                .add_background_decoration(test_background_decoration(
                    occupied,
                    Position::new(100, 0),
                ))
                .unwrap_err();
            assert_eq!(
                err.translate_data().message_key().as_str(),
                "files_duplicate_document_id"
            );
            if occupied != "bg_id" {
                let err = model
                    .rename_background_decoration("bg_id", occupied)
                    .unwrap_err();
                assert_eq!(
                    err.translate_data().message_key().as_str(),
                    "files_duplicate_document_id"
                );
            }
        }

        // Component add/rename collides with foreground and background decoration IDs.
        for occupied in [component_key!("fg_id"), component_key!("bg_id")] {
            let err = model
                .add_component(test_component(
                    &model,
                    occupied.into(),
                    Position::new(100, 0),
                ))
                .unwrap_err();
            assert_eq!(
                err.translate_data().message_key().as_str(),
                "files_duplicate_document_id"
            );
            let err = model
                .rename_component(&component_key!("comp_id").into(), occupied.into())
                .unwrap_err();
            assert_eq!(
                err.translate_data().message_key().as_str(),
                "files_duplicate_document_id"
            );
        }

        assert_eq!(model.foreground_decorations(), vec![fg]);
        assert_eq!(model.background_decorations(), vec![bg]);
        assert_eq!(model.components(), vec![comp]);
    }

    #[test]
    fn missing_and_ambiguous_decoration_selections_leave_state_unchanged() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();

        let fg = test_foreground_decoration("fg", Position::new(0, 0), "Label");
        for (decorations, id, key) in [
            (Vec::new(), "fg", "model_foreground_decoration_not_found"),
            (
                vec![fg.clone()],
                "missing",
                "model_foreground_decoration_not_found",
            ),
            (vec![fg.clone(), fg], "fg", "files_duplicate_document_id"),
        ] {
            model.set_foreground_decorations(decorations.clone());
            assert_eq!(
                model
                    .foreground_decoration(id)
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(
                model
                    .update_foreground_decoration(test_foreground_decoration(
                        id,
                        Position::new(50, 50),
                        "Changed",
                    ))
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(
                model
                    .rename_foreground_decoration(id, "other")
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(
                model
                    .remove_foreground_decoration(id)
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(model.foreground_decorations(), decorations);
        }

        let bg = test_background_decoration("bg", Position::new(0, 0));
        for (decorations, id, key) in [
            (Vec::new(), "bg", "model_background_decoration_not_found"),
            (
                vec![bg.clone()],
                "missing",
                "model_background_decoration_not_found",
            ),
            (vec![bg.clone(), bg], "bg", "files_duplicate_document_id"),
        ] {
            model.set_background_decorations(decorations.clone());
            assert_eq!(
                model
                    .background_decoration(id)
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(
                model
                    .update_background_decoration(test_background_decoration(
                        id,
                        Position::new(50, 50),
                    ))
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(
                model
                    .rename_background_decoration(id, "other")
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(
                model
                    .remove_background_decoration(id)
                    .unwrap_err()
                    .translate_data()
                    .message_key()
                    .as_str(),
                key
            );
            assert_eq!(model.background_decorations(), decorations);
        }
    }

    #[test]
    fn concurrent_decoration_adds_enforce_cross_layer_uniqueness_atomically() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let barrier = Barrier::new(8);
        let successes = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for index in 0..8 {
                let model = model.clone();
                let barrier = &barrier;
                handles.push(scope.spawn(move || {
                    barrier.wait();
                    if index % 2 == 0 {
                        model
                            .add_foreground_decoration(test_foreground_decoration(
                                "shared_id",
                                Position::new(0, 0),
                                "Label",
                            ))
                            .is_ok()
                    } else {
                        model
                            .add_background_decoration(test_background_decoration(
                                "shared_id",
                                Position::new(0, 0),
                            ))
                            .is_ok()
                    }
                }));
            }
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .filter(|succeeded| *succeeded)
                .count()
        });
        assert_eq!(successes, 1);
        assert_eq!(
            model.foreground_decorations().len() + model.background_decorations().len(),
            1
        );
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;
    use hrafnix_datastore::definition::{GlobalObjectDefinition, StringDefinition};
    use hrafnix_domain::constant::Position;
    use hrafnix_domain::editable;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::{GlobalKey, component_key, port_key};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Changes a staged endpoint's input role for duplicate-rule tests.
    fn set_second_input_type(model: &Model, port_type: PortType) {
        let id = component_key!("second").into();
        let mut component: editable::ComponentInstance = model.component(&id).unwrap().into();
        component
            .ports_mut()
            .iter_mut()
            .find(|port| port.id().as_str() == "in")
            .unwrap()
            .set_port_type(port_type);
        model.update_component(component.into()).unwrap();
    }

    /// Installs resolved endpoints for route-edit tests.
    fn set_connection_components(model: &Model) {
        let components = [
            (component_key!("first"), Position::new(0, 0)),
            (component_key!("second"), Position::new(20, 0)),
            (component_key!("third"), Position::new(40, 0)),
            (component_key!("fourth"), Position::new(60, 0)),
            (component_key!("fifth"), Position::new(80, 0)),
            (component_key!("sixth"), Position::new(100, 0)),
        ]
        .map(|(id, position)| test_component(model, id.into(), position));
        model.set_components(components.into());
    }

    /// Minimal model exercising all top-level fields.
    const MODEL: &str = r#"{
        "file-version": "1",
        "model": {
            "metadata": {
                "display-name": "Example",
                "description": "A model",
                "author": "Hrafnix",
                "minimum-version-major": 0,
                "minimum-version-minor": 1
            },
            "foreground_decorations": [],
            "background_decorations": [],
            "global_settings": [],
            "components": [],
            "connections": [],
            "translations": {"language": "en", "translations": {}},
            "parameter_definition": [],
            "variable_definition": []
        }
    }"#;

    /// Isolated project directory for model lifecycle tests.
    struct TestDirectory {
        /// Directory owned by this fixture.
        path: Utf8PathBuf,
    }

    impl TestDirectory {
        /// Creates a uniquely named project directory.
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = Utf8PathBuf::try_from(std::env::current_dir().unwrap())
                .unwrap()
                .join(format!(
                    "hrafnix-design-model-{}-{}",
                    std::process::id(),
                    NEXT_ID.fetch_add(1, Ordering::Relaxed)
                ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }

        /// Creates a project containing the minimal model.
        fn project(&self) -> Project {
            let project = Project::create(self.path.clone(), "test-project").unwrap();
            fs::create_dir(project.models_dir()).unwrap();
            fs::write(project.models_dir().join("example.hxm"), MODEL).unwrap();
            project
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.path).unwrap();
        }
    }

    /// Creates an unresolved component snapshot for single-item editing tests.
    fn test_component(model: &Model, id: ComponentKey, position: Position) -> ComponentInstance {
        use hrafnix_domain::constant::{
            Dimension, GuiMetadata, Port, PortGuiMetadata, PortLocation, Rotation,
        };
        use hrafnix_domain::icon::Icon;

        ComponentInstance::new(
            id,
            hrafnix_domain::source::ComponentSource::File {
                path: "child.hxc".into(),
            },
            model.metadata(),
            position,
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            vec![
                Port::new(
                    port_key!("out").into(),
                    "Output".into(),
                    PortType::Output(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(9, 5)),
                    false,
                ),
                Port::new(
                    port_key!("in").into(),
                    "Input".into(),
                    PortType::Input(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(0, 5)),
                    false,
                ),
            ],
            hrafnix_datastore::frozen::ParameterObjectFrozen::new(
                ParameterObjectDefinition::builder().finish(),
            ),
            Vec::new(),
        )
    }

    /// Creates a connection whose route distinguishes it from other list entries.
    fn test_connection(midpoint: Position) -> Connection {
        Connection::new(
            component_key!("first").into(),
            port_key!("out").into(),
            component_key!("second").into(),
            port_key!("in").into(),
            ConnectionLine::new(vec![midpoint]),
        )
    }

    #[test]
    fn create_edit_validate_save_reopen_updates_the_cache_and_preserves_history() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let metadata = Metadata::new(
            "Created".into(),
            "".into(),
            "".into(),
            MinimumVersion::new(0, 1),
        );
        let name = Utf8Path::new("created.hxm");
        let model = Model::create(&project, name, metadata.clone()).unwrap();
        assert_eq!(model.validate(), Ok(()));
        assert_eq!(model.status().revision(), 0);
        assert!(!model.status().is_dirty());
        assert_eq!(model.status().undo_count(), 0);
        let cached = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), name)
            .unwrap();
        let source_hash = model.source_hash();
        let source = fs::read(model.file_path()).unwrap();
        assert!(Model::create(&project, name, metadata).is_err());
        assert_eq!(fs::read(model.file_path()).unwrap(), source);
        assert!(cached.is_current());

        model.set_name("Saved edit");
        let clone = model.clone();
        assert!(clone.status().is_dirty());
        assert_eq!(clone.status().revision(), 1);
        assert_eq!(clone.validate(), Ok(()));
        clone.save().unwrap();
        assert!(!cached.is_current());
        assert!(!model.status().is_dirty());
        assert_eq!(model.status().undo_count(), 1);
        assert_eq!(model.status().revision(), 2);
        assert_eq!(model.source_hash(), source_hash);
        let reopened = Model::open(&project, name).unwrap();
        assert_eq!(reopened.name(), "Saved edit");
        assert_eq!(reopened.snapshot(), model.snapshot());
        assert_eq!(reopened.status().undo_count(), 0);
        assert!(clone.undo());
        assert_eq!(model.name(), "Created");
        assert!(model.status().is_dirty());
        assert!(model.redo());
        assert_eq!(clone.name(), "Saved edit");
        assert!(!clone.status().is_dirty());
    }

    #[test]
    fn invalid_current_model_state_cannot_replace_the_last_saved_file() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxm");
        let model = Model::open(&project, name).unwrap();
        let source = fs::read(model.file_path()).unwrap();
        let cached = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), name)
            .unwrap();
        let child = test_component(&model, component_key!("child").into(), Position::new(0, 0));
        model.set_components(vec![child.clone(), child]);
        let before = model.status();
        assert!(model.validate().unwrap_err().iter().any(|error| {
            error.translate_data().message_key().as_str() == "files_duplicate_component_id"
        }));
        assert!(model.save().is_err());
        assert_eq!(model.status(), before);
        assert!(model.status().is_dirty());
        assert_eq!(fs::read(model.file_path()).unwrap(), source);
        assert!(cached.is_current());
        assert!(model.undo());
        assert!(!model.status().is_dirty());
        assert_eq!(model.validate(), Ok(()));
    }

    #[test]
    fn instance_commands_are_undoable_and_cleanup_connections_in_one_step() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let first = test_component(&model, component_key!("first").into(), Position::new(0, 0));
        let second = test_component(
            &model,
            component_key!("second").into(),
            Position::new(20, 0),
        );
        model.add_component(first.clone()).unwrap();
        model.add_component(second.clone()).unwrap();
        let before = model.status();
        assert_eq!(
            model
                .add_component(first.clone())
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(model.status(), before);
        model
            .add_connection(
                first.id().clone(),
                port_key!("out").into(),
                second.id().clone(),
                port_key!("in").into(),
            )
            .unwrap();
        let (before, snapshot) = model.snapshot_with_status();
        let removed = model.remove_component(first.id()).unwrap();
        assert_eq!(removed, first);
        assert_eq!(model.components(), vec![second]);
        assert_eq!(model.connections(), Vec::<Connection>::new());
        assert_eq!(model.status().revision(), before.revision() + 1);
        assert_eq!(model.status().undo_count(), before.undo_count() + 1);
        assert!(model.undo());
        assert_eq!(model.snapshot(), snapshot);
        assert!(model.redo());
        assert_eq!(model.connections(), Vec::<Connection>::new());
        let before = model.status();
        assert!(model.remove_component(removed.id()).is_err());
        assert_eq!(model.status(), before);
    }

    #[test]
    fn renaming_a_component_rewrites_incident_endpoints_in_one_undo_step() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let first: ComponentKey = component_key!("first").into();
        let second: ComponentKey = component_key!("second").into();
        model.set_components(vec![
            test_component(&model, first.clone(), Position::new(0, 0)),
            test_component(&model, second.clone(), Position::new(20, 0)),
        ]);
        let renamed: ComponentKey = component_key!("renamed").into();
        let wire = |from: &ComponentKey, to: &ComponentKey, x| {
            Connection::new(
                from.clone(),
                port_key!("out").into(),
                to.clone(),
                port_key!("in").into(),
                ConnectionLine::new(vec![Position::new(x, 10)]),
            )
        };
        let unrelated = wire(&second, &second, 20);
        model.set_connections(vec![
            wire(&first, &second, 10),
            unrelated.clone(),
            wire(&second, &first, 30),
            wire(&first, &first, 40),
        ]);
        let (before, snapshot) = model.snapshot_with_status();
        let mut expected: editable::ComponentInstance = model.component(&first).unwrap().into();
        expected.set_id(renamed.clone());
        let expected: ComponentInstance = expected.into();
        let untouched = model.component(&second).unwrap();

        model.rename_component(&first, renamed.clone()).unwrap();

        assert_eq!(model.components(), vec![expected, untouched]);
        assert!(model.component(&first).is_err());
        assert_eq!(
            model.connections(),
            vec![
                wire(&renamed, &second, 10),
                unrelated,
                wire(&second, &renamed, 30),
                wire(&renamed, &renamed, 40),
            ]
        );
        let interned = project.shared_string_store().get("renamed");
        let instance = model.component(&renamed).unwrap();
        let self_wire = model.connection(3).unwrap();
        for id in [
            instance.id(),
            self_wire.from_component(),
            self_wire.to_component(),
        ] {
            assert!(id.as_shareable_string().ptr_eq(&interned));
        }
        assert_eq!(model.status().revision(), before.revision() + 1);
        assert_eq!(model.status().undo_count(), before.undo_count() + 1);
        let renamed_snapshot = model.snapshot();
        assert!(model.undo());
        assert_eq!(model.snapshot(), snapshot);
        assert!(model.redo());
        assert_eq!(model.snapshot(), renamed_snapshot);
    }

    #[test]
    fn rejected_and_noop_renames_preserve_state_and_redo() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let first: ComponentKey = component_key!("first").into();
        let second: ComponentKey = component_key!("second").into();
        let missing: ComponentKey = component_key!("missing").into();
        let duplicate = model.component(&second).unwrap();
        model
            .add_component(test_component(
                &model,
                missing.clone(),
                Position::new(40, 0),
            ))
            .unwrap();
        assert!(model.undo());
        let before = model.snapshot_with_status();

        model.rename_component(&first, first.clone()).unwrap();
        for (from, to, message) in [
            (&first, second.clone(), "files_duplicate_component_id"),
            (&missing, first.clone(), "model_component_not_found"),
        ] {
            let error = model.rename_component(from, to).unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), message);
        }
        assert_eq!(model.snapshot_with_status(), before);

        let mut components = model.components();
        components.push(duplicate);
        model.set_components(components);
        let before = model.snapshot_with_status();
        let error = model.rename_component(&second, missing).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(model.snapshot_with_status(), before);
    }

    #[test]
    fn selected_wire_keeps_its_original_slot_through_a_batch() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        set_second_input_type(&model, PortType::InputMulti(SignalKind::Scalar));
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        let third = test_connection(Position::new(30, 30));
        model.set_connections(vec![first.clone(), second.clone(), third.clone()]);
        let (status, before) = model.snapshot_with_status();
        let at = |index| ConnectionSelection::new(status, index);
        let bend = Position::new(40, 40);

        assert!(
            model
                .apply_edit(
                    status.revision(),
                    ModelEdit::new(
                        "model_history_update_connection",
                        vec![
                            ModelOperation::RemoveSelectedConnection(at(0)),
                            ModelOperation::RerouteConnection {
                                selection: at(2),
                                corner_points: vec![bend]
                            },
                        ],
                    )
                )
                .unwrap()
        );
        assert_eq!(
            model.connections(),
            vec![second.clone(), test_connection(bend)]
        );
        assert!(model.remove_selected_connection(at(0)).is_err());
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);

        let status = model.status();
        let at = |index| ConnectionSelection::new(status, index);
        let error = model
            .apply_edit(
                status.revision(),
                ModelEdit::new(
                    "model_history_update_connection",
                    vec![
                        ModelOperation::RemoveConnection {
                            from: (first.from_component().clone(), first.from_port().clone()),
                            to: (first.to_component().clone(), first.to_port().clone()),
                        },
                        ModelOperation::RerouteConnection {
                            selection: at(0),
                            corner_points: vec![],
                        },
                    ],
                ),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_connection_removed_in_edit"
        );
        assert_eq!(model.status(), status);
        assert_eq!(model.snapshot(), before);
        assert_eq!(model.remove_selected_connection(at(1)).unwrap(), second);
        assert_eq!(model.connections(), vec![first, third]);
    }

    #[test]
    fn updating_one_wire_checks_selection_and_preserves_other_routes() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        let from = (first.from_component(), first.from_port());
        let to = (first.to_component(), first.to_port());
        model.set_connections(vec![first.clone(), second.clone()]);
        let (status, snapshot) = model.snapshot_with_status();
        let route = vec![Position::new(30, 30), Position::new(40, 40)];
        for (from, to, index, message) in [
            (from, to, None, "model_connection_ambiguous"),
            (to, from, None, "model_connection_not_found"),
            (
                to,
                from,
                Some(1),
                "model_connection_index_endpoint_mismatch",
            ),
            (from, to, Some(2), "model_connection_index_out_of_bounds"),
        ] {
            let error = model
                .update_connection(from, to, index, status.revision(), route.clone())
                .unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), message);
            assert_eq!(model.snapshot_with_status(), (status, snapshot.clone()));
        }

        model
            .update_connection(from, to, Some(1), status.revision(), route.clone())
            .unwrap();
        let after = model.snapshot_with_status();
        assert_eq!(model.connection(0).unwrap(), first);
        assert_eq!(model.connection(1).unwrap().line().midpoints(), route);
        assert_eq!(
            model.history().undo()[0].label_key(),
            "model_history_update_connection"
        );
        assert!(model.undo());
        assert_eq!(model.snapshot(), snapshot);
        assert!(model.redo());
        assert_eq!(model.snapshot(), after.1);

        model.set_connections(vec![second]);
        let before_stale_edit = model.snapshot_with_status();
        let error = model
            .update_connection(from, to, Some(0), after.0.revision(), Vec::new())
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "model_connection_stale_revision"
        );
        assert_eq!(model.snapshot_with_status(), before_stale_edit);
        let current = model.status().revision();
        model
            .update_connection(from, to, None, current, vec![Position::new(20, 20)])
            .unwrap();
        assert_eq!(model.status().revision(), current);
        model
            .update_connection(from, to, None, current, Vec::new())
            .unwrap();
        assert_eq!(model.connection(0).unwrap().line().midpoints(), []);
    }

    #[test]
    fn batch_paste_is_one_labeled_undo_step() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let first = test_component(&model, component_key!("first").into(), Position::new(0, 0));
        let second = test_component(
            &model,
            component_key!("second").into(),
            Position::new(40, 0),
        );
        let wire = test_connection(Position::new(20, 10));
        let (status, before) = model.snapshot_with_status();
        let original_state = model.history().current();
        let label = "model_history_paste_selection";

        assert_eq!(
            model.apply_edit(
                status.revision(),
                ModelEdit::new(
                    label,
                    vec![
                        ModelOperation::AddComponent(first.clone()),
                        ModelOperation::AddComponent(second.clone()),
                        ModelOperation::AddConnection(wire.clone()),
                    ],
                ),
            ),
            Ok(true)
        );
        let history = model.history();
        assert_eq!(history.status().revision(), status.revision() + 1);
        assert_eq!(history.status().undo_count(), status.undo_count() + 1);
        assert_eq!(history.undo()[0].label_key(), label);
        assert_eq!(history.undo()[0].target(), original_state);
        assert_eq!(model.components(), vec![first, second]);
        assert_eq!(model.connections(), vec![wire]);
        let pasted = model.snapshot();
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);
        assert_eq!(model.history().redo()[0].label_key(), label);
        assert_eq!(model.redo_to(history.current()), Ok(true));
        assert_eq!(model.snapshot(), pasted);
    }

    #[test]
    fn failed_and_noop_batches_preserve_snapshot_and_redo() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let wire = test_connection(Position::new(20, 10));
        model.set_connections(vec![wire.clone()]);
        model.set_name("Undo me");
        assert!(model.undo());
        let history = model.history();
        let revision = history.status().revision();
        let before = model.snapshot();
        let label = "model_history_paste_selection";
        let first = wire.from_component().clone();
        let component = model.component(&first).unwrap();
        let error = model
            .apply_edit(
                revision,
                ModelEdit::new(
                    label,
                    vec![
                        ModelOperation::RemoveComponent(first.clone()),
                        ModelOperation::AddConnection(wire.clone()),
                    ],
                ),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "model_component_not_found"
        );
        let error = model
            .apply_edit(
                history.current().creation_revision(),
                ModelEdit::new(label, vec![ModelOperation::RemoveComponent(first)]),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "model_edit_stale_revision"
        );
        assert_eq!(
            model.apply_edit(
                revision,
                ModelEdit::new(
                    label,
                    vec![
                        ModelOperation::UpdateComponent(component),
                        ModelOperation::RemoveConnection {
                            from: (wire.from_component().clone(), wire.from_port().clone()),
                            to: (wire.to_component().clone(), wire.to_port().clone()),
                        },
                        ModelOperation::AddConnection(wire),
                    ],
                ),
            ),
            Ok(false)
        );
        assert_eq!(
            model.apply_edit(revision, ModelEdit::new(label, Vec::new())),
            Ok(false)
        );
        assert_eq!(model.snapshot(), before);
        assert_eq!(model.history(), history);
    }

    #[test]
    fn history_jumps_preserve_state_identity_and_action_labels() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let origin = model.history().current();
        let clone = model.clone();
        model.set_name("First edit");
        let first = model.history().current();
        model.save().unwrap();
        assert_eq!(model.history().current(), first);
        model.set_connections(vec![test_connection(Position::new(10, 10))]);
        let second = model.history().current();
        model.set_author("Third edit");
        let latest = clone.history();
        let snapshot = model.snapshot();
        assert_eq!(
            latest
                .undo()
                .iter()
                .map(|entry| entry.target())
                .collect::<Vec<_>>(),
            vec![second, first, origin]
        );
        let key = latest.undo()[1].label_key();
        assert_eq!(key, "model_history_replace_connections");
        assert_eq!(
            project
                .translation_map()
                .get_translation(key, "en", None)
                .unwrap()
                .as_str(),
            "Replace connections"
        );

        assert_eq!(model.undo_to(first), Ok(true));
        let history = clone.history();
        assert!(!history.status().is_dirty());
        assert_eq!(history.current(), first);
        assert_eq!(history.status().revision(), latest.status().revision() + 1);
        assert_eq!(history.redo()[0].target(), second);
        assert_eq!(history.redo()[0].label_key(), key);
        assert_eq!(history.redo()[1].target(), latest.current());
        assert_eq!(model.undo_to(first), Ok(false));
        assert!(model.undo_to(latest.current()).is_err());
        assert_eq!(model.history(), history);

        assert_eq!(clone.redo_to(latest.current()), Ok(true));
        assert_eq!(model.snapshot(), snapshot);
        assert_eq!(model.history().current(), latest.current());
        assert_eq!(model.history().undo(), latest.undo());
        assert_eq!(model.undo_to(first), Ok(true));
        model.set_name("New branch");
        let branched = model.history();
        assert!(model.redo_to(latest.current()).is_err());
        assert_eq!(model.history(), branched);

        for edit in 0..crate::HISTORY_LIMIT {
            model.set_name(edit.to_string());
        }
        let retained = model.history();
        assert_eq!(retained.undo().len(), crate::HISTORY_LIMIT);
        assert!(model.undo_to(origin).is_err());
        assert_eq!(model.history(), retained);
    }

    #[test]
    fn model_history_caps_at_hundred_and_noops_preserve_redo() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        for edit in 1..=101 {
            model.set_name(format!("Edit {edit}"));
        }
        assert_eq!(model.status().undo_count(), crate::HISTORY_LIMIT);
        for _ in 0..crate::HISTORY_LIMIT {
            assert!(model.undo());
        }
        assert_eq!(model.name(), "Edit 1");
        let before = model.status();
        model.set_name(model.name());
        assert!(
            model
                .remove_component(&component_key!("missing").into())
                .is_err()
        );
        assert!(!model.undo());
        assert_eq!(model.status(), before);
        assert_eq!(model.status().redo_count(), crate::HISTORY_LIMIT);
        model.set_description("New branch");
        assert!(!model.redo());
        assert_eq!(model.status().redo_count(), 0);
    }

    #[test]
    fn snapshots_and_revisions_are_coherent_during_concurrent_updates() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        std::thread::scope(|scope| {
            let writer = model.clone();
            scope.spawn(move || {
                for revision in 1..=50 {
                    writer.set_name(format!("Revision {revision}"));
                }
            });
            for _ in 0..50 {
                let (status, snapshot) = model.snapshot_with_status();
                if status.revision() == 0 {
                    assert_eq!(snapshot.metadata().display_name(), "Example");
                } else {
                    assert_eq!(
                        snapshot.metadata().display_name().as_str(),
                        format!("Revision {}", status.revision())
                    );
                }
            }
        });
        assert_eq!(model.status().revision(), 50);
        assert_eq!(model.status().undo_count(), 50);
    }

    #[test]
    fn creation_rejects_bad_names_before_creating_a_document_directory() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let error = Model::create(
            &project,
            Utf8Path::new("../bad.hxm"),
            Metadata::new(
                "Bad".into(),
                "".into(),
                "".into(),
                MinimumVersion::new(0, 1),
            ),
        )
        .unwrap_err();
        assert_eq!(
            error
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_invalid_file_name"
        );
        assert!(!project.models_dir().exists());
    }

    fn assert_undoable(model: &Model, edit: impl FnOnce()) {
        let before = model.snapshot();
        let revision = model.status().revision();
        edit();
        let after = model.snapshot();
        assert_ne!(before, after);
        assert_eq!(model.status().revision(), revision + 1);
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);
        assert!(model.redo());
        assert_eq!(model.snapshot(), after);
    }

    #[test]
    fn every_editable_model_field_participates_in_undo_and_redo() {
        use hrafnix_domain::constant::{
            BackgroundDecorationKind, Dimension, FontSize, ForegroundDecorationKind, TextDecoration,
        };
        use hrafnix_keys::{ParameterKey, VariableKey};
        use std::collections::BTreeMap;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        assert_undoable(&model, || {
            let mut metadata: editable::Metadata = model.metadata().into();
            metadata.set_display_name("Edited metadata".into());
            model.set_metadata(metadata.into());
        });
        assert_undoable(&model, || {
            model.set_foreground_decorations(vec![ForegroundDecoration::new(
                "label".into(),
                Position::new(0, 0),
                Dimension::new(10, 10),
                ForegroundDecorationKind::Text(TextDecoration::new(
                    "Label".into(),
                    FontSize::new(1000),
                )),
            )]);
        });
        assert_undoable(&model, || {
            model.set_background_decorations(vec![BackgroundDecoration::new(
                "frame".into(),
                Position::new(20, 20),
                Dimension::new(10, 10),
                BackgroundDecorationKind::Frame,
            )]);
        });
        assert_undoable(&model, || {
            model.set_global_settings(GlobalObjectFrozen::new(
                GlobalObjectDefinition::builder()
                    .with(
                        GlobalKey::new("g_label".into()).unwrap(),
                        StringDefinition::new_with_default("Label", "Original"),
                    )
                    .finish(),
            ));
        });
        assert_undoable(&model, || {
            let mut settings = model.global_settings().thaw();
            settings
                .get_mut("g_label")
                .unwrap()
                .get_mut_string()
                .unwrap()
                .set("Updated");
            model.merge_global_settings(&settings.freeze());
        });
        assert_undoable(&model, || {
            model.set_components(vec![test_component(
                &model,
                component_key!("first").into(),
                Position::new(0, 0),
            )]);
        });
        assert_undoable(&model, || {
            model.set_connections(vec![test_connection(Position::new(80, 80))]);
        });
        assert_undoable(&model, || {
            model.set_translations(Translations::new("de".into(), BTreeMap::new()));
        });
        assert_undoable(&model, || {
            model.set_parameter_definition(
                ParameterObjectDefinition::builder()
                    .with(
                        ParameterKey::new("p_label".into()).unwrap(),
                        StringDefinition::new("Label"),
                    )
                    .finish(),
            );
        });
        assert_undoable(&model, || {
            model.set_variable_definition(
                VariableObjectDefinition::builder()
                    .with(
                        VariableKey::new("v_label".into()).unwrap(),
                        StringDefinition::new("Label"),
                    )
                    .finish(),
            );
        });
    }

    #[test]
    fn save_io_failure_keeps_revision_dirty_flag_and_cached_snapshot() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxm");
        let model = Model::open(&project, name).unwrap();
        let bytes = fs::read(model.file_path()).unwrap();
        let cached = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), name)
            .unwrap();
        model.set_name("Unsaved");
        let status = model.status();
        let original_permissions = fs::metadata(model.file_path()).unwrap().permissions();
        let mut read_only = original_permissions.clone();
        read_only.set_readonly(true);
        fs::set_permissions(model.file_path(), read_only).unwrap();
        let result = model.save();
        fs::set_permissions(model.file_path(), original_permissions).unwrap();
        assert!(result.is_err());
        assert_eq!(model.status(), status);
        assert!(model.status().is_dirty());
        assert_eq!(fs::read(model.file_path()).unwrap(), bytes);
        assert!(cached.is_current());
    }

    #[test]
    fn independent_projects_do_not_silently_overwrite_concurrent_model_saves() {
        let directory = TestDirectory::new();
        let project = directory.project();
        project.save().unwrap();
        let other_project = Project::open(project.working_directory().to_owned()).unwrap();
        let name = Utf8Path::new("example.hxm");
        let first = Model::open(&project, name).unwrap();
        let second = Model::open(&other_project, name).unwrap();
        let source_hash = first.source_hash();
        first.set_name("First writer");
        second.set_name("Second writer");
        let before = [first.status(), second.status()];
        let barrier = std::sync::Barrier::new(2);
        let results = std::thread::scope(|scope| {
            let first = scope.spawn(|| {
                barrier.wait();
                first.save()
            });
            let second = scope.spawn(|| {
                barrier.wait();
                second.save()
            });
            [first.join().unwrap(), second.join().unwrap()]
        });
        let (winner, stale, stale_status) = match results {
            [Ok(()), Err(errors)] => {
                assert_eq!(
                    errors
                        .first()
                        .unwrap()
                        .translate_data()
                        .message_key()
                        .as_str(),
                    "files_save_conflict"
                );
                (&first, &second, before[1])
            }
            [Err(errors), Ok(())] => {
                assert_eq!(
                    errors
                        .first()
                        .unwrap()
                        .translate_data()
                        .message_key()
                        .as_str(),
                    "files_save_conflict"
                );
                (&second, &first, before[0])
            }
            other => panic!("expected exactly one successful save: {other:?}"),
        };
        assert_eq!(stale.status(), stale_status);
        assert!(stale.status().is_dirty());
        let written =
            hrafnix_files::formats::model::read_model_file(project.working_directory(), name)
                .unwrap();
        assert_eq!(written.metadata().display_name(), &winner.name());

        stale.save_overwriting().unwrap();
        assert!(!stale.status().is_dirty());
        let clone = stale.clone();
        clone.set_name("Clone's follow-up");
        clone.save().unwrap();
        assert_eq!(clone.source_hash(), source_hash);
        assert!(!stale.status().is_dirty());
        assert!(winner.save().is_err());
    }

    #[test]
    fn full_validation_reports_unconnected_requirements_but_draft_saves_allow_them() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxm");
        let model = Model::open(&project, name).unwrap();
        let mut child: editable::ComponentInstance =
            test_component(&model, component_key!("child").into(), Position::new(0, 0)).into();
        child.ports_mut().first_mut().unwrap().set_required(true);
        model.add_component(child.into()).unwrap();
        let errors = model.validate().unwrap_err();
        assert!(errors.iter().any(|error| {
            error.translate_data().message_key().as_str() == "files_required_ports_unconnected"
        }));
        model.save().unwrap();
        assert!(!model.status().is_dirty());
        let reopened = Model::open(&project, name).unwrap();
        assert_eq!(reopened.snapshot(), model.snapshot());
        assert!(reopened.validate().is_err());
    }

    #[test]
    fn forks_copy_current_state_into_independent_locks_and_fresh_history() {
        use hrafnix_domain::constant::{
            BackgroundDecorationKind, Dimension, FontSize, ForegroundDecorationKind, TextDecoration,
        };
        use hrafnix_keys::{ParameterKey, VariableKey};
        use std::collections::BTreeMap;

        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        source.set_name("Current source");
        source.set_foreground_decorations(vec![ForegroundDecoration::new(
            "label".into(),
            Position::new(0, 0),
            Dimension::new(10, 10),
            ForegroundDecorationKind::Text(TextDecoration::new(
                "Label".into(),
                FontSize::new(1000),
            )),
        )]);
        source.set_background_decorations(vec![BackgroundDecoration::new(
            "frame".into(),
            Position::new(100, 100),
            Dimension::new(10, 10),
            BackgroundDecorationKind::Frame,
        )]);
        source.set_global_settings(GlobalObjectFrozen::new(
            GlobalObjectDefinition::builder()
                .with(
                    GlobalKey::new("g_label".into()).unwrap(),
                    StringDefinition::new("Global"),
                )
                .finish(),
        ));
        source.set_components(vec![
            test_component(
                &source,
                component_key!("first").into(),
                Position::new(20, 20),
            ),
            test_component(
                &source,
                component_key!("second").into(),
                Position::new(40, 40),
            ),
        ]);
        source.set_connections(vec![test_connection(Position::new(80, 80))]);
        source.set_translations(Translations::new("de".into(), BTreeMap::new()));
        source.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    ParameterKey::new("p_label".into()).unwrap(),
                    StringDefinition::new("Parameter"),
                )
                .finish(),
        );
        source.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    VariableKey::new("v_label".into()).unwrap(),
                    StringDefinition::new("Variable"),
                )
                .finish(),
        );
        source.set_name("Undone source name");
        assert!(source.undo());
        let (source_status, snapshot) = source.snapshot_with_status();
        let fork = source.fork(Utf8Path::new("copy.hxm")).unwrap();
        assert_eq!(fork.snapshot(), snapshot);
        assert_eq!(source.status(), source_status);
        assert_eq!(fork.status().revision(), 0);
        assert_eq!(fork.status().undo_count(), 0);
        assert_eq!(fork.status().redo_count(), 0);
        assert!(fork.status().is_dirty());
        assert!(!fork.undo());
        assert!(!fork.redo());
        assert!(!fork.file_path().exists());
        assert_eq!(fork.file_path(), project.models_dir().join("copy.hxm"));
        assert_eq!(fork.source_hash(), source.source_hash());
        assert!(fork.name().ptr_eq(&source.name()));
        for shared in [
            Arc::ptr_eq(&source.data.history, &fork.data.history),
            Arc::ptr_eq(&source.data.metadata, &fork.data.metadata),
            Arc::ptr_eq(
                &source.data.foreground_decorations,
                &fork.data.foreground_decorations,
            ),
            Arc::ptr_eq(
                &source.data.background_decorations,
                &fork.data.background_decorations,
            ),
            Arc::ptr_eq(&source.data.global_settings, &fork.data.global_settings),
            Arc::ptr_eq(&source.data.components, &fork.data.components),
            Arc::ptr_eq(&source.data.connections, &fork.data.connections),
            Arc::ptr_eq(&source.data.translations, &fork.data.translations),
            Arc::ptr_eq(
                &source.data.parameter_definition,
                &fork.data.parameter_definition,
            ),
            Arc::ptr_eq(
                &source.data.variable_definition,
                &fork.data.variable_definition,
            ),
        ] {
            assert!(!shared);
        }
        source.set_name("Source only");
        assert_eq!(fork.name(), "Current source");
        let clone = fork.clone();
        clone.set_name("Fork only");
        assert_eq!(fork.name(), "Fork only");
        assert_eq!(source.name(), "Source only");
        assert_eq!(fork.status().revision(), 1);
        assert!(clone.undo());
        assert_eq!(fork.name(), "Current source");
        assert!(fork.status().is_dirty());
        assert_eq!(source.name(), "Source only");
    }

    #[test]
    fn fork_saves_create_the_new_destination_then_update_it_without_touching_the_source() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let bytes = fs::read(source.file_path()).unwrap();
        let cached_source = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), Utf8Path::new("example.hxm"))
            .unwrap();
        let name = Utf8Path::new("copy.hxm");
        let fork = source.fork(name).unwrap();
        assert!(fork.status().is_dirty());
        fork.save().unwrap();
        assert_eq!(fork.status().revision(), 1);
        assert!(!fork.status().is_dirty());
        assert_eq!(fork.status().undo_count(), 0);
        let cached_copy = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), name)
            .unwrap();
        let clone = fork.clone();
        clone.set_name("Saved copy");
        clone.save().unwrap();
        assert!(!fork.status().is_dirty());
        assert!(!cached_copy.is_current());
        assert!(cached_source.is_current());
        assert_eq!(fs::read(source.file_path()).unwrap(), bytes);
        assert_eq!(source.status().revision(), 0);
        assert!(!source.status().is_dirty());
        assert_eq!(
            Model::open(&project, name).unwrap().snapshot(),
            fork.snapshot()
        );
        assert!(fork.undo());
        assert!(fork.status().is_dirty());
        assert_eq!(fork.name(), source.name());
    }

    #[test]
    fn fork_first_save_never_overwrites_an_existing_or_concurrently_created_destination() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let name = Utf8Path::new("occupied.hxm");
        let fork = source.fork(name).unwrap();
        fs::write(fork.file_path(), MODEL).unwrap();
        let cached = project
            .data()
            .file_cache()
            .read_model_file(project.working_directory(), name)
            .unwrap();
        fork.set_name("Must not overwrite");
        let before = fork.status();
        assert!(fork.save().is_err());
        assert!(fork.save_overwriting().is_err());
        assert_eq!(fork.status(), before);
        assert!(fork.status().is_dirty());
        assert_eq!(fs::read_to_string(fork.file_path()).unwrap(), MODEL);
        assert!(cached.is_current());
        fs::remove_file(fork.file_path()).unwrap();
        fork.save().unwrap();
        assert!(!cached.is_current());
        assert!(!fork.status().is_dirty());
        assert_eq!(
            Model::open(&project, name).unwrap().name(),
            "Must not overwrite"
        );
    }

    #[test]
    fn forks_reject_invalid_or_identical_destinations_without_side_effects() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let before = source.status();
        for (name, key) in [
            ("example.hxm", "design_fork_same_destination"),
            ("../copy.hxm", "files_invalid_file_name"),
            ("nested/copy.hxm", "files_invalid_file_name"),
            ("copy.hxc", "files_invalid_file_name"),
        ] {
            let error = source.fork(Utf8Path::new(name)).unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
        }
        assert_eq!(source.status(), before);
        assert_eq!(fs::read_dir(project.models_dir()).unwrap().count(), 1);
    }

    #[test]
    fn forks_capture_coherent_topology_during_concurrent_instance_commands() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let first = test_component(&source, component_key!("first").into(), Position::new(0, 0));
        let second = test_component(
            &source,
            component_key!("second").into(),
            Position::new(40, 0),
        );
        source.add_component(first.clone()).unwrap();
        source.add_component(second).unwrap();
        source
            .add_connection(
                first.id().clone(),
                port_key!("out").into(),
                component_key!("second").into(),
                port_key!("in").into(),
            )
            .unwrap();
        std::thread::scope(|scope| {
            let writer = source.clone();
            scope.spawn(move || {
                for _ in 0..50 {
                    writer.remove_component(first.id()).unwrap();
                    assert!(writer.undo());
                }
            });
            for index in 0..50 {
                let fork = source
                    .fork(&Utf8PathBuf::from(format!("copy_{index}.hxm")))
                    .unwrap();
                let snapshot = fork.snapshot();
                assert!(matches!(
                    (snapshot.components().len(), snapshot.connections().len()),
                    (2, 1) | (1, 0)
                ));
                assert_eq!(fork.status().revision(), 0);
                assert_eq!(fork.status().undo_count(), 0);
            }
        });
        assert_eq!(fs::read_dir(project.models_dir()).unwrap().count(), 1);
    }

    #[test]
    fn copying_to_another_project_defers_full_replacement_until_save() {
        let source_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let source = Model::open(&source_project, Utf8Path::new("example.hxm")).unwrap();
        source.set_name("Source current data");
        source.set_components(vec![test_component(
            &source,
            component_key!("source_child").into(),
            Position::new(0, 0),
        )]);
        let target_directory = TestDirectory::new();
        let target_project =
            Project::create(target_directory.path.clone(), "target-project").unwrap();
        let name = Utf8Path::new("example.hxm");
        let old_target = Model::create(
            &target_project,
            name,
            Metadata::new(
                "Old target".into(),
                "".into(),
                "".into(),
                MinimumVersion::new(0, 1),
            ),
        )
        .unwrap();
        old_target
            .add_component(test_component(
                &old_target,
                component_key!("target_child").into(),
                Position::new(40, 0),
            ))
            .unwrap();
        old_target.save().unwrap();
        let old_bytes = fs::read(old_target.file_path()).unwrap();
        let source_bytes = fs::read(source.file_path()).unwrap();
        let source_status = source.status();
        let target_status = old_target.status();
        let cached_target = target_project
            .data()
            .file_cache()
            .read_model_file(target_project.working_directory(), name)
            .unwrap();
        let target_name = target_project
            .shared_string_store()
            .get("Source current data".to_owned());
        assert!(!source.name().ptr_eq(&target_name));
        let copy = source.copy_to_project(&target_project, name).unwrap();
        assert_eq!(copy.snapshot(), source.snapshot());
        assert_eq!(copy.file_path(), target_project.models_dir().join(name));
        assert_eq!(copy.status().revision(), 0);
        assert!(copy.status().is_dirty());
        assert_eq!(copy.status().undo_count(), 0);
        assert_eq!(copy.status().redo_count(), 0);
        assert!(copy.name().ptr_eq(&target_name));
        assert_eq!(source.status(), source_status);
        assert_eq!(old_target.status(), target_status);
        assert_eq!(fs::read(copy.file_path()).unwrap(), old_bytes);
        assert!(cached_target.is_current());
        copy.save().unwrap();
        assert!(!cached_target.is_current());
        assert!(!copy.status().is_dirty());
        let reopened = Model::open(&target_project, name).unwrap();
        assert_eq!(reopened.snapshot(), copy.snapshot());
        assert!(
            reopened
                .component(&component_key!("target_child").into())
                .is_err()
        );
        assert_eq!(reopened.components().len(), 1);
        assert_eq!(fs::read(source.file_path()).unwrap(), source_bytes);
        assert_eq!(source.status(), source_status);
        assert_eq!(target_project.name(), "target-project");
        assert_eq!(old_target.name(), "Old target");
        copy.set_description("Copied document only");
        assert_eq!(copy.description(), "Copied document only");
        assert_ne!(source.description(), copy.description());
        assert!(copy.undo());
        assert!(!copy.status().is_dirty());
    }

    #[test]
    fn raw_cross_project_copies_do_not_require_source_files_or_target_directories() {
        let source_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let source = Model::open(&source_project, Utf8Path::new("example.hxm")).unwrap();
        source.set_name("Unsaved current state");
        fs::remove_file(source.file_path()).unwrap();
        let target_directory = TestDirectory::new();
        let target_project =
            Project::create(target_directory.path.clone(), "target-project").unwrap();
        let before = source.status();
        assert!(!target_project.models_dir().exists());
        assert!(
            source
                .copy_to_project(&target_project, Utf8Path::new("../bad.hxm"))
                .is_err()
        );
        let copy = source
            .copy_to_project(&target_project, Utf8Path::new("copy.hxm"))
            .unwrap();
        assert_eq!(copy.snapshot(), source.snapshot());
        assert!(!target_project.models_dir().exists());
        assert_eq!(source.status(), before);
        copy.save().unwrap();
        assert_eq!(
            Model::open(&target_project, Utf8Path::new("copy.hxm"))
                .unwrap()
                .name(),
            "Unsaved current state"
        );
        assert!(!source.file_path().exists());
        assert!(source.status().is_dirty());
    }

    #[test]
    fn verify_evaluates_globals_and_reports_each_failing_immediate_instance() {
        use crate::component::Component;
        use hrafnix_datastore::definition::NumberDefinition;
        use hrafnix_domain::Icon;
        use hrafnix_domain::constant::{Dimension, GuiMetadata, Rotation};
        use hrafnix_keys::{global_key, parameter_key, variable_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = Model::open(&project, Utf8Path::new("example.hxm")).unwrap();
        let child = Component::create(
            &project,
            Utf8Path::new("child.hxc"),
            model.metadata(),
            GuiMetadata::new(Dimension::new(20, 20), Icon::File("child.svg".into())),
        )
        .unwrap();
        model.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_input"),
                    NumberDefinition::new_with_default("Input", "2.0"),
                )
                .finish(),
        );
        model.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_output"),
                    NumberDefinition::new_with_default("Output", "p_input * 2.0"),
                )
                .finish(),
        );
        model.set_global_settings(GlobalObjectFrozen::new(
            GlobalObjectDefinition::builder()
                .with(
                    global_key!("g_scale"),
                    NumberDefinition::new_with_default("Scale", "v_output + 1.0"),
                )
                .finish(),
        ));
        let child_parameters = |expression| {
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_scale"),
                    NumberDefinition::new_with_default("Scale", expression),
                )
                .finish()
        };
        child.set_parameter_definition(child_parameters("g_scale + v_output + p_input"));
        model
            .add_component(
                child
                    .instantiate(
                        component_key!("valid").into(),
                        Position::new(50, 0),
                        Rotation::Degrees0,
                    )
                    .unwrap(),
            )
            .unwrap();
        fs::remove_file(child.file_path()).unwrap();
        assert_eq!(model.verify(), Ok(()));

        child.set_parameter_definition(child_parameters("g_scale / 0.0"));
        for id in [component_key!("first"), component_key!("second")] {
            model
                .add_component(
                    child
                        .instantiate(id.into(), Position::new(0, 0), Rotation::Degrees0)
                        .unwrap(),
                )
                .unwrap();
        }

        let diagnostics = model.verify().unwrap_err();
        assert!(
            diagnostics.iter().any(|message| {
                message.translate_data().message_key() == "files_canvas_overlap"
            })
        );
        let failing_instances: Vec<_> = diagnostics
            .iter()
            .filter(|message| message.category() == MessageCategory::ExpressionEvaluation)
            .map(|message| message.object_path().unwrap().object_key().as_str())
            .collect();
        assert_eq!(failing_instances, ["first", "second"]);
    }
}
