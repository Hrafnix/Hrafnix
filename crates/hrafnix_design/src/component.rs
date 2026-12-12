use crate::common;
use crate::connection::{self, ConnectionSlots};
use crate::history::{self, History};
use crate::project::{Project, ProjectData};
use crate::{ConnectionSelection, DocumentHistory, DocumentStatus, HistoryStateId};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
use hrafnix_domain::constant;
use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, ConnectionLine, ForegroundDecoration,
    GuiMetadata, InterfaceComponent, Metadata, Port, Position, Translations,
};
use hrafnix_domain::editable;
use hrafnix_domain::source::ComponentSource;
use hrafnix_domain::{minimum_version::MinimumVersion, port::PortType};
use hrafnix_files::cache::FileWriteMode;
use hrafnix_files::data::component::ComponentFile;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use parking_lot::{Mutex, RwLock};
use std::sync::Arc;

/// One operation in a component edit, applied after the preceding operations.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ComponentOperation {
    /// Adds an exposed port, rejecting an occupied ID.
    AddPort(Port),
    /// Replaces an exposed port with the same ID.
    UpdatePort(Port),
    /// Renames an exposed port, updating its interface node and internal wires.
    RenamePort {
        /// Current exposed-port ID.
        id: PortKey,
        /// New exposed-port ID.
        new_id: PortKey,
    },
    /// Removes an exposed port, its interface node, and that node's incident wires.
    RemovePort(PortKey),
    /// Inserts a nested instance, rejecting IDs used by instances or interface nodes.
    AddComponent(ComponentInstance),
    /// Replaces a nested instance with the same ID.
    UpdateComponent(ComponentInstance),
    /// Renames a nested instance and rewrites its incident endpoints.
    RenameComponent {
        /// Current instance ID.
        id: ComponentKey,
        /// New instance ID.
        new_id: ComponentKey,
    },
    /// Removes a nested instance and its incident connections.
    RemoveComponent(ComponentKey),
    /// Adds an interface node for an existing, unbound exposed port.
    AddInterfaceComponent(InterfaceComponent),
    /// Replaces an exposed-port interface node with the same ID.
    UpdateInterfaceComponent(InterfaceComponent),
    /// Renames an interface node and rewrites its incident endpoints.
    RenameInterfaceComponent {
        /// Current interface node ID.
        id: ComponentKey,
        /// New interface node ID.
        new_id: ComponentKey,
    },
    /// Removes an interface node and its incident wires, leaving its exposed port.
    RemoveInterfaceComponent(ComponentKey),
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
pub struct ComponentEdit {
    /// Translation key for the action displayed in history.
    label_key: &'static str,
    /// Operations to apply in order.
    operations: Vec<ComponentOperation>,
}

impl ComponentEdit {
    /// Creates a batch with an action label key from the frontend's translation catalog.
    #[must_use]
    pub const fn new(label_key: &'static str, operations: Vec<ComponentOperation>) -> Self {
        Self {
            label_key,
            operations,
        }
    }
}

/// Values swapped by one component command.
#[derive(Debug, PartialEq)]
enum ComponentChange {
    /// Descriptive metadata.
    Metadata(Metadata),
    /// External drawing metadata.
    Gui(GuiMetadata),
    /// Exposed ports.
    Ports(Vec<Port>),
    /// Foreground decorations.
    Foreground(Vec<ForegroundDecoration>),
    /// Background decorations.
    Background(Vec<BackgroundDecoration>),
    /// Nested instances.
    Components(Vec<ComponentInstance>),
    /// Exposed-port interface nodes.
    Interfaces(Vec<InterfaceComponent>),
    /// Internal connections.
    Connections(Vec<Connection>),
    /// Source text and translations.
    Translations(Translations),
    /// Parameter definitions.
    Parameters(ParameterObjectDefinition),
    /// Variable definitions.
    Variables(VariableObjectDefinition),
    /// Several fields changed by one atomic command.
    Batch(Vec<Self>, &'static str),
}

impl ComponentChange {
    /// Identifies the action independently of its current swap direction.
    const fn label_key(&self) -> &'static str {
        match self {
            Self::Metadata(_) => "component_history_edit_metadata",
            Self::Gui(_) => "component_history_edit_gui",
            Self::Ports(_) => "component_history_edit_ports",
            Self::Foreground(_) => "model_history_edit_foreground",
            Self::Background(_) => "model_history_edit_background",
            Self::Components(_) => "component_history_edit_instances",
            Self::Interfaces(_) => "component_history_edit_interfaces",
            Self::Connections(_) => "component_history_edit_connections",
            Self::Translations(_) => "model_history_edit_translations",
            Self::Parameters(_) => "model_history_edit_parameters",
            Self::Variables(_) => "model_history_edit_variables",
            Self::Batch(_, key) => key,
        }
    }
}

/// Shared user-component snapshots, with an independent lock for each editable field.
#[derive(Debug, Clone)]
pub(crate) struct ComponentData {
    /// Serializes edits, coherent snapshots, and saves across clones.
    history: Arc<Mutex<History<ComponentChange>>>,
    /// Destination policy or last published version, shared across clones.
    destination: Arc<Mutex<FileWriteMode>>,
    /// Validated local filename used for persistence.
    file_name: Arc<Utf8PathBuf>,
    /// Forks exclusively create their destination on the first successful save.
    /// Resources owned by the containing project.
    project_data: ProjectData,
    /// Absolute destination path; it may not exist yet for an unsaved copy.
    file_path: Arc<Utf8PathBuf>,
    /// Local provenance used by snapshots and generated instances.
    source: Arc<ComponentSource>,
    /// Original file hash, unaffected by edits.
    source_hash: [u8; 32],
    /// Original external-interface hash, unaffected by edits.
    source_interface_hash: [u8; 32],
    /// Original derived port requirements, not live editing-state requirements.
    source_required_port_groups: Arc<Vec<Vec<PortKey>>>,
    /// Descriptive metadata.
    metadata: Arc<RwLock<Metadata>>,
    /// Drawing dimensions and unresolved icon.
    gui_metadata: Arc<RwLock<GuiMetadata>>,
    /// Exposed functional ports.
    ports: Arc<RwLock<Vec<Port>>>,
    /// Text and images in front of the component contents.
    foreground_decorations: Arc<RwLock<Vec<ForegroundDecoration>>>,
    /// Shapes behind the component contents.
    background_decorations: Arc<RwLock<Vec<BackgroundDecoration>>>,
    /// Ordered nested component instances.
    components: Arc<RwLock<Vec<ComponentInstance>>>,
    /// Internal connection points for exposed ports.
    interface_components: Arc<RwLock<Vec<InterfaceComponent>>>,
    /// Ordered internal connections.
    connections: Arc<RwLock<Vec<Connection>>>,
    /// Source language and translated text.
    translations: Arc<RwLock<Translations>>,
    /// Parameter definitions, defaults, and descriptions.
    parameter_definition: Arc<RwLock<ParameterObjectDefinition>>,
    /// Variable definitions, defaults, and descriptions.
    variable_definition: Arc<RwLock<VariableObjectDefinition>>,
}

impl ComponentData {
    /// Changes a selected original wire at its expected revision.
    fn edit_selected_connection<R>(
        &self,
        selection: ConnectionSelection,
        update: impl FnOnce(&mut Vec<Connection>, usize) -> Result<R, Message>,
    ) -> Result<R, Message> {
        let mut history = self.history.lock();
        let index =
            selection.resolve(history.status().revision(), self.connections.read().len())?;
        history.try_edit(
            &self.connections,
            |wires| update(wires, index),
            ComponentChange::Connections,
        )
    }

    /// Stages topology commands with stable original-wire selections.
    fn edit_topology(
        &self,
        expected_revision: Option<u64>,
        edit: ComponentEdit,
    ) -> Result<bool, Message> {
        let mut history = self.history.lock();
        let revision = history.status().revision();
        if let Some(expected_revision) = expected_revision.filter(|expected| *expected != revision)
        {
            return Err(Message::error_with_param(
                MessageCategory::Component,
                "component_edit_stale_revision",
                "revision",
                expected_revision.to_string(),
            ));
        }
        if edit.operations.is_empty() {
            return Ok(false);
        }
        let mut ports = self.ports();
        let mut components = self.components();
        let mut interfaces = self.interface_components();
        let mut connections = self.connections();
        let mut slots = ConnectionSlots::new(connections.len());
        for operation in edit.operations {
            match operation {
                ComponentOperation::AddPort(mut port) => {
                    common::ensure_port_id_available(&ports, port.id())?;
                    Self::check_exposed_port(&port)?;
                    port.launder(self.shared_string_store());
                    ports.push(port);
                }
                ComponentOperation::UpdatePort(port) => self.replace_port(&mut ports, port)?,
                ComponentOperation::RenamePort { id, new_id } => {
                    self.rename_exposed_port(
                        &mut ports,
                        &components,
                        &mut interfaces,
                        &mut connections,
                        &id,
                        new_id,
                    )?;
                }
                ComponentOperation::RemovePort(id) => {
                    let index = common::port_index(&ports, &id)?;
                    if let Some(node) = Self::bound_interface(&interfaces, &id)? {
                        let node_index =
                            Self::checked_interface_index(&components, &interfaces, node.id())?;
                        let removed = interfaces.remove(node_index);
                        slots.remove_incident(&mut connections, removed.id());
                    }
                    ports.remove(index);
                }
                ComponentOperation::AddComponent(component) => {
                    self.insert_instance(&mut components, &interfaces, component)?;
                }
                ComponentOperation::UpdateComponent(component) => {
                    let index = self.replace_instance(&mut components, &interfaces, component)?;
                    if let Some(updated) = components.get(index) {
                        slots.remove_dangling(&mut connections, updated);
                    }
                }
                ComponentOperation::RenameComponent { id, mut new_id } => {
                    let index = Self::removable_instance_index(&components, &interfaces, &id)?;
                    if id != new_id {
                        common::ensure_component_id_available(
                            &self.foreground_decorations.read(),
                            &self.background_decorations.read(),
                            &components,
                            &interfaces,
                            &new_id,
                        )?;
                        let instance = components.get_mut(index).ok_or_else(|| {
                            common::component_not_found(&id, "component_instance_not_found")
                        })?;
                        new_id.launder(self.shared_string_store());
                        let mut edited: editable::ComponentInstance = instance.clone().into();
                        edited.set_id(new_id.clone());
                        *instance = edited.into();
                        common::rename_connection_node(&mut connections, &id, &new_id);
                    }
                }
                ComponentOperation::RemoveComponent(id) => {
                    let index = Self::removable_instance_index(&components, &interfaces, &id)?;
                    components.remove(index);
                    slots.remove_incident(&mut connections, &id);
                }
                ComponentOperation::AddInterfaceComponent(mut interface) => {
                    common::ensure_component_id_available(
                        &self.foreground_decorations.read(),
                        &self.background_decorations.read(),
                        &components,
                        &interfaces,
                        interface.id(),
                    )?;
                    common::port_index(&ports, interface.port())?;
                    if Self::bound_interface(&interfaces, interface.port())?.is_some() {
                        return Err(Self::duplicate_port_binding(interface.port()));
                    }
                    interface.launder(self.shared_string_store());
                    interfaces.push(interface);
                }
                ComponentOperation::UpdateInterfaceComponent(interface) => {
                    let index =
                        Self::checked_interface_index(&components, &interfaces, interface.id())?;
                    let old_port = interfaces
                        .get(index)
                        .ok_or_else(|| common::interface_component_not_found(interface.id()))?
                        .port()
                        .clone();
                    if old_port != *interface.port() {
                        common::port_index(&ports, interface.port())?;
                        if Self::bound_interface(&interfaces, interface.port())?.is_some() {
                            return Err(Self::duplicate_port_binding(interface.port()));
                        }
                        Self::rename_connection_port(
                            &mut connections,
                            interface.id(),
                            &old_port,
                            interface.port(),
                        );
                    }
                    let mut interface = interface;
                    interface.launder(self.shared_string_store());
                    let existing = interfaces
                        .get_mut(index)
                        .ok_or_else(|| common::interface_component_not_found(interface.id()))?;
                    *existing = interface;
                }
                ComponentOperation::RenameInterfaceComponent { id, mut new_id } => {
                    let index = Self::checked_interface_index(&components, &interfaces, &id)?;
                    if id != new_id {
                        common::ensure_component_id_available(
                            &self.foreground_decorations.read(),
                            &self.background_decorations.read(),
                            &components,
                            &interfaces,
                            &new_id,
                        )?;
                        let interface = interfaces
                            .get_mut(index)
                            .ok_or_else(|| common::interface_component_not_found(&id))?;
                        new_id.launder(self.shared_string_store());
                        let mut edited: editable::InterfaceComponent = interface.clone().into();
                        edited.set_id(new_id.clone());
                        *interface = edited.into();
                        common::rename_connection_node(&mut connections, &id, &new_id);
                    }
                }
                ComponentOperation::RemoveInterfaceComponent(id) => {
                    let index = Self::checked_interface_index(&components, &interfaces, &id)?;
                    interfaces.remove(index);
                    slots.remove_incident(&mut connections, &id);
                }
                ComponentOperation::AddConnection(connection) => {
                    let (from_type, to_type) =
                        Self::connection_port_types(&components, &interfaces, &ports, &connection)?;
                    common::add_connection(
                        &mut connections,
                        connection,
                        from_type,
                        to_type,
                        self.shared_string_store(),
                    )?;
                }
                ComponentOperation::RemoveConnection { from, to } => {
                    let index = common::first_connection_index(
                        &connections,
                        (&from.0, &from.1),
                        (&to.0, &to.1),
                        "component_connection_not_found",
                    )?;
                    slots.remove(index);
                    connections.remove(index);
                }
                ComponentOperation::RerouteConnection {
                    selection,
                    corner_points,
                } => {
                    let index = slots.resolve(selection, revision)?;
                    connection::reroute(&mut connections, index, corner_points)?;
                }
                ComponentOperation::RemoveSelectedConnection(selection) => {
                    let index = slots.resolve(selection, revision)?;
                    slots.remove(index);
                    connections.remove(index);
                }
            }
        }
        let mut changes = Vec::new();
        if *self.ports.read() != ports {
            changes.push(ComponentChange::Ports(ports));
        }
        if *self.components.read() != components {
            changes.push(ComponentChange::Components(components));
        }
        if *self.interface_components.read() != interfaces {
            changes.push(ComponentChange::Interfaces(interfaces));
        }
        if *self.connections.read() != connections {
            changes.push(ComponentChange::Connections(connections));
        }
        if changes.is_empty() {
            return Ok(false);
        }
        history.record(self.swap_change(ComponentChange::Batch(changes, edit.label_key)));
        Ok(true)
    }

    /// Applies staged operations atomically with one labeled undo entry.
    fn apply_edit(&self, expected_revision: u64, edit: ComponentEdit) -> Result<bool, Message> {
        self.edit_topology(Some(expected_revision), edit)
    }

    /// Samples or navigates retained component history.
    fn history(&self) -> DocumentHistory {
        self.history.lock().snapshot(ComponentChange::label_key)
    }

    /// Samples or navigates retained component history.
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

    /// Loads a local component through the project's file cache.
    ///
    /// # Errors
    ///
    /// Propagates localized filename, I/O, or schema errors from the cache.
    pub(crate) fn open(project_data: ProjectData, file_name: &Utf8Path) -> Result<Self, Message> {
        let cached = project_data.file_cache().read_component_file(
            project_data.working_directory(),
            file_name,
            None,
        )?;
        let file = cached.file();
        Ok(Self {
            history: Arc::new(Mutex::new(History::new())),
            destination: Arc::new(Mutex::new(FileWriteMode::IfUnchanged(cached.version()))),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.components_dir().join(file_name)),
            source: Arc::new(file.source().clone()),
            source_hash: file.file_hash(),
            source_interface_hash: file.interface_hash(),
            source_required_port_groups: Arc::new(file.required_port_groups().to_vec()),
            metadata: Arc::new(RwLock::new(file.metadata().into())),
            gui_metadata: Arc::new(RwLock::new(file.gui_metadata().clone())),
            ports: Arc::new(RwLock::new(file.ports().iter().map(Into::into).collect())),
            foreground_decorations: Arc::new(RwLock::new(file.foreground_decorations().to_vec())),
            background_decorations: Arc::new(RwLock::new(file.background_decorations().to_vec())),
            components: Arc::new(RwLock::new(
                file.components().iter().map(Into::into).collect(),
            )),
            interface_components: Arc::new(RwLock::new(
                file.interface_components().iter().map(Into::into).collect(),
            )),
            connections: Arc::new(RwLock::new(
                file.connections().iter().map(Into::into).collect(),
            )),
            translations: Arc::new(RwLock::new(file.translations().into())),
            parameter_definition: Arc::new(RwLock::new(file.parameter_definition().clone())),
            variable_definition: Arc::new(RwLock::new(file.variable_definition().clone())),
            project_data,
        })
    }

    /// Copies only definition data into the target project, rebinding root provenance.
    ///
    /// # Errors
    ///
    /// Returns the standard localized error for an invalid destination filename.
    pub(crate) fn copy_to_project(
        &self,
        project_data: ProjectData,
        file_name: &Utf8Path,
    ) -> Result<Self, Message> {
        hrafnix_files::formats::component::validate_file_name(file_name)?;
        let store = project_data.shared_string_store();
        let mut snapshot = self.snapshot();
        snapshot.launder(store);
        let mut source_required_port_groups = self.source_required_port_groups();
        for group in &mut source_required_port_groups {
            for key in group {
                key.launder(store);
            }
        }
        Ok(Self {
            history: Arc::new(Mutex::new(History::new_unsaved())),
            file_name: Arc::new(file_name.to_owned()),
            destination: Arc::new(Mutex::new(FileWriteMode::Replace)),
            file_path: Arc::new(project_data.components_dir().join(file_name)),
            source: Arc::new(ComponentSource::File {
                path: file_name.to_owned(),
            }),
            source_hash: self.source_hash,
            source_interface_hash: self.source_interface_hash,
            source_required_port_groups: Arc::new(source_required_port_groups),
            metadata: Arc::new(RwLock::new(snapshot.metadata().clone())),
            gui_metadata: Arc::new(RwLock::new(snapshot.gui_metadata().clone())),
            ports: Arc::new(RwLock::new(snapshot.ports().to_vec())),
            foreground_decorations: Arc::new(RwLock::new(
                snapshot.foreground_decorations().to_vec(),
            )),
            background_decorations: Arc::new(RwLock::new(
                snapshot.background_decorations().to_vec(),
            )),
            components: Arc::new(RwLock::new(snapshot.components().to_vec())),
            interface_components: Arc::new(RwLock::new(snapshot.interface_components().to_vec())),
            connections: Arc::new(RwLock::new(snapshot.connections().to_vec())),
            translations: Arc::new(RwLock::new(snapshot.translations().clone())),
            parameter_definition: Arc::new(RwLock::new(snapshot.parameter_definition().clone())),
            variable_definition: Arc::new(RwLock::new(snapshot.variable_definition().clone())),
            project_data,
        })
    }

    /// Detaches coherent definition state, rebinding only root provenance.
    ///
    /// # Errors
    ///
    /// Rejects invalid filenames and the current destination without accessing disk.
    pub(crate) fn fork(&self, file_name: &Utf8Path) -> Result<Self, Message> {
        hrafnix_files::formats::component::validate_file_name(file_name)?;
        common::ensure_fork_destination(&self.file_name, file_name)?;
        let _history = self.history.lock();
        Ok(Self {
            history: Arc::new(Mutex::new(History::unsaved())),
            destination: Arc::new(Mutex::new(FileWriteMode::Create)),
            file_name: Arc::new(file_name.to_owned()),
            project_data: self.project_data.clone(),
            file_path: Arc::new(self.project_data.components_dir().join(file_name)),
            source: Arc::new(ComponentSource::File {
                path: file_name.to_owned(),
            }),
            source_hash: self.source_hash,
            source_interface_hash: self.source_interface_hash,
            source_required_port_groups: Arc::clone(&self.source_required_port_groups),
            metadata: Arc::new(RwLock::new(self.metadata())),
            gui_metadata: Arc::new(RwLock::new(self.gui_metadata())),
            ports: Arc::new(RwLock::new(self.ports())),
            foreground_decorations: Arc::new(RwLock::new(self.foreground_decorations())),
            background_decorations: Arc::new(RwLock::new(self.background_decorations())),
            components: Arc::new(RwLock::new(self.components())),
            interface_components: Arc::new(RwLock::new(self.interface_components())),
            connections: Arc::new(RwLock::new(self.connections())),
            translations: Arc::new(RwLock::new(self.translations())),
            parameter_definition: Arc::new(RwLock::new(self.parameter_definition())),
            variable_definition: Arc::new(RwLock::new(self.variable_definition())),
        })
    }

    /// Returns the absolute document destination.
    pub(crate) fn file_path(&self) -> &Utf8Path {
        self.file_path.as_path()
    }

    /// Returns the local provenance used for snapshots and instances.
    pub(crate) fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns the loaded file's hash.
    pub(crate) const fn source_hash(&self) -> [u8; 32] {
        self.source_hash
    }

    /// Returns the loaded file's external-interface hash.
    pub(crate) const fn source_interface_hash(&self) -> [u8; 32] {
        self.source_interface_hash
    }

    /// Returns a detached copy of the loaded file's derived requirements.
    pub(crate) fn source_required_port_groups(&self) -> Vec<Vec<PortKey>> {
        self.source_required_port_groups.as_ref().clone()
    }

    /// Returns the containing project's interned-string store.
    pub(crate) const fn shared_string_store(&self) -> &SharedStringStore {
        self.project_data.shared_string_store()
    }

    /// Returns detached descriptive metadata.
    pub(crate) fn metadata(&self) -> Metadata {
        self.metadata.read().clone()
    }

    /// Publishes an interned constant metadata snapshot.
    pub(crate) fn set_metadata(&self, mut metadata: Metadata) {
        metadata.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.metadata,
            |value| *value = metadata,
            ComponentChange::Metadata,
        );
    }

    /// Returns the display name.
    pub(crate) fn name(&self) -> ShareableString {
        self.metadata.read().display_name().clone()
    }

    /// Updates the name without overwriting other metadata fields.
    pub(crate) fn set_name<S: Into<ShareableString>>(&self, name: S) {
        let name = name.into();
        self.history.lock().edit(
            &self.metadata,
            |metadata| {
                common::update_metadata(metadata, self.shared_string_store(), |metadata| {
                    metadata.set_display_name(name);
                });
            },
            ComponentChange::Metadata,
        );
    }

    /// Returns the description.
    pub(crate) fn description(&self) -> ShareableString {
        self.metadata.read().description().clone()
    }

    /// Updates the description without overwriting other metadata fields.
    pub(crate) fn set_description<S: Into<ShareableString>>(&self, description: S) {
        let description = description.into();
        self.history.lock().edit(
            &self.metadata,
            |metadata| {
                common::update_metadata(metadata, self.shared_string_store(), |metadata| {
                    metadata.set_description(description);
                });
            },
            ComponentChange::Metadata,
        );
    }

    /// Returns the author.
    pub(crate) fn author(&self) -> ShareableString {
        self.metadata.read().author().clone()
    }

    /// Updates the author without overwriting other metadata fields.
    pub(crate) fn set_author<S: Into<ShareableString>>(&self, author: S) {
        let author = author.into();
        self.history.lock().edit(
            &self.metadata,
            |metadata| {
                common::update_metadata(metadata, self.shared_string_store(), |metadata| {
                    metadata.set_author(author);
                });
            },
            ComponentChange::Metadata,
        );
    }

    /// Returns the metadata snapshot's minimum version.
    pub(crate) fn minimum_version(&self) -> MinimumVersion {
        self.metadata.read().minimum_version()
    }

    /// Returns detached GUI metadata.
    pub(crate) fn gui_metadata(&self) -> GuiMetadata {
        self.gui_metadata.read().clone()
    }

    /// Publishes constant GUI metadata.
    pub(crate) fn set_gui_metadata(&self, metadata: GuiMetadata) {
        self.history.lock().edit(
            &self.gui_metadata,
            |value| *value = metadata,
            ComponentChange::Gui,
        );
    }

    /// Returns detached exposed ports.
    pub(crate) fn ports(&self) -> Vec<Port> {
        self.ports.read().clone()
    }

    /// Publishes interned constant exposed-port snapshots.
    pub(crate) fn set_ports(&self, mut ports: Vec<Port>) {
        for port in &mut ports {
            port.launder(self.shared_string_store());
        }
        self.history
            .lock()
            .edit(&self.ports, |value| *value = ports, ComponentChange::Ports);
    }

    /// Returns one detached exposed port.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous port identifiers.
    pub(crate) fn port(&self, id: &PortKey) -> Result<Port, Message> {
        let ports = self.ports.read();
        let index = common::port_index(&ports, id)?;
        ports
            .get(index)
            .cloned()
            .ok_or_else(|| common::port_not_found(id))
    }

    /// Updates only the exposed port matching the constant snapshot's identifier.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous identifiers without modifying state.
    pub(crate) fn update_port(&self, port: Port) -> Result<(), Message> {
        self.history.lock().try_edit(
            &self.ports,
            |ports| self.replace_port(ports, port),
            ComponentChange::Ports,
        )
    }

    /// Replaces an exposed port.
    fn replace_port(&self, ports: &mut [Port], mut port: Port) -> Result<(), Message> {
        let index = common::port_index(ports, port.id())?;
        let existing = ports
            .get_mut(index)
            .ok_or_else(|| common::port_not_found(port.id()))?;
        port.launder(self.shared_string_store());
        *existing = port;
        Ok(())
    }

    /// Returns detached foreground decorations.
    pub(crate) fn foreground_decorations(&self) -> Vec<ForegroundDecoration> {
        self.foreground_decorations.read().clone()
    }

    /// Returns one detached foreground decoration by its unique ID.
    pub(crate) fn foreground_decoration(&self, id: &str) -> Result<ForegroundDecoration, Message> {
        let decorations = self.foreground_decorations.read();
        let index = common::decoration_index(
            &decorations,
            id,
            "component_foreground_decoration_not_found",
        )?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "component_foreground_decoration_not_found")
        })
    }

    /// Inserts one foreground decoration without colliding with any document object ID.
    pub(crate) fn add_foreground_decoration(
        &self,
        mut decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.edit(
            || {
                vec![ComponentChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                let mut foreground = self.foreground_decorations.write();
                let background = self.background_decorations.read();
                let components = self.components.read();
                let interfaces = self.interface_components.read();
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &interfaces,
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
            || {
                vec![ComponentChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                common::update_decoration(
                    &mut self.foreground_decorations.write(),
                    decoration,
                    self.shared_string_store(),
                    "component_foreground_decoration_not_found",
                )
            },
        )
    }

    /// Renames a foreground decoration without colliding with any document object ID.
    pub(crate) fn rename_foreground_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        self.edit(
            || {
                vec![ComponentChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                let mut foreground = self.foreground_decorations.write();
                let background = self.background_decorations.read();
                let components = self.components.read();
                let interfaces = self.interface_components.read();
                let index = common::decoration_index(
                    &foreground,
                    id,
                    "component_foreground_decoration_not_found",
                )?;
                if id == new_id.as_str() {
                    return Ok(());
                }
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &interfaces,
                    new_id.as_str(),
                )?;
                let existing = foreground.get_mut(index).ok_or_else(|| {
                    common::decoration_not_found(id, "component_foreground_decoration_not_found")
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
            || {
                vec![ComponentChange::Foreground(
                    self.foreground_decorations.read().clone(),
                )]
            },
            || {
                common::remove_decoration(
                    &mut self.foreground_decorations.write(),
                    id,
                    "component_foreground_decoration_not_found",
                )
            },
        )
    }

    /// Publishes interned constant foreground decorations.
    pub(crate) fn set_foreground_decorations(&self, mut decorations: Vec<ForegroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.foreground_decorations,
            |value| *value = decorations,
            ComponentChange::Foreground,
        );
    }

    /// Returns detached background decorations.
    pub(crate) fn background_decorations(&self) -> Vec<BackgroundDecoration> {
        self.background_decorations.read().clone()
    }

    /// Returns one detached background decoration by its unique ID.
    pub(crate) fn background_decoration(&self, id: &str) -> Result<BackgroundDecoration, Message> {
        let decorations = self.background_decorations.read();
        let index = common::decoration_index(
            &decorations,
            id,
            "component_background_decoration_not_found",
        )?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "component_background_decoration_not_found")
        })
    }

    /// Inserts one background decoration without colliding with any document object ID.
    pub(crate) fn add_background_decoration(
        &self,
        mut decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.edit(
            || {
                vec![ComponentChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                let foreground = self.foreground_decorations.read();
                let mut background = self.background_decorations.write();
                let components = self.components.read();
                let interfaces = self.interface_components.read();
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &interfaces,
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
            || {
                vec![ComponentChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                common::update_decoration(
                    &mut self.background_decorations.write(),
                    decoration,
                    self.shared_string_store(),
                    "component_background_decoration_not_found",
                )
            },
        )
    }

    /// Renames a background decoration without colliding with any document object ID.
    pub(crate) fn rename_background_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        self.edit(
            || {
                vec![ComponentChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                let foreground = self.foreground_decorations.read();
                let mut background = self.background_decorations.write();
                let components = self.components.read();
                let interfaces = self.interface_components.read();
                let index = common::decoration_index(
                    &background,
                    id,
                    "component_background_decoration_not_found",
                )?;
                if id == new_id.as_str() {
                    return Ok(());
                }
                common::ensure_document_id_available(
                    &foreground,
                    &background,
                    &components,
                    &interfaces,
                    new_id.as_str(),
                )?;
                let existing = background.get_mut(index).ok_or_else(|| {
                    common::decoration_not_found(id, "component_background_decoration_not_found")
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
            || {
                vec![ComponentChange::Background(
                    self.background_decorations.read().clone(),
                )]
            },
            || {
                common::remove_decoration(
                    &mut self.background_decorations.write(),
                    id,
                    "component_background_decoration_not_found",
                )
            },
        )
    }

    /// Publishes interned constant background decorations.
    pub(crate) fn set_background_decorations(&self, mut decorations: Vec<BackgroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.background_decorations,
            |value| *value = decorations,
            ComponentChange::Background,
        );
    }

    /// Returns detached nested instances.
    pub(crate) fn components(&self) -> Vec<ComponentInstance> {
        self.components.read().clone()
    }

    /// Publishes interned constant nested instances.
    pub(crate) fn set_components(&self, mut components: Vec<ComponentInstance>) {
        for component in &mut components {
            component.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.components,
            |value| *value = components,
            ComponentChange::Components,
        );
    }

    /// Returns one detached nested instance.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous instance identifiers.
    pub(crate) fn component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        let components = self.components.read();
        let index = common::component_index(&components, id, "component_instance_not_found")?;
        components
            .get(index)
            .cloned()
            .ok_or_else(|| common::component_not_found(id, "component_instance_not_found"))
    }

    /// Updates only the nested instance matching the constant snapshot's identifier.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous identifiers without modifying state.
    pub(crate) fn update_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Components(self.components.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let mut components = self.components.write();
                let interfaces = self.interface_components.read();
                let mut connections = self.connections.write();
                let index = self.replace_instance(&mut components, &interfaces, component)?;
                if let Some(updated) = components.get(index) {
                    common::remove_dangling_connections(&mut connections, updated);
                }
                Ok(())
            },
        )
    }

    /// Replaces a nested instance.
    fn replace_instance(
        &self,
        components: &mut [ComponentInstance],
        interfaces: &[InterfaceComponent],
        mut component: ComponentInstance,
    ) -> Result<usize, Message> {
        let index = Self::removable_instance_index(components, interfaces, component.id())?;
        let existing = components.get_mut(index).ok_or_else(|| {
            common::component_not_found(component.id(), "component_instance_not_found")
        })?;
        component.launder(self.shared_string_store());
        *existing = component;
        Ok(index)
    }

    /// Returns detached exposed-port interface nodes.
    pub(crate) fn interface_components(&self) -> Vec<InterfaceComponent> {
        self.interface_components.read().clone()
    }

    /// Publishes interned constant interface nodes.
    pub(crate) fn set_interface_components(&self, mut interfaces: Vec<InterfaceComponent>) {
        for interface in &mut interfaces {
            interface.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.interface_components,
            |value| *value = interfaces,
            ComponentChange::Interfaces,
        );
    }

    /// Returns one detached interface node.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous interface identifiers.
    pub(crate) fn interface_component(
        &self,
        id: &ComponentKey,
    ) -> Result<InterfaceComponent, Message> {
        let interfaces = self.interface_components.read();
        let index = common::interface_component_index(&interfaces, id)?;
        interfaces
            .get(index)
            .cloned()
            .ok_or_else(|| common::interface_component_not_found(id))
    }

    /// Updates an interface node and rewrites its wires when its port binding changes.
    ///
    /// # Errors
    ///
    /// Rejects ambiguous node IDs and missing, ambiguous, or already bound new ports.
    pub(crate) fn update_interface_component(
        &self,
        mut interface: InterfaceComponent,
    ) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Interfaces(self.interface_components.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let components = self.components.read();
                let mut interfaces = self.interface_components.write();
                let index =
                    Self::checked_interface_index(&components, &interfaces, interface.id())?;
                let existing = interfaces
                    .get(index)
                    .ok_or_else(|| common::interface_component_not_found(interface.id()))?;
                let old_port = existing.port().clone();
                if old_port != *interface.port() {
                    common::port_index(&self.ports.read(), interface.port())?;
                    if Self::bound_interface(&interfaces, interface.port())?.is_some() {
                        return Err(Self::duplicate_port_binding(interface.port()));
                    }
                }
                interface.launder(self.shared_string_store());
                let existing = interfaces
                    .get_mut(index)
                    .ok_or_else(|| common::interface_component_not_found(interface.id()))?;
                let mut connections = self.connections.write();
                if old_port != *interface.port() {
                    Self::rename_connection_port(
                        &mut connections,
                        interface.id(),
                        &old_port,
                        interface.port(),
                    );
                }
                *existing = interface;
                Ok(())
            },
        )
    }

    /// Returns detached internal connections.
    pub(crate) fn connections(&self) -> Vec<Connection> {
        self.connections.read().clone()
    }

    /// Publishes interned constant internal connections.
    pub(crate) fn set_connections(&self, mut connections: Vec<Connection>) {
        for connection in &mut connections {
            connection.launder(self.shared_string_store());
        }
        self.history.lock().edit(
            &self.connections,
            |value| *value = connections,
            ComponentChange::Connections,
        );
    }

    /// Resolves endpoint types and atomically appends a non-duplicate connection.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous endpoints and duplicate pairs, except input multiports.
    pub(crate) fn add_connection(
        &self,
        from_component: ComponentKey,
        from_port: PortKey,
        to_component: ComponentKey,
        to_port: PortKey,
    ) -> Result<usize, Message> {
        self.edit(
            || {
                vec![ComponentChange::Connections(
                    self.connections.read().clone(),
                )]
            },
            || {
                let components = self.components.read();
                let interfaces = self.interface_components.read();
                let ports = self.ports.read();
                let connection = Connection::new(
                    from_component,
                    from_port,
                    to_component,
                    to_port,
                    ConnectionLine::new(Vec::new()),
                );
                let (from_type, to_type) =
                    Self::connection_port_types(&components, &interfaces, &ports, &connection)?;
                common::edit(&self.connections, |connections| {
                    common::add_connection(
                        connections,
                        connection,
                        from_type,
                        to_type,
                        self.shared_string_store(),
                    )
                })
            },
        )
    }

    /// Resolves both endpoints.
    fn connection_port_types(
        components: &[ComponentInstance],
        interfaces: &[InterfaceComponent],
        ports: &[Port],
        connection: &Connection,
    ) -> Result<(PortType, PortType), Message> {
        let resolve = |id, port| {
            common::connection_port_type(
                components,
                interfaces,
                ports,
                id,
                port,
                "component_instance_not_found",
            )
        };
        Ok((
            resolve(connection.from_component(), connection.from_port())?,
            resolve(connection.to_component(), connection.to_port())?,
        ))
    }

    /// Removes and returns only the first directed endpoint match.
    ///
    /// # Errors
    ///
    /// Rejects missing connections without modifying state.
    pub(crate) fn remove_connection(
        &self,
        from_component: &ComponentKey,
        from_port: &PortKey,
        to_component: &ComponentKey,
        to_port: &PortKey,
    ) -> Result<Connection, Message> {
        self.history.lock().edit(
            &self.connections,
            |connections| {
                common::remove_connection(
                    connections,
                    from_component,
                    from_port,
                    to_component,
                    to_port,
                    "component_connection_not_found",
                )
            },
            ComponentChange::Connections,
        )
    }

    /// Returns one detached internal connection by its current list index.
    ///
    /// # Errors
    ///
    /// Rejects out-of-bounds indices.
    pub(crate) fn connection(&self, index: usize) -> Result<Connection, Message> {
        self.connections.read().get(index).cloned().ok_or_else(|| {
            common::connection_index_out_of_bounds(
                index,
                "component_connection_index_out_of_bounds",
            )
        })
    }

    /// Returns detached source-language and translation data.
    pub(crate) fn translations(&self) -> Translations {
        self.translations.read().clone()
    }

    /// Publishes interned constant translations.
    pub(crate) fn set_translations(&self, mut translations: Translations) {
        translations.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.translations,
            |value| *value = translations,
            ComponentChange::Translations,
        );
    }

    /// Returns a detached parameter-definition snapshot.
    pub(crate) fn parameter_definition(&self) -> ParameterObjectDefinition {
        self.parameter_definition.read().clone()
    }

    /// Publishes an interned parameter-definition snapshot.
    pub(crate) fn set_parameter_definition(&self, mut definition: ParameterObjectDefinition) {
        definition.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.parameter_definition,
            |value| *value = definition,
            ComponentChange::Parameters,
        );
    }

    /// Returns a detached variable-definition snapshot.
    pub(crate) fn variable_definition(&self) -> VariableObjectDefinition {
        self.variable_definition.read().clone()
    }

    /// Publishes an interned variable-definition snapshot.
    pub(crate) fn set_variable_definition(&self, mut definition: VariableObjectDefinition) {
        definition.launder(self.shared_string_store());
        self.history.lock().edit(
            &self.variable_definition,
            |value| *value = definition,
            ComponentChange::Variables,
        );
    }

    /// Returns a coherent snapshot of the current editing state.
    pub(crate) fn snapshot(&self) -> constant::Component {
        let _history = self.history.lock();
        self.snapshot_locked()
    }

    /// Captures all fields; callers hold the edit lock.
    fn snapshot_locked(&self) -> constant::Component {
        constant::Component::new(
            self.metadata(),
            self.source().clone(),
            self.gui_metadata(),
            self.ports(),
            self.foreground_decorations(),
            self.background_decorations(),
            self.components(),
            self.interface_components(),
            self.connections(),
            self.translations(),
            self.parameter_definition(),
            self.variable_definition(),
        )
    }

    /// Saves a coherent current snapshot, deriving current required flags/groups.
    pub(crate) fn save(&self, overwrite: bool) -> Result<(), MessageCollector> {
        let mut history = self.history.lock();
        let mut destination = self.destination.lock();
        let file = ComponentFile::try_from(&self.snapshot_locked())?;
        file.validate_for_write()?;
        let mode = if overwrite && *destination != FileWriteMode::Create {
            FileWriteMode::Replace
        } else {
            *destination
        };
        if !matches!(mode, FileWriteMode::IfUnchanged(_))
            && (overwrite || !history.has_saved_state())
        {
            common::create_document_directory(&self.project_data.components_dir())?;
        }
        let version = match self.project_data.file_cache().write_component_file_mode(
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

    /// Adds a single exposed port.
    fn add_port(&self, mut port: Port) -> Result<(), Message> {
        self.edit(
            || vec![ComponentChange::Ports(self.ports.read().clone())],
            || {
                let mut ports = self.ports.write();
                common::ensure_port_id_available(&ports, port.id())?;
                Self::check_exposed_port(&port)?;
                port.launder(self.shared_string_store());
                ports.push(port);
                Ok(())
            },
        )
    }

    /// Renames an exposed port and updates its interface binding and wires.
    fn rename_port(&self, id: &PortKey, new_id: PortKey) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Interfaces(self.interface_components.read().clone()),
                    ComponentChange::Ports(self.ports.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let components = self.components.read();
                let mut interfaces = self.interface_components.write();
                let mut ports = self.ports.write();
                let mut connections = self.connections.write();
                self.rename_exposed_port(
                    &mut ports,
                    &components,
                    &mut interfaces,
                    &mut connections,
                    id,
                    new_id,
                )
            },
        )
    }

    /// Removes an exposed port and any bound node and wires.
    fn remove_port(&self, id: &PortKey) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Interfaces(self.interface_components.read().clone()),
                    ComponentChange::Ports(self.ports.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let components = self.components.read();
                let mut interfaces = self.interface_components.write();
                let mut ports = self.ports.write();
                let index = common::port_index(&ports, id)?;
                if let Some(node) = Self::bound_interface(&interfaces, id)? {
                    let node_index =
                        Self::checked_interface_index(&components, &interfaces, node.id())?;
                    let mut connections = self.connections.write();
                    let removed = interfaces.remove(node_index);
                    Self::remove_incident_connections(&mut connections, removed.id());
                    ports.remove(index);
                } else {
                    ports.remove(index);
                }
                Ok(())
            },
        )
    }

    /// Renames a nested instance and updates its wires.
    fn rename_component(&self, id: &ComponentKey, mut new_id: ComponentKey) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Components(self.components.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let mut components = self.components.write();
                let interfaces = self.interface_components.read();
                let index = Self::removable_instance_index(&components, &interfaces, id)?;
                if id == &new_id {
                    return Ok(());
                }
                common::ensure_component_id_available(
                    &self.foreground_decorations.read(),
                    &self.background_decorations.read(),
                    &components,
                    &interfaces,
                    &new_id,
                )?;
                let instance = components.get_mut(index).ok_or_else(|| {
                    common::component_not_found(id, "component_instance_not_found")
                })?;
                let mut connections = self.connections.write();
                new_id.launder(self.shared_string_store());
                let mut edited: editable::ComponentInstance = instance.clone().into();
                edited.set_id(new_id.clone());
                *instance = edited.into();
                common::rename_connection_node(&mut connections, id, &new_id);
                Ok(())
            },
        )
    }

    /// Adds an interface node bound to an existing port.
    fn add_interface_component(&self, mut interface: InterfaceComponent) -> Result<(), Message> {
        self.edit(
            || {
                vec![ComponentChange::Interfaces(
                    self.interface_components.read().clone(),
                )]
            },
            || {
                let components = self.components.read();
                let mut interfaces = self.interface_components.write();
                let ports = self.ports.read();
                common::ensure_component_id_available(
                    &self.foreground_decorations.read(),
                    &self.background_decorations.read(),
                    &components,
                    &interfaces,
                    interface.id(),
                )?;
                common::port_index(&ports, interface.port())?;
                if Self::bound_interface(&interfaces, interface.port())?.is_some() {
                    return Err(Self::duplicate_port_binding(interface.port()));
                }
                interface.launder(self.shared_string_store());
                interfaces.push(interface);
                Ok(())
            },
        )
    }

    /// Renames an interface node and updates its wires.
    fn rename_interface_component(
        &self,
        id: &ComponentKey,
        mut new_id: ComponentKey,
    ) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Interfaces(self.interface_components.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let components = self.components.read();
                let mut interfaces = self.interface_components.write();
                let index = Self::checked_interface_index(&components, &interfaces, id)?;
                if id == &new_id {
                    return Ok(());
                }
                common::ensure_component_id_available(
                    &self.foreground_decorations.read(),
                    &self.background_decorations.read(),
                    &components,
                    &interfaces,
                    &new_id,
                )?;
                let interface = interfaces
                    .get_mut(index)
                    .ok_or_else(|| common::interface_component_not_found(id))?;
                let mut connections = self.connections.write();
                new_id.launder(self.shared_string_store());
                let mut edited: editable::InterfaceComponent = interface.clone().into();
                edited.set_id(new_id.clone());
                *interface = edited.into();
                common::rename_connection_node(&mut connections, id, &new_id);
                Ok(())
            },
        )
    }

    /// Removes an interface node and its wires.
    fn remove_interface_component(&self, id: &ComponentKey) -> Result<(), Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Interfaces(self.interface_components.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let components = self.components.read();
                let mut interfaces = self.interface_components.write();
                let index = Self::checked_interface_index(&components, &interfaces, id)?;
                let mut connections = self.connections.write();
                interfaces.remove(index);
                Self::remove_incident_connections(&mut connections, id);
                Ok(())
            },
        )
    }

    /// Inserts one nested instance, respecting the shared instance/interface namespace.
    pub(crate) fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.edit(
            || vec![ComponentChange::Components(self.components.read().clone())],
            || {
                let interfaces = self.interface_components.read();
                common::edit(&self.components, |components| {
                    self.insert_instance(components, &interfaces, component)
                })
            },
        )
    }

    /// Inserts an instance.
    fn insert_instance(
        &self,
        components: &mut Vec<ComponentInstance>,
        interfaces: &[InterfaceComponent],
        mut component: ComponentInstance,
    ) -> Result<(), Message> {
        common::ensure_component_id_available(
            &self.foreground_decorations.read(),
            &self.background_decorations.read(),
            components,
            interfaces,
            component.id(),
        )?;
        component.launder(self.shared_string_store());
        components.push(component);
        Ok(())
    }

    /// Removes one nested instance and its incident connections atomically.
    pub(crate) fn remove_component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        self.edit(
            || {
                vec![
                    ComponentChange::Components(self.components.read().clone()),
                    ComponentChange::Connections(self.connections.read().clone()),
                ]
            },
            || {
                let interfaces = self.interface_components.read();
                let mut components = self.components.write();
                let index = Self::removable_instance_index(&components, &interfaces, id)?;
                let mut connections = self.connections.write();
                let removed = components.remove(index);
                Self::remove_incident_connections(&mut connections, id);
                Ok(removed)
            },
        )
    }

    /// Resolves an instance without accepting a collision with an interface node.
    fn removable_instance_index(
        components: &[ComponentInstance],
        interfaces: &[InterfaceComponent],
        id: &ComponentKey,
    ) -> Result<usize, Message> {
        let index = common::component_index(components, id, "component_instance_not_found")?;
        common::ensure_component_id_available(&[], &[], &[], interfaces, id)?;
        Ok(index)
    }

    /// Resolves an interface node without accepting a collision with an instance.
    fn checked_interface_index(
        components: &[ComponentInstance],
        interfaces: &[InterfaceComponent],
        id: &ComponentKey,
    ) -> Result<usize, Message> {
        let index = common::interface_component_index(interfaces, id)?;
        common::ensure_component_id_available(&[], &[], components, &[], id)?;
        Ok(index)
    }

    /// Builds a localized duplicate-interface diagnostic.
    fn duplicate_port_binding(port: &PortKey) -> Message {
        Message::error_with_param(
            MessageCategory::Component,
            "files_duplicate_interface_component_port",
            "key",
            port.as_str(),
        )
    }

    /// Resolves a port's optional interface node without accepting duplicate bindings.
    fn bound_interface<'a>(
        interfaces: &'a [InterfaceComponent],
        port: &PortKey,
    ) -> Result<Option<&'a InterfaceComponent>, Message> {
        let mut nodes = interfaces.iter().filter(|node| node.port() == port);
        let node = nodes.next();
        if nodes.next().is_some() {
            return Err(Self::duplicate_port_binding(port));
        }
        Ok(node)
    }

    /// Rejects multiports, which can only belong to nested instances.
    fn check_exposed_port(port: &Port) -> Result<(), Message> {
        if matches!(
            port.port_type(),
            PortType::PowerMulti(_) | PortType::InputMulti(_) | PortType::PetriNetMulti
        ) {
            return Err(Message::new_with_params(
                MessageLevel::Error,
                MessageCategory::Component,
                "files_component_multi_port".into(),
                [
                    ("port".into(), port.id().as_str().into()),
                    ("type".into(), port.port_type().as_str().into()),
                ]
                .into(),
                None,
            ));
        }
        Ok(())
    }

    /// Renames a port and rewrites only endpoints bound to that exposed port.
    fn rename_exposed_port(
        &self,
        ports: &mut [Port],
        components: &[ComponentInstance],
        interfaces: &mut [InterfaceComponent],
        connections: &mut [Connection],
        id: &PortKey,
        mut new_id: PortKey,
    ) -> Result<(), Message> {
        let index = common::port_index(ports, id)?;
        if id == &new_id {
            return Ok(());
        }
        common::ensure_port_id_available(ports, &new_id)?;
        // A raw draft may contain an orphan node. Do not bind it by surprise.
        if Self::bound_interface(interfaces, &new_id)?.is_some() {
            return Err(Self::duplicate_port_binding(&new_id));
        }
        let node = Self::bound_interface(interfaces, id)?
            .map(|node| Self::checked_interface_index(components, interfaces, node.id()))
            .transpose()?;
        new_id.launder(self.shared_string_store());
        let port = ports
            .get_mut(index)
            .ok_or_else(|| common::port_not_found(id))?;
        let mut edited: editable::Port = port.clone().into();
        edited.set_id(new_id.clone());
        *port = edited.into();
        if let Some(interface) = node.and_then(|index| interfaces.get_mut(index)) {
            let mut edited: editable::InterfaceComponent = interface.clone().into();
            edited.set_port(new_id.clone());
            *interface = edited.into();
            Self::rename_connection_port(connections, interface.id(), id, &new_id);
        }
        Ok(())
    }

    /// Rewrites only endpoints referencing the specified node and port.
    fn rename_connection_port(
        connections: &mut [Connection],
        node: &ComponentKey,
        id: &PortKey,
        new_id: &PortKey,
    ) {
        for wire in connections {
            let from = wire.from_component() == node && wire.from_port() == id;
            let to = wire.to_component() == node && wire.to_port() == id;
            if from || to {
                let mut edited: editable::Connection = wire.clone().into();
                if from {
                    edited.set_from_port(new_id.clone());
                }
                if to {
                    edited.set_to_port(new_id.clone());
                }
                *wire = edited.into();
            }
        }
    }

    /// Removes incoming and outgoing connections of an instance.
    fn remove_incident_connections(connections: &mut Vec<Connection>, id: &ComponentKey) {
        connections.retain(|wire| wire.from_component() != id && wire.to_component() != id);
    }
    /// Returns a coherent snapshot paired with its history status.
    pub(crate) fn snapshot_with_status(&self) -> (DocumentStatus, constant::Component) {
        let history = self.history.lock();
        (history.status(), self.snapshot_locked())
    }

    /// Swaps a retained command without recording another edit.
    fn swap_change(&self, change: ComponentChange) -> ComponentChange {
        match change {
            ComponentChange::Batch(changes, key) => ComponentChange::Batch(
                changes
                    .into_iter()
                    .map(|change| self.swap_change(change))
                    .collect(),
                key,
            ),
            ComponentChange::Metadata(value) => {
                ComponentChange::Metadata(history::swap(&self.metadata, value))
            }
            ComponentChange::Gui(value) => {
                ComponentChange::Gui(history::swap(&self.gui_metadata, value))
            }
            ComponentChange::Ports(value) => {
                ComponentChange::Ports(history::swap(&self.ports, value))
            }
            ComponentChange::Foreground(value) => {
                ComponentChange::Foreground(history::swap(&self.foreground_decorations, value))
            }
            ComponentChange::Background(value) => {
                ComponentChange::Background(history::swap(&self.background_decorations, value))
            }
            ComponentChange::Components(value) => {
                ComponentChange::Components(history::swap(&self.components, value))
            }
            ComponentChange::Interfaces(value) => {
                ComponentChange::Interfaces(history::swap(&self.interface_components, value))
            }
            ComponentChange::Connections(value) => {
                ComponentChange::Connections(history::swap(&self.connections, value))
            }
            ComponentChange::Translations(value) => {
                ComponentChange::Translations(history::swap(&self.translations, value))
            }
            ComponentChange::Parameters(value) => {
                ComponentChange::Parameters(history::swap(&self.parameter_definition, value))
            }
            ComponentChange::Variables(value) => {
                ComponentChange::Variables(history::swap(&self.variable_definition, value))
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
    fn edit<R>(&self, capture: impl Fn() -> Vec<ComponentChange>, update: impl FnOnce() -> R) -> R {
        let mut history = self.history.lock();
        let before = capture();
        let result = update();
        let changes: Vec<_> = before
            .into_iter()
            .zip(capture())
            .filter_map(|(before, after)| (before != after).then_some(before))
            .collect();
        if !changes.is_empty() {
            let key = changes.first().map_or(
                "component_history_edit_instances",
                ComponentChange::label_key,
            );
            history.record(ComponentChange::Batch(changes, key));
        }
        result
    }
}

/// Authoring interface to a local `.hxc` component definition.
///
/// Clones share edits; each editable field has its own lock. Reads return detached
/// constant snapshots, never lock guards. Commands and coherent snapshots are serialized;
/// separate getter calls are not a transaction.
/// Clones also share revisions and up to 100 undoable commands.
/// Use [`Self::copy_to_project`] for an independent editing handle.
///
/// Loading checks filenames and schema but does not run full semantic or canvas
/// validation, so invalid documents can be opened and repaired. Bulk `set_*` methods
/// publish snapshots without validating the document or repairing related fields.
/// Single-item commands check their documented preconditions, not the entire document.
/// Use [`Self::validate`] for full validation. [`Self::save`] rejects write-scope
/// semantic and canvas errors, but allows unsatisfied required connections.
///
/// Edit a detached value and convert it
/// back to constant before applying it:
///
/// ```
/// use hrafnix_design::component::Component;
/// use hrafnix_domain::editable;
/// use hrafnix_keys::ComponentKey;
/// use hrafnix_message::message::Message;
///
/// fn move_interface(component: &Component, id: &ComponentKey) -> Result<(), Message> {
///     let mut interface: editable::InterfaceComponent =
///         component.interface_component(id)?.into();
///     interface.set_position(editable::Position::new(20, 40));
///     component.update_interface_component(interface.into())
/// }
/// ```
///
/// Source hashes and derived requirements describe the original loaded file.
/// File conversion, validation, and saving derive current required-port flags/groups.
/// Editing alone does not recalculate the raw stored flags or resolve nested sources.
///
/// Editable values cannot be applied directly:
///
/// ```compile_fail
/// use hrafnix_design::component::Component;
/// use hrafnix_domain::editable;
///
/// fn apply(component: &Component, interface: editable::InterfaceComponent) {
///     component.update_interface_component(interface);
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Component {
    /// Shared, independently lockable component data.
    data: ComponentData,
}

impl Component {
    /// Saves with explicit replacement, while forks still exclusively create their first file.
    ///
    /// # Errors
    ///
    /// Returns validation or I/O diagnostics.
    pub fn save_overwriting(&self) -> Result<(), MessageCollector> {
        self.data.save(true)
    }

    /// Lists reachable history states and their action labels.
    #[must_use]
    pub fn history(&self) -> DocumentHistory {
        self.data.history()
    }

    /// Applies an edit or navigates history atomically.
    ///
    /// # Errors
    ///
    /// Rejects stale revisions, invalid edits, or unavailable destinations without changes.
    pub fn apply_edit(&self, expected_revision: u64, edit: ComponentEdit) -> Result<bool, Message> {
        self.data.apply_edit(expected_revision, edit)
    }

    /// Applies an edit or navigates history atomically.
    ///
    /// # Errors
    ///
    /// Rejects stale revisions, invalid edits, or unavailable destinations without changes.
    pub fn undo_to(&self, target: HistoryStateId) -> Result<bool, Message> {
        self.data.navigate_history(target, true)
    }

    /// Applies an edit or navigates history atomically.
    ///
    /// # Errors
    ///
    /// Rejects stale revisions, invalid edits, or unavailable destinations without changes.
    pub fn redo_to(&self, target: HistoryStateId) -> Result<bool, Message> {
        self.data.navigate_history(target, false)
    }

    /// Copies coherent state into an independently editable, unsaved definition.
    ///
    /// Requires a different single `.hxc` filename in the same project. No disk
    /// or cache access occurs. The fork is dirty at revision zero with empty history.
    /// Its first save exclusively creates the destination; later saves update it.
    /// Root provenance changes, but nested sources and original hashes remain unchanged.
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
        gui_metadata: GuiMetadata,
    ) -> Result<Self, MessageCollector> {
        hrafnix_files::formats::component::validate_file_name(file_name)?;
        let snapshot = constant::Component::empty(
            metadata,
            ComponentSource::File {
                path: file_name.to_owned(),
            },
            gui_metadata,
        );
        let file = ComponentFile::try_from(&snapshot)?;
        common::create_document_directory(&project.components_dir())?;
        project.data().file_cache().create_component_file(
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
    pub fn snapshot_with_status(&self) -> (DocumentStatus, constant::Component) {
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

    /// Copies current definition data into an independent handle owned by `project`.
    ///
    /// Does no file/cache I/O and does not inspect or merge an existing destination.
    /// Strings use the target project's store. The copy starts unsaved.
    /// Root provenance changes to the destination filename, so
    /// generated instances reference the copied definition.
    ///
    /// [`Self::save`] creates or replaces that file outright. Nested references and
    /// expressions stay unchanged; dependencies, assets, project metadata, and other
    /// files are not copied. Source hashes/groups still describe the original loaded file.
    ///
    /// # Errors
    ///
    /// Returns a localized error for an invalid single `.hxc` destination filename.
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

    /// Returns a coherent immutable snapshot of the current editing state.
    #[must_use]
    pub fn snapshot(&self) -> constant::Component {
        self.data.snapshot()
    }

    /// Derives current required-port groups from the current editing state.
    ///
    /// # Errors
    ///
    /// Returns a localized error if required-group derivation exceeds its expansion limit.
    pub fn required_port_groups(&self) -> Result<Vec<Vec<PortKey>>, Message> {
        Ok(ComponentFile::try_from(&self.snapshot())?
            .required_port_groups()
            .to_vec())
    }

    /// Validates current state, including required connections, without touching disk.
    ///
    /// # Errors
    ///
    /// Returns derivation, semantic, and canvas errors from the file layer.
    pub fn validate(&self) -> Result<(), MessageCollector> {
        ComponentFile::try_from(&self.snapshot())?.validate()
    }

    /// Verifies the current snapshot without touching disk.
    ///
    /// Evaluates parameter and variable defaults, then the parameter expressions of immediate
    /// instances. Does not load referenced component sources. If an expression stage fails,
    /// dependent stages are skipped.
    ///
    /// # Errors
    ///
    /// Returns the collected file and expression diagnostics if verification fails.
    pub fn verify(&self) -> Result<(), MessageCollector> {
        let snapshot = self.snapshot();
        let mut diagnostics = ComponentFile::try_from(&snapshot)
            .map_err(MessageCollector::from)
            .and_then(|file| file.validate())
            .err()
            .unwrap_or_default();
        crate::verification::verify_expressions(
            snapshot.parameter_definition(),
            snapshot.variable_definition(),
            None,
            snapshot.components(),
            &mut diagnostics,
        );
        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }

    /// Atomically writes current state and refreshes the project's cache.
    ///
    /// Loaded documents reject external changes since opening or the last save.
    /// Forks exclusively create their first file; project copies initially replace
    /// their destination. Creates `components/` when needed for an initial save.
    /// Use [`Self::save_overwriting`] to explicitly replace an externally changed file.
    /// Rejects write-scope semantic and canvas
    /// errors. Unlike full validation, saving allows unsatisfied required connections.
    ///
    /// # Errors
    ///
    /// Returns external-change conflicts, derivation, write-scope validation, or I/O errors.
    pub fn save(&self) -> Result<(), MessageCollector> {
        self.data.save(false)
    }

    /// Creates a detached instance of the current external interface with default parameters.
    ///
    /// # Errors
    ///
    /// Returns a localized error if deriving required groups exceeds its expansion limit.
    pub fn instantiate(
        &self,
        id: ComponentKey,
        position: constant::Position,
        rotation: constant::Rotation,
    ) -> Result<ComponentInstance, Message> {
        let file = ComponentFile::try_from(&self.snapshot())?;
        let mut instance: ComponentInstance =
            (&hrafnix_files::data::component_instance::ComponentInstance::from_component_file(
                id, position, rotation, &file,
            ))
                .into();
        instance.launder(self.shared_string_store());
        Ok(instance)
    }

    /// Inserts a constant nested instance atomically.
    ///
    /// # Errors
    ///
    /// Rejects IDs already used by a decoration, nested instance, or interface node
    /// without modifying state.
    pub fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.data.add_component(component)
    }

    /// Removes a nested instance and its incident connections atomically.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous instance identifiers without modifying state.
    pub fn remove_component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        self.data.remove_component(id)
    }

    /// Renames a nested instance and rewrites both directions of its internal wiring
    /// atomically. Keeps connection order, ports, and bend points.
    /// Does not rewrite expressions or change the component definition.
    ///
    /// Renaming a uniquely identified instance to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous source or an occupied destination ID
    /// without modifying state.
    pub fn rename_component(&self, id: &ComponentKey, new_id: ComponentKey) -> Result<(), Message> {
        self.data.rename_component(id, new_id)
    }

    /// Opens a local component through the project's shared file cache.
    ///
    /// `file_name` must be a single `snake_case` `.hxc` filename under `components/`.
    /// Like file reads, this does not perform full semantic or canvas validation.
    /// Also available through [`Project::open_component`].
    ///
    /// # Errors
    ///
    /// Returns localized filename, I/O, or schema errors from the file cache.
    pub fn open(project: &Project, file_name: &Utf8Path) -> Result<Self, Message> {
        Ok(Self {
            data: ComponentData::open(project.data().clone(), file_name)?,
        })
    }

    /// Returns the absolute destination, which may not exist yet for an unsaved copy.
    #[must_use]
    pub fn file_path(&self) -> &Utf8Path {
        self.data.file_path()
    }

    /// Returns the local provenance used for snapshots and generated instances.
    #[must_use]
    pub fn source(&self) -> &ComponentSource {
        self.data.source()
    }

    /// Returns the original file hash, unaffected by edits.
    #[must_use]
    pub const fn source_hash(&self) -> [u8; 32] {
        self.data.source_hash()
    }

    /// Returns the original external-interface hash, unaffected by edits.
    #[must_use]
    pub const fn source_interface_hash(&self) -> [u8; 32] {
        self.data.source_interface_hash()
    }

    /// Returns original derived requirements, not requirements recalculated from edits.
    #[must_use]
    pub fn source_required_port_groups(&self) -> Vec<Vec<PortKey>> {
        self.data.source_required_port_groups()
    }

    /// Returns the owning project's shared string store.
    #[must_use]
    pub const fn shared_string_store(&self) -> &SharedStringStore {
        self.data.shared_string_store()
    }

    /// Returns detached descriptive metadata.
    #[must_use]
    pub fn metadata(&self) -> Metadata {
        self.data.metadata()
    }

    /// Replaces descriptive metadata with an interned constant snapshot.
    pub fn set_metadata(&self, metadata: Metadata) {
        self.data.set_metadata(metadata);
    }

    /// Returns the display name.
    #[must_use]
    pub fn name(&self) -> ShareableString {
        self.data.name()
    }

    /// Updates the display name without renaming the source file.
    pub fn set_name<S: Into<ShareableString>>(&self, name: S) {
        self.data.set_name(name);
    }

    /// Returns the description.
    #[must_use]
    pub fn description(&self) -> ShareableString {
        self.data.description()
    }

    /// Updates only the description.
    pub fn set_description<S: Into<ShareableString>>(&self, description: S) {
        self.data.set_description(description);
    }

    /// Returns the author.
    #[must_use]
    pub fn author(&self) -> ShareableString {
        self.data.author()
    }

    /// Updates only the author.
    pub fn set_author<S: Into<ShareableString>>(&self, author: S) {
        self.data.set_author(author);
    }

    /// Returns the metadata snapshot's minimum version.
    ///
    /// Reflects the currently stored metadata value; the file-level requirement is
    /// recomputed from child component requirements during file conversion and saving.
    #[must_use]
    pub fn minimum_version(&self) -> MinimumVersion {
        self.data.minimum_version()
    }

    /// Returns detached drawing dimensions and icon data.
    #[must_use]
    pub fn gui_metadata(&self) -> GuiMetadata {
        self.data.gui_metadata()
    }

    /// Replaces GUI metadata with a constant snapshot.
    pub fn set_gui_metadata(&self, metadata: GuiMetadata) {
        self.data.set_gui_metadata(metadata);
    }

    /// Returns detached exposed-port snapshots.
    #[must_use]
    pub fn ports(&self) -> Vec<Port> {
        self.data.ports()
    }

    /// Replaces exposed ports with interned constant snapshots.
    ///
    /// Not checked and leaves interface bindings and connections untouched, so invalid
    /// drafts can be repaired in place. [`Self::validate`] reports problems and
    /// [`Self::save`] rejects write-scope errors.
    pub fn set_ports(&self, ports: Vec<Port>) {
        self.data.set_ports(ports);
    }

    /// Adds one exposed port without creating an interface node.
    ///
    /// # Errors
    ///
    /// Rejects duplicate IDs and multiports.
    pub fn add_port(&self, port: Port) -> Result<(), Message> {
        self.data.add_port(port)
    }

    /// Renames an exposed port and updates its interface node and internal wiring.
    ///
    /// This does not change instances of this definition in other documents.
    /// Keeps connection order and bend points and does not rewrite expressions.
    /// Renaming a uniquely identified port to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous port, an ambiguous binding, or an occupied destination.
    pub fn rename_port(&self, id: &PortKey, new_id: PortKey) -> Result<(), Message> {
        self.data.rename_port(id, new_id)
    }

    /// Removes an exposed port, its interface node, and that node's incident wires.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous port or an ambiguous interface binding.
    pub fn remove_port(&self, id: &PortKey) -> Result<(), Message> {
        self.data.remove_port(id)
    }

    /// Returns one detached exposed port.
    ///
    /// # Errors
    ///
    /// Returns a localized error if its identifier is missing or ambiguous.
    pub fn port(&self, id: &PortKey) -> Result<Port, Message> {
        self.data.port(id)
    }

    /// Updates only the exposed port matching the constant snapshot's identifier.
    ///
    /// Does not insert a port or rename an existing identifier.
    ///
    /// # Errors
    ///
    /// Returns a localized error for missing or ambiguous identifiers, without modifying state.
    pub fn update_port(&self, port: Port) -> Result<(), Message> {
        self.data.update_port(port)
    }

    /// Returns detached foreground decorations.
    #[must_use]
    pub fn foreground_decorations(&self) -> Vec<ForegroundDecoration> {
        self.data.foreground_decorations()
    }

    /// Returns one detached foreground decoration by its unique ID.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs.
    pub fn foreground_decoration(&self, id: &str) -> Result<ForegroundDecoration, Message> {
        self.data.foreground_decoration(id)
    }

    /// Inserts one foreground decoration without colliding with any document object ID.
    ///
    /// # Errors
    ///
    /// Rejects IDs used by decorations, nested instances, or interface nodes.
    pub fn add_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.data.add_foreground_decoration(decoration)
    }

    /// Replaces only the foreground decoration matching the constant snapshot's ID.
    ///
    /// Does not insert a decoration or rename its ID; use
    /// [`Self::rename_foreground_decoration`] to rename. Other decorations are unchanged.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs without modifying state.
    pub fn update_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        self.data.update_foreground_decoration(decoration)
    }

    /// Renames a foreground decoration without colliding with any document object ID.
    ///
    /// Renaming a uniquely identified decoration to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs and occupied new IDs without modifying state.
    pub fn rename_foreground_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        self.data.rename_foreground_decoration(id, new_id)
    }

    /// Removes and returns one foreground decoration by its unique ID.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs without modifying state.
    pub fn remove_foreground_decoration(&self, id: &str) -> Result<ForegroundDecoration, Message> {
        self.data.remove_foreground_decoration(id)
    }

    /// Replaces foreground decorations with interned constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_foreground_decorations(&self, decorations: Vec<ForegroundDecoration>) {
        self.data.set_foreground_decorations(decorations);
    }

    /// Returns detached background decorations.
    #[must_use]
    pub fn background_decorations(&self) -> Vec<BackgroundDecoration> {
        self.data.background_decorations()
    }

    /// Returns one detached background decoration by its unique ID.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs.
    pub fn background_decoration(&self, id: &str) -> Result<BackgroundDecoration, Message> {
        self.data.background_decoration(id)
    }

    /// Inserts one background decoration without colliding with any document object ID.
    ///
    /// # Errors
    ///
    /// Rejects IDs used by decorations, nested instances, or interface nodes.
    pub fn add_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.data.add_background_decoration(decoration)
    }

    /// Replaces only the background decoration matching the constant snapshot's ID.
    ///
    /// Does not insert a decoration or rename its ID; use
    /// [`Self::rename_background_decoration`] to rename. Other decorations are unchanged.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs without modifying state.
    pub fn update_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        self.data.update_background_decoration(decoration)
    }

    /// Renames a background decoration without colliding with any document object ID.
    ///
    /// Renaming a uniquely identified decoration to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs and occupied new IDs without modifying state.
    pub fn rename_background_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        self.data.rename_background_decoration(id, new_id)
    }

    /// Removes and returns one background decoration by its unique ID.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous IDs without modifying state.
    pub fn remove_background_decoration(&self, id: &str) -> Result<BackgroundDecoration, Message> {
        self.data.remove_background_decoration(id)
    }

    /// Replaces background decorations with interned constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_background_decorations(&self, decorations: Vec<BackgroundDecoration>) {
        self.data.set_background_decorations(decorations);
    }

    /// Returns detached nested-instance snapshots.
    #[must_use]
    pub fn components(&self) -> Vec<ComponentInstance> {
        self.data.components()
    }

    /// Replaces nested instances with interned constant snapshots.
    ///
    /// Not checked and leaves connections untouched, so invalid drafts can be repaired
    /// in place. [`Self::validate`] reports problems and [`Self::save`] rejects
    /// write-scope errors.
    pub fn set_components(&self, components: Vec<ComponentInstance>) {
        self.data.set_components(components);
    }

    /// Returns one detached nested instance.
    ///
    /// # Errors
    ///
    /// Returns a localized error if its identifier is missing or ambiguous.
    pub fn component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        self.data.component(id)
    }

    /// Updates only the nested instance matching the constant snapshot's identifier.
    ///
    /// Removes connections to ports the updated instance no longer has atomically;
    /// other connections retain their order. Does not insert or rename instances.
    ///
    /// # Errors
    ///
    /// Returns a localized error for missing or ambiguous identifiers, without modifying state.
    pub fn update_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.data.update_component(component)
    }

    /// Returns detached exposed-port interface nodes.
    #[must_use]
    pub fn interface_components(&self) -> Vec<InterfaceComponent> {
        self.data.interface_components()
    }

    /// Replaces interface nodes with interned constant snapshots.
    ///
    /// Not checked and leaves exposed ports and connections untouched, so invalid
    /// drafts can be repaired in place. [`Self::validate`] reports problems and
    /// [`Self::save`] rejects write-scope errors.
    pub fn set_interface_components(&self, interfaces: Vec<InterfaceComponent>) {
        self.data.set_interface_components(interfaces);
    }

    /// Adds an interface node for an existing, unbound exposed port.
    ///
    /// # Errors
    ///
    /// Rejects occupied node IDs and missing, ambiguous, or already bound ports.
    pub fn add_interface_component(&self, interface: InterfaceComponent) -> Result<(), Message> {
        self.data.add_interface_component(interface)
    }

    /// Renames an interface node and rewrites its incident endpoints, leaving the port ID intact.
    ///
    /// Keeps connection order and bend points and does not rewrite expressions.
    /// Renaming a uniquely identified node to its current ID is a no-op.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous node or an occupied destination ID.
    pub fn rename_interface_component(
        &self,
        id: &ComponentKey,
        new_id: ComponentKey,
    ) -> Result<(), Message> {
        self.data.rename_interface_component(id, new_id)
    }

    /// Removes an interface node and its incident wires, leaving the exposed port.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous node.
    pub fn remove_interface_component(&self, id: &ComponentKey) -> Result<(), Message> {
        self.data.remove_interface_component(id)
    }

    /// Returns one detached exposed-port interface node.
    ///
    /// # Errors
    ///
    /// Returns a localized error if its identifier is missing or ambiguous.
    pub fn interface_component(&self, id: &ComponentKey) -> Result<InterfaceComponent, Message> {
        self.data.interface_component(id)
    }

    /// Updates only the interface node matching the constant snapshot's identifier.
    ///
    /// Rebinding to an existing, unbound exposed port rewrites matching wire endpoints
    /// atomically, preserving connection order and routes. Does not rename the node.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous node IDs and missing, ambiguous, or already bound
    /// destination ports without modifying state.
    pub fn update_interface_component(&self, interface: InterfaceComponent) -> Result<(), Message> {
        self.data.update_interface_component(interface)
    }

    /// Returns detached internal connections.
    #[must_use]
    pub fn connections(&self) -> Vec<Connection> {
        self.data.connections()
    }

    /// Replaces internal connections with interned constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_connections(&self, connections: Vec<Connection>) {
        self.data.set_connections(connections);
    }

    /// Appends a connection between nested instances or exposed-port interface nodes.
    ///
    /// Returns its current list index. Duplicate endpoint pairs are rejected in either
    /// direction unless either saved port type is `InputMulti`. New routes have no bend
    /// points. This does not perform full port compatibility or canvas validation.
    ///
    /// # Errors
    ///
    /// Returns localized missing/ambiguous endpoint or duplicate errors, without modifying state.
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
        self.data
            .edit_selected_connection(selection, |wires, index| {
                connection::reroute(wires, index, corner_points)
            })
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
        self.data
            .edit_selected_connection(selection, |wires, index| Ok(wires.remove(index)))
    }

    /// Removes and returns the first connection matching all four directed endpoint IDs.
    ///
    /// Other connections retain their order; subsequent list indices shift.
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

    /// Returns one detached connection by its current, non-stable list index.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the index is out of bounds.
    pub fn connection(&self, index: usize) -> Result<Connection, Message> {
        self.data.connection(index)
    }

    /// Returns detached source-language and translation data.
    #[must_use]
    pub fn translations(&self) -> Translations {
        self.data.translations()
    }

    /// Replaces translations with an interned constant snapshot.
    pub fn set_translations(&self, translations: Translations) {
        self.data.set_translations(translations);
    }

    /// Returns a detached parameter-definition snapshot.
    #[must_use]
    pub fn parameter_definition(&self) -> ParameterObjectDefinition {
        self.data.parameter_definition()
    }

    /// Replaces parameter definitions with an interned snapshot.
    pub fn set_parameter_definition(&self, definition: ParameterObjectDefinition) {
        self.data.set_parameter_definition(definition);
    }

    /// Returns a detached variable-definition snapshot.
    #[must_use]
    pub fn variable_definition(&self) -> VariableObjectDefinition {
        self.data.variable_definition()
    }

    /// Replaces variable definitions with an interned snapshot.
    pub fn set_variable_definition(&self, definition: VariableObjectDefinition) {
        self.data.set_variable_definition(definition);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_datastore::definition::StringDefinition;
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::constant::{
        BackgroundDecorationKind, Dimension, FontSize, ForegroundDecorationKind, PortGuiMetadata,
        PortLocation, Position, Rotation, TextDecoration,
    };
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_domain::{Icon, editable};
    use hrafnix_keys::{ParameterKey, VariableKey, component_key, port_key};
    use hrafnix_message::message::MessageCategory;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Local component with two exposed ports and their internal connection points.
    const COMPONENT: &str = r#"{
        "file-version": "1",
        "component": {
            "metadata": {
                "display-name": "Example", "description": "A component", "author": "Hrafnix",
                "minimum-version-major": 0, "minimum-version-minor": 1
            },
            "gui_metadata": {
                "dimensions": {"width": 10, "height": 10},
                "icon": {"type": "file", "path": "component.svg"}
            },
            "ports": [
                {
                    "id": "in", "display_name": "Input", "type": "input", "kind": "signal",
                    "required": false, "gui_metadata": {"location": {"x": 0, "y": 5}}
                },
                {
                    "id": "out", "display_name": "Output", "type": "output", "kind": "signal",
                    "required": false, "gui_metadata": {"location": {"x": 10, "y": 5}}
                }
            ],
            "foreground_decorations": [], "background_decorations": [],
            "components": [],
            "interface_components": [
                {"id": "entry", "port": "in", "position": {"x": 10, "y": 20}, "rotation": 0},
                {"id": "exit", "port": "out", "position": {"x": 40, "y": 20}, "rotation": 90}
            ],
            "connections": [],
            "translations": {"language": "en", "translations": {}},
            "parameter_definition": [], "variable_definition": []
        }
    }"#;

    /// Isolated temporary project for component lifecycle tests.
    struct TestDirectory {
        /// Directory owned by this fixture.
        path: Utf8PathBuf,
    }

    impl TestDirectory {
        /// Creates a uniquely named fixture directory.
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = Utf8PathBuf::try_from(std::env::temp_dir())
                .unwrap()
                .join(format!(
                    "hrafnix-design-component-{}-{}",
                    std::process::id(),
                    NEXT_ID.fetch_add(1, Ordering::Relaxed),
                ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }

        /// Creates a local project containing the component fixture.
        fn project(&self) -> Project {
            let project = Project::create(self.path.clone(), "test-project").unwrap();
            fs::create_dir(project.components_dir()).unwrap();
            fs::write(project.components_dir().join("example.hxc"), COMPONENT).unwrap();
            project
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.path).unwrap();
        }
    }

    /// Creates a nested instance with ordinary input/output snapshots.
    fn nested(component: &Component, id: ComponentKey) -> ComponentInstance {
        ComponentInstance::new(
            id,
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            component.metadata(),
            Position::new(80, 40),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            vec![
                Port::new(
                    port_key!("in").into(),
                    "Input".into(),
                    PortType::Input(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(0, 5)),
                    false,
                ),
                Port::new(
                    port_key!("out").into(),
                    "Output".into(),
                    PortType::Output(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(10, 5)),
                    false,
                ),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            Vec::new(),
        )
    }

    fn foreground(id: &str, position: Position, text: &str) -> ForegroundDecoration {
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

    fn background(id: &str, position: Position) -> BackgroundDecoration {
        BackgroundDecoration::new(
            id.to_owned().into(),
            position,
            Dimension::new(20, 20),
            BackgroundDecorationKind::Frame,
        )
    }

    #[test]
    fn main_port_rename_is_one_reversible_topology_command() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let before = component.snapshot();
        let id = port_key!("in").into();
        let new_id = port_key!("renamed").into();
        component.rename_port(&id, new_id).unwrap();
        let renamed = component.snapshot();
        assert_ne!(renamed, before);
        assert_eq!(component.status().undo_count(), 1);
        assert!(component.undo());
        assert_eq!(component.snapshot(), before);
        let status = component.status();
        component.rename_port(&id, id.clone()).unwrap();
        assert_eq!(component.status(), status);
        assert!(component.redo());
        assert_eq!(component.snapshot(), renamed);
    }

    #[test]
    fn foreground_decoration_crud_shares_edits_and_interns_snapshots() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        let first = foreground("title", Position::new(10, 10), "Title");
        let second = foreground("note", Position::new(40, 40), "Note");
        component.add_foreground_decoration(first.clone()).unwrap();
        component.add_foreground_decoration(second.clone()).unwrap();
        let snapshot = component.foreground_decoration("title").unwrap();
        assert!(component.data.foreground_decorations.try_write().is_some());
        assert!(
            snapshot
                .id()
                .ptr_eq(&project.shared_string_store().get("title"))
        );
        let mut edited: editable::ForegroundDecoration = snapshot.clone().into();
        edited.set_position(editable::Position::new(80, 80));
        edited.set_kind(editable::ForegroundDecorationKind::Text(
            editable::TextDecoration::new("Updated title".into(), editable::FontSize::new(1200)),
        ));
        assert_eq!(clone.foreground_decoration("title").unwrap(), first);
        component
            .update_foreground_decoration(edited.into())
            .unwrap();
        let updated = clone.foreground_decoration("title").unwrap();
        assert_eq!(updated.position(), Position::new(80, 80));
        assert_eq!(
            clone.foreground_decorations(),
            vec![updated.clone(), second.clone()]
        );
        assert_eq!(snapshot, first);
        let ForegroundDecorationKind::Text(text) = updated.kind() else {
            panic!("expected text decoration");
        };
        assert!(
            text.text()
                .ptr_eq(&project.shared_string_store().get("Updated title"))
        );
        component
            .rename_foreground_decoration("title", "title")
            .unwrap();
        assert_eq!(component.foreground_decoration("title").unwrap(), updated);
        component
            .rename_foreground_decoration("title", "heading".to_owned())
            .unwrap();
        assert!(component.foreground_decoration("title").is_err());
        let renamed = clone.foreground_decoration("heading").unwrap();
        assert_eq!(renamed.position(), Position::new(80, 80));
        assert!(
            renamed
                .id()
                .ptr_eq(&project.shared_string_store().get("heading"))
        );
        assert_eq!(
            component.remove_foreground_decoration("heading").unwrap(),
            renamed
        );
        assert_eq!(clone.foreground_decorations(), vec![second]);
    }

    #[test]
    fn background_decoration_crud_shares_edits_and_interns_snapshots() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        let first = background("frame", Position::new(10, 10));
        let second = background("other", Position::new(40, 40));
        component.add_background_decoration(first.clone()).unwrap();
        component.add_background_decoration(second.clone()).unwrap();
        let snapshot = component.background_decoration("frame").unwrap();
        assert!(component.data.background_decorations.try_write().is_some());
        assert!(
            snapshot
                .id()
                .ptr_eq(&project.shared_string_store().get("frame"))
        );
        let mut edited: editable::BackgroundDecoration = snapshot.clone().into();
        edited.set_position(editable::Position::new(90, 90));
        assert_eq!(clone.background_decoration("frame").unwrap(), first);
        component
            .update_background_decoration(edited.into())
            .unwrap();
        let updated = clone.background_decoration("frame").unwrap();
        assert_eq!(updated.position(), Position::new(90, 90));
        assert_eq!(
            clone.background_decorations(),
            vec![updated.clone(), second.clone()]
        );
        assert_eq!(snapshot, first);
        component
            .rename_background_decoration("frame", "frame")
            .unwrap();
        assert_eq!(component.background_decoration("frame").unwrap(), updated);
        component
            .rename_background_decoration("frame", "main".to_owned())
            .unwrap();
        assert!(component.background_decoration("frame").is_err());
        let renamed = clone.background_decoration("main").unwrap();
        assert_eq!(renamed.position(), Position::new(90, 90));
        assert!(
            renamed
                .id()
                .ptr_eq(&project.shared_string_store().get("main"))
        );
        assert_eq!(
            component.remove_background_decoration("main").unwrap(),
            renamed
        );
        assert_eq!(clone.background_decorations(), vec![second]);
    }

    #[test]
    fn decoration_selection_errors_leave_state_unchanged() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let fg = foreground("fg", Position::new(0, 0), "Label");
        for (decorations, id, key) in [
            (
                Vec::new(),
                "fg",
                "component_foreground_decoration_not_found",
            ),
            (
                vec![fg.clone()],
                "missing",
                "component_foreground_decoration_not_found",
            ),
            (vec![fg.clone(), fg], "fg", "files_duplicate_document_id"),
        ] {
            component.set_foreground_decorations(decorations.clone());
            let errors = [
                component.foreground_decoration(id).unwrap_err(),
                component
                    .update_foreground_decoration(foreground(id, Position::new(50, 50), "Changed"))
                    .unwrap_err(),
                component
                    .rename_foreground_decoration(id, "other")
                    .unwrap_err(),
                component.rename_foreground_decoration(id, id).unwrap_err(),
                component.remove_foreground_decoration(id).unwrap_err(),
            ];
            for error in errors {
                assert_eq!(error.translate_data().message_key().as_str(), key);
            }
            assert_eq!(component.foreground_decorations(), decorations);
        }
        let bg = background("bg", Position::new(0, 0));
        for (decorations, id, key) in [
            (
                Vec::new(),
                "bg",
                "component_background_decoration_not_found",
            ),
            (
                vec![bg.clone()],
                "missing",
                "component_background_decoration_not_found",
            ),
            (vec![bg.clone(), bg], "bg", "files_duplicate_document_id"),
        ] {
            component.set_background_decorations(decorations.clone());
            let errors = [
                component.background_decoration(id).unwrap_err(),
                component
                    .update_background_decoration(background(id, Position::new(50, 50)))
                    .unwrap_err(),
                component
                    .rename_background_decoration(id, "other")
                    .unwrap_err(),
                component.rename_background_decoration(id, id).unwrap_err(),
                component.remove_background_decoration(id).unwrap_err(),
            ];
            for error in errors {
                assert_eq!(error.translate_data().message_key().as_str(), key);
            }
            assert_eq!(component.background_decorations(), decorations);
        }
    }

    #[test]
    fn decoration_ids_share_the_instance_and_interface_namespace() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        component
            .add_component(nested(&component, component_key!("child").into()))
            .unwrap();
        component
            .add_foreground_decoration(foreground("fg", Position::new(0, 0), "Label"))
            .unwrap();
        component
            .add_background_decoration(background("bg", Position::new(40, 40)))
            .unwrap();
        let original = component.snapshot();
        for id in ["fg", "bg", "child", "entry", "exit"] {
            let errors = [
                component
                    .add_foreground_decoration(foreground(id, Position::new(80, 80), "Duplicate"))
                    .unwrap_err(),
                component
                    .add_background_decoration(background(id, Position::new(80, 80)))
                    .unwrap_err(),
            ];
            for error in errors {
                assert_eq!(
                    error.translate_data().message_key().as_str(),
                    "files_duplicate_document_id"
                );
            }
            if id != "fg" {
                assert_eq!(
                    component
                        .rename_foreground_decoration("fg", id)
                        .unwrap_err()
                        .translate_data()
                        .message_key()
                        .as_str(),
                    "files_duplicate_document_id"
                );
            }
            if id != "bg" {
                assert_eq!(
                    component
                        .rename_background_decoration("bg", id)
                        .unwrap_err()
                        .translate_data()
                        .message_key()
                        .as_str(),
                    "files_duplicate_document_id"
                );
            }
            assert_eq!(component.snapshot(), original);
        }
        for id in ["fg", "bg"] {
            let key = ComponentKey::new(id.to_owned().into()).unwrap();
            assert!(
                component
                    .add_component(nested(&component, key.clone()))
                    .is_err()
            );
            assert!(
                component
                    .rename_component(&component_key!("child").into(), key.clone())
                    .is_err()
            );
            assert!(
                component
                    .rename_interface_component(&component_key!("entry").into(), key.clone())
                    .is_err()
            );
            let interface = InterfaceComponent::new(
                key,
                port_key!("in").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            );
            assert!(component.add_interface_component(interface).is_err());
            assert_eq!(component.snapshot(), original);
        }
    }

    #[test]
    fn concurrent_decoration_adds_enforce_cross_layer_uniqueness() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let barrier = std::sync::Barrier::new(8);
        let successes = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for index in 0..8 {
                let component = component.clone();
                let barrier = &barrier;
                handles.push(scope.spawn(move || {
                    barrier.wait();
                    let result = if index % 2 == 0 {
                        component.add_foreground_decoration(foreground(
                            "shared",
                            Position::new(0, 0),
                            "Label",
                        ))
                    } else {
                        component
                            .add_background_decoration(background("shared", Position::new(0, 0)))
                    };
                    match result {
                        Ok(()) => true,
                        Err(error) => {
                            assert_eq!(
                                error.translate_data().message_key().as_str(),
                                "files_duplicate_document_id"
                            );
                            false
                        }
                    }
                }));
            }
            handles
                .into_iter()
                .map(|handle| usize::from(handle.join().unwrap()))
                .sum::<usize>()
        });
        assert_eq!(successes, 1);
        assert_eq!(
            component.foreground_decorations().len() + component.background_decorations().len(),
            1
        );
    }

    #[test]
    fn updating_an_instance_removes_only_connections_to_deleted_ports() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        let child_id: ComponentKey = component_key!("child").into();
        let other_id: ComponentKey = component_key!("other").into();
        let child = nested(&component, child_id.clone());
        let other = nested(&component, other_id.clone());
        component.set_components(vec![child.clone(), other.clone()]);
        let wire = |from: &str, from_port: &str, to: &str, to_port: &str| {
            Connection::new(
                ComponentKey::new(from.to_owned().into()).unwrap(),
                PortKey::new(from_port.to_owned().into()).unwrap(),
                ComponentKey::new(to.to_owned().into()).unwrap(),
                PortKey::new(to_port.to_owned().into()).unwrap(),
                ConnectionLine::new(vec![Position::new(30, 40)]),
            )
        };
        let incoming = wire("entry", "in", "child", "in");
        let outgoing = wire("child", "out", "other", "in");
        let unrelated = wire("other", "out", "exit", "out");
        component.set_connections(vec![incoming.clone(), outgoing.clone(), unrelated.clone()]);
        assert!(
            component
                .update_component(nested(&component, component_key!("missing").into()))
                .is_err()
        );
        assert_eq!(
            component.connections(),
            vec![incoming, outgoing.clone(), unrelated.clone()]
        );
        let mut edited: editable::ComponentInstance = child.clone().into();
        edited.ports_mut().retain(|port| port.id().as_str() != "in");
        component.update_component(edited.into()).unwrap();
        assert_eq!(clone.connections(), vec![outgoing, unrelated.clone()]);
        assert_eq!(clone.component(&other_id).unwrap(), other);
        assert_eq!(child.ports().len(), 2);
        let mut edited: editable::ComponentInstance =
            component.component(&child_id).unwrap().into();
        edited.ports_mut().clear();
        component.update_component(edited.into()).unwrap();
        assert_eq!(clone.connections(), vec![unrelated]);
    }

    #[test]
    fn instance_updates_reject_interface_id_collisions_without_changing_wires() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let entry: ComponentKey = component_key!("entry").into();
        component
            .add_component(nested(&component, component_key!("child").into()))
            .unwrap();
        component
            .add_connection(
                entry.clone(),
                port_key!("in").into(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
            .unwrap();
        let collision = nested(&component, entry);
        component.set_components(vec![collision.clone()]);
        let before = component.snapshot();
        let mut edited: editable::ComponentInstance = collision.into();
        edited.ports_mut().clear();
        let error = component.update_component(edited.into()).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(component.snapshot(), before);
    }

    #[test]
    fn interface_rebinding_preserves_wires_and_rejects_invalid_destinations_atomically() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let entry: ComponentKey = component_key!("entry").into();
        let input: PortKey = port_key!("in").into();
        let replacement: PortKey = port_key!("replacement").into();
        let mut port: editable::Port = component.port(&input).unwrap().into();
        port.set_id(replacement.clone());
        *port.gui_metadata_mut() = PortGuiMetadata::new(PortLocation::new(0, 7)).into();
        component.add_port(port.into()).unwrap();
        component
            .add_component(nested(&component, component_key!("child").into()))
            .unwrap();
        let wire = |from: &str, from_port: &str, to: &str, to_port: &str| {
            Connection::new(
                ComponentKey::new(from.to_owned().into()).unwrap(),
                PortKey::new(from_port.to_owned().into()).unwrap(),
                ComponentKey::new(to.to_owned().into()).unwrap(),
                PortKey::new(to_port.to_owned().into()).unwrap(),
                ConnectionLine::new(vec![if from == "entry" {
                    Position::new(30, 25)
                } else {
                    Position::new(60, 60)
                }]),
            )
        };
        let outgoing = wire("entry", "in", "child", "in");
        let incoming = wire("exit", "out", "child", "out");
        component.set_connections(vec![outgoing, incoming.clone()]);
        let mut edited: editable::InterfaceComponent =
            component.interface_component(&entry).unwrap().into();
        edited.set_port(replacement.clone());
        component.update_interface_component(edited.into()).unwrap();
        assert_eq!(
            component.connections(),
            vec![wire("entry", "replacement", "child", "in"), incoming]
        );
        component.validate().unwrap();
        component.save().unwrap();
        let reopened = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        assert_eq!(reopened.connections(), component.connections());
        assert_eq!(
            reopened.interface_component(&entry).unwrap().port(),
            &replacement
        );

        component.set_connections(vec![
            wire("entry", "replacement", "entry", "replacement"),
            wire("child", "in", "entry", "replacement"),
        ]);
        let mut edited: editable::InterfaceComponent =
            component.interface_component(&entry).unwrap().into();
        edited.set_port(input);
        component.update_interface_component(edited.into()).unwrap();
        assert_eq!(
            component.connections(),
            vec![
                wire("entry", "in", "entry", "in"),
                wire("child", "in", "entry", "in")
            ]
        );

        for (port, key) in [
            (port_key!("missing").into(), "component_port_not_found"),
            (
                port_key!("out").into(),
                "files_duplicate_interface_component_port",
            ),
        ] {
            let before = component.snapshot();
            let mut edited: editable::InterfaceComponent =
                component.interface_component(&entry).unwrap().into();
            edited.set_port(port);
            let error = component
                .update_interface_component(edited.into())
                .unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
            assert_eq!(component.snapshot(), before);
        }

        let port = component.port(&replacement).unwrap();
        let mut ports = component.ports();
        ports.push(port);
        component.set_ports(ports);
        let before = component.snapshot();
        let mut edited: editable::InterfaceComponent =
            component.interface_component(&entry).unwrap().into();
        edited.set_port(replacement);
        let error = component
            .update_interface_component(edited.into())
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_port_id"
        );
        assert_eq!(component.snapshot(), before);

        component.set_components(vec![nested(&component, entry.clone())]);
        let before = component.snapshot();
        let interface = component.interface_component(&entry).unwrap();
        let error = component.update_interface_component(interface).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(component.snapshot(), before);
    }

    #[test]
    fn project_opening_loads_all_fields_and_preserves_original_source_context() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let cached = project
            .data()
            .file_cache()
            .read_component_file(
                project.working_directory(),
                Utf8Path::new("example.hxc"),
                None,
            )
            .unwrap();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let source = cached.file();
        assert_eq!(
            component.file_path(),
            project.components_dir().join("example.hxc")
        );
        assert_eq!(component.source(), source.source());
        assert_eq!(component.source_hash(), source.file_hash());
        assert_eq!(component.source_interface_hash(), source.interface_hash());
        assert_eq!(
            component.source_required_port_groups(),
            source.required_port_groups()
        );
        assert_eq!(component.metadata(), Metadata::from(source.metadata()));
        assert_eq!(component.gui_metadata(), *source.gui_metadata());
        assert_eq!(
            component.ports(),
            source.ports().iter().map(Port::from).collect::<Vec<_>>()
        );
        assert_eq!(
            component.foreground_decorations(),
            source.foreground_decorations()
        );
        assert_eq!(
            component.background_decorations(),
            source.background_decorations()
        );
        assert_eq!(component.components(), Vec::<ComponentInstance>::new());
        assert_eq!(
            component.interface_components(),
            source
                .interface_components()
                .iter()
                .map(InterfaceComponent::from)
                .collect::<Vec<_>>()
        );
        assert_eq!(component.connections(), Vec::<Connection>::new());
        assert_eq!(
            component.translations(),
            Translations::from(source.translations())
        );
        assert_eq!(
            component.parameter_definition(),
            *source.parameter_definition()
        );
        assert_eq!(
            component.variable_definition(),
            *source.variable_definition()
        );
    }

    #[test]
    fn clones_share_independent_fields_and_reads_release_their_locks() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        for shared in [
            Arc::ptr_eq(&component.data.metadata, &clone.data.metadata),
            Arc::ptr_eq(&component.data.gui_metadata, &clone.data.gui_metadata),
            Arc::ptr_eq(&component.data.ports, &clone.data.ports),
            Arc::ptr_eq(
                &component.data.foreground_decorations,
                &clone.data.foreground_decorations,
            ),
            Arc::ptr_eq(
                &component.data.background_decorations,
                &clone.data.background_decorations,
            ),
            Arc::ptr_eq(&component.data.components, &clone.data.components),
            Arc::ptr_eq(
                &component.data.interface_components,
                &clone.data.interface_components,
            ),
            Arc::ptr_eq(&component.data.connections, &clone.data.connections),
            Arc::ptr_eq(&component.data.translations, &clone.data.translations),
            Arc::ptr_eq(
                &component.data.parameter_definition,
                &clone.data.parameter_definition,
            ),
            Arc::ptr_eq(
                &component.data.variable_definition,
                &clone.data.variable_definition,
            ),
        ] {
            assert!(shared);
        }
        let metadata = component.metadata();
        let gui = component.gui_metadata();
        let ports = component.ports();
        let foreground = component.foreground_decorations();
        let background = component.background_decorations();
        let instances = component.components();
        let interfaces = component.interface_components();
        let connections = component.connections();
        let translations = component.translations();
        let parameters = component.parameter_definition();
        let variables = component.variable_definition();
        assert!(component.data.metadata.try_write().is_some());
        assert!(component.data.gui_metadata.try_write().is_some());
        assert!(component.data.ports.try_write().is_some());
        assert!(component.data.foreground_decorations.try_write().is_some());
        assert!(component.data.background_decorations.try_write().is_some());
        assert!(component.data.components.try_write().is_some());
        assert!(component.data.interface_components.try_write().is_some());
        assert!(component.data.connections.try_write().is_some());
        assert!(component.data.translations.try_write().is_some());
        assert!(component.data.parameter_definition.try_write().is_some());
        assert!(component.data.variable_definition.try_write().is_some());
        {
            let _instances = component.data.components.write();
            component.set_name("Edited");
            component.set_gui_metadata(GuiMetadata::new(
                Dimension::new(20, 30),
                Icon::File("new.svg".into()),
            ));
        }
        assert_eq!(clone.name(), "Edited");
        assert_eq!(metadata.display_name(), "Example");
        assert_eq!(gui.dimensions(), Dimension::new(10, 10));
        assert_eq!(clone.gui_metadata().dimensions(), Dimension::new(20, 30));
        assert_eq!(ports.len(), 2);
        assert_eq!(foreground, Vec::<ForegroundDecoration>::new());
        assert_eq!(background, Vec::<BackgroundDecoration>::new());
        assert_eq!(instances, Vec::<ComponentInstance>::new());
        assert_eq!(interfaces.len(), 2);
        assert_eq!(connections, Vec::<Connection>::new());
        assert_eq!(translations.language(), "en");
        assert_eq!(parameters.count(), 0);
        assert_eq!(variables.count(), 0);
    }

    #[test]
    fn individual_edits_publish_only_constant_snapshots_and_intern_values() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        let input = component.port(&port_key!("in").into()).unwrap();
        let output = component.port(&port_key!("out").into()).unwrap();
        let entry = component
            .interface_component(&component_key!("entry").into())
            .unwrap();
        let exit = component
            .interface_component(&component_key!("exit").into())
            .unwrap();
        let child = nested(&component, component_key!("child").into());
        let other = nested(&component, component_key!("other").into());
        component.set_components(vec![child.clone(), other.clone()]);
        let mut port: editable::Port = input.clone().into();
        port.set_display_name("Updated Input".into());
        assert_eq!(clone.port(input.id()).unwrap(), input);
        component.update_port(port.into()).unwrap();
        assert_eq!(clone.ports(), vec![clone.port(input.id()).unwrap(), output]);
        assert!(
            clone
                .port(input.id())
                .unwrap()
                .display_name()
                .ptr_eq(&project.shared_string_store().get("Updated Input"))
        );

        let mut interface: editable::InterfaceComponent = entry.clone().into();
        interface.set_position(editable::Position::new(20, 40));
        interface.set_port(PortKey::new("out".to_owned().into()).unwrap());
        component.remove_interface_component(exit.id()).unwrap();
        assert_eq!(clone.interface_component(entry.id()).unwrap(), entry);
        component
            .update_interface_component(interface.into())
            .unwrap();
        let updated = clone.interface_component(entry.id()).unwrap();
        assert_eq!(updated.position(), Position::new(20, 40));
        assert_eq!(clone.interface_components(), vec![updated.clone()]);
        assert!(
            updated
                .port()
                .as_shareable_string()
                .ptr_eq(&project.shared_string_store().get("out"))
        );

        let mut instance: editable::ComponentInstance = child.clone().into();
        instance.set_position(editable::Position::new(100, 100));
        instance
            .metadata_mut()
            .set_display_name("Updated child".into());
        assert_eq!(clone.component(child.id()).unwrap(), child);
        component.update_component(instance.into()).unwrap();
        let updated = clone.component(child.id()).unwrap();
        assert_eq!(updated.position(), Position::new(100, 100));
        assert_eq!(clone.components(), vec![updated.clone(), other]);
        assert!(
            updated
                .metadata()
                .display_name()
                .ptr_eq(&project.shared_string_store().get("Updated child"))
        );
    }

    #[test]
    fn bulk_edits_share_state_without_modifying_cached_or_source_snapshots() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        let source_hash = component.source_hash();
        let interface_hash = component.source_interface_hash();
        let requirements = component.source_required_port_groups();
        let mut metadata: editable::Metadata = component.metadata().into();
        metadata.set_display_name("Bulk edit".into());
        component.set_metadata(metadata.into());
        component.set_description("Updated description");
        component.set_author("Updated author");
        component.set_ports(Vec::new());
        component.set_interface_components(Vec::new());
        component.set_foreground_decorations(vec![ForegroundDecoration::new(
            "label".into(),
            Position::new(0, 0),
            Dimension::new(10, 10),
            ForegroundDecorationKind::Text(TextDecoration::new(
                "Label".into(),
                FontSize::new(1000),
            )),
        )]);
        component.set_background_decorations(vec![BackgroundDecoration::new(
            "frame".into(),
            Position::new(20, 20),
            Dimension::new(10, 10),
            BackgroundDecorationKind::Frame,
        )]);
        let mut translations: editable::Translations = component.translations().into();
        translations.set_language("de".into());
        component.set_translations(translations.into());
        component.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    ParameterKey::new("p_label".into()).unwrap(),
                    StringDefinition::new("Parameter"),
                )
                .finish(),
        );
        component.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    VariableKey::new("v_label".into()).unwrap(),
                    StringDefinition::new("Variable"),
                )
                .finish(),
        );
        assert_eq!(clone.name(), "Bulk edit");
        assert_eq!(clone.description(), "Updated description");
        assert_eq!(clone.author(), "Updated author");
        assert_eq!(clone.ports(), Vec::<Port>::new());
        assert_eq!(
            clone.interface_components(),
            Vec::<InterfaceComponent>::new()
        );
        assert_eq!(clone.foreground_decorations().len(), 1);
        assert_eq!(clone.background_decorations().len(), 1);
        assert_eq!(clone.translations().language(), "de");
        assert_eq!(clone.parameter_definition().count(), 1);
        assert_eq!(clone.variable_definition().count(), 1);
        assert_eq!(clone.source_hash(), source_hash);
        assert_eq!(clone.source_interface_hash(), interface_hash);
        assert_eq!(clone.source_required_port_groups(), requirements);
        let reopened = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        assert_eq!(reopened.name(), "Example");
        assert_eq!(reopened.ports().len(), 2);
        assert!(
            clone
                .name()
                .ptr_eq(&project.shared_string_store().get("Bulk edit"))
        );
    }

    #[test]
    fn standalone_topology_edits_update_bindings_and_wires() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let entry: ComponentKey = component_key!("entry").into();
        let child: ComponentKey = component_key!("child").into();
        let input: PortKey = port_key!("in").into();
        let renamed_input: PortKey = port_key!("renamed_input").into();
        let renamed_entry: ComponentKey = component_key!("renamed_entry").into();
        let renamed_child: ComponentKey = component_key!("renamed_child").into();

        component
            .add_component(nested(&component, child.clone()))
            .unwrap();
        component
            .add_connection(entry.clone(), input.clone(), child.clone(), input.clone())
            .unwrap();
        component
            .rename_port(&input, renamed_input.clone())
            .unwrap();
        component
            .rename_interface_component(&entry, renamed_entry.clone())
            .unwrap();
        component
            .rename_component(&child, renamed_child.clone())
            .unwrap();

        let connection = component.connection(0).unwrap();
        assert_eq!(connection.from_component(), &renamed_entry);
        assert_eq!(connection.from_port(), &renamed_input);
        assert_eq!(connection.to_component(), &renamed_child);
        assert_eq!(connection.to_port(), &input);
        assert_eq!(
            component
                .interface_component(&renamed_entry)
                .unwrap()
                .port(),
            &renamed_input
        );

        let port = component.port(&renamed_input).unwrap();
        let interface = component.interface_component(&renamed_entry).unwrap();
        component.remove_port(&renamed_input).unwrap();
        assert!(component.interface_component(&renamed_entry).is_err());
        assert_eq!(component.connections(), Vec::<Connection>::new());
        component.add_port(port).unwrap();
        component.add_interface_component(interface).unwrap();
        component
            .remove_interface_component(&renamed_entry)
            .unwrap();
        assert!(component.port(&renamed_input).is_ok());
    }

    #[test]
    fn connections_resolve_interface_nodes_and_preserve_duplicate_rules() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        component.set_components(vec![nested(&component, component_key!("child").into())]);
        let add = || {
            component.add_connection(
                component_key!("entry").into(),
                port_key!("in").into(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
        };
        assert_eq!(add().unwrap(), 0);
        let original = component.connection(0).unwrap();
        assert_eq!(original.line().midpoints(), &[]);
        let mut routed: editable::Connection = original.into();
        routed
            .line_mut()
            .set_midpoints(vec![editable::Position::new(20, 40)]);
        let original: Connection = routed.into();
        component.set_connections(vec![original.clone()]);
        assert!(
            original
                .from_component()
                .as_shareable_string()
                .ptr_eq(&project.shared_string_store().get("entry"))
        );
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_connection_duplicate"
        );
        let error = component
            .add_connection(
                component_key!("child").into(),
                port_key!("in").into(),
                component_key!("entry").into(),
                port_key!("in").into(),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_connection_duplicate"
        );
        assert_eq!(component.connections(), vec![original.clone()]);
        let mut child: editable::ComponentInstance = component
            .component(&component_key!("child").into())
            .unwrap()
            .into();
        child
            .ports_mut()
            .iter_mut()
            .find(|port| port.id().as_str() == "in")
            .unwrap()
            .set_port_type(PortType::InputMulti(SignalKind::Scalar));
        component.update_component(child.into()).unwrap();
        assert_eq!(add().unwrap(), 1);
        let second = component.connection(1).unwrap();
        let removed = component
            .remove_connection(
                original.from_component(),
                original.from_port(),
                original.to_component(),
                original.to_port(),
            )
            .unwrap();
        assert_eq!(removed, original);
        assert_eq!(component.connections(), vec![second]);
        let missing = component.connection(usize::MAX).unwrap_err();
        assert_eq!(
            missing.translate_data().message_key().as_str(),
            "component_connection_index_out_of_bounds"
        );
    }

    #[test]
    fn connection_endpoint_errors_reject_ambiguous_namespaces_and_wrong_interface_ports() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let child = nested(&component, component_key!("child").into());
        component.set_components(vec![child.clone()]);
        let error = component
            .add_connection(
                component_key!("entry").into(),
                port_key!("out").into(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_connection_unknown_port"
        );
        let add = || {
            component.add_connection(
                component_key!("entry").into(),
                port_key!("in").into(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
        };
        let ports = component.ports();
        component.set_ports(Vec::new());
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_connection_unknown_port"
        );
        component.set_ports(ports);
        let restored_ports = component.ports();
        let input = component.port(&port_key!("in").into()).unwrap();
        component.set_ports(vec![input.clone(), input]);
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_duplicate_port_id"
        );
        component.set_ports(restored_ports);
        let collision = nested(&component, component_key!("entry").into());
        component.set_components(vec![child.clone(), collision]);
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        component.set_components(vec![child]);
        let entry = component
            .interface_component(&component_key!("entry").into())
            .unwrap();
        component.set_interface_components(vec![entry.clone(), entry]);
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(component.connections(), Vec::<Connection>::new());
    }

    #[test]
    fn single_item_selection_errors_do_not_modify_component_state() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let missing_id: ComponentKey = component_key!("missing").into();
        let missing_port: PortKey = port_key!("missing").into();
        assert_eq!(
            component
                .component(&missing_id)
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "component_instance_not_found"
        );
        assert_eq!(
            component
                .interface_component(&missing_id)
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "component_interface_component_not_found"
        );
        assert_eq!(
            component
                .port(&missing_port)
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "component_port_not_found"
        );
        let ports = component.ports();
        let interfaces = component.interface_components();
        let mut port: editable::Port = component.port(&port_key!("in").into()).unwrap().into();
        port.set_id(missing_port.clone());
        assert_eq!(
            component
                .update_port(port.into())
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "component_port_not_found"
        );
        assert_eq!(component.ports(), ports);
        let mut interface: editable::InterfaceComponent = component
            .interface_component(&component_key!("entry").into())
            .unwrap()
            .into();
        interface.set_id(missing_id.clone());
        assert_eq!(
            component
                .update_interface_component(interface.into())
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "component_interface_component_not_found"
        );
        assert_eq!(component.interface_components(), interfaces);
        assert_eq!(
            component
                .update_component(nested(&component, missing_id.clone()))
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "component_instance_not_found"
        );
        assert_eq!(component.components(), Vec::<ComponentInstance>::new());
        let input = component.port(&port_key!("in").into()).unwrap();
        component.set_ports(vec![input.clone(), input.clone()]);
        assert_eq!(
            component
                .update_port(input.clone())
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "files_duplicate_port_id"
        );
        assert_eq!(component.ports(), vec![input.clone(), input]);
        let entry = component
            .interface_component(&component_key!("entry").into())
            .unwrap();
        component.set_interface_components(vec![entry.clone(), entry.clone()]);
        assert_eq!(
            component
                .update_interface_component(entry.clone())
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(component.interface_components(), vec![entry.clone(), entry]);
        let child = nested(&component, component_key!("child").into());
        component.set_components(vec![child.clone(), child.clone()]);
        assert_eq!(
            component
                .update_component(child.clone())
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "files_duplicate_component_id"
        );
        assert_eq!(component.components(), vec![child.clone(), child]);
        let error = component
            .remove_connection(
                &missing_id,
                &missing_port,
                &component_key!("other").into(),
                &port_key!("out").into(),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "component_connection_not_found"
        );
        assert_eq!(component.connections(), Vec::<Connection>::new());
    }

    #[test]
    fn concurrent_edits_preserve_metadata_fields_and_reject_duplicate_connections_atomically() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        component.set_components(vec![nested(&component, component_key!("child").into())]);
        let barrier = Barrier::new(4);
        std::thread::scope(|scope| {
            let name_component = component.clone();
            let name_barrier = &barrier;
            scope.spawn(move || {
                name_barrier.wait();
                name_component.set_name("Concurrent name");
            });
            let description_component = component.clone();
            let description_barrier = &barrier;
            scope.spawn(move || {
                description_barrier.wait();
                description_component.set_description("Concurrent description");
            });
            let mut handles = Vec::new();
            for _ in 0..2 {
                let component = component.clone();
                let barrier = &barrier;
                handles.push(scope.spawn(move || {
                    barrier.wait();
                    component.add_connection(
                        component_key!("entry").into(),
                        port_key!("in").into(),
                        component_key!("child").into(),
                        port_key!("in").into(),
                    )
                }));
            }
            let results: Vec<_> = handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect();
            assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
            for error in results.into_iter().filter_map(Result::err) {
                assert_eq!(
                    error.translate_data().message_key().as_str(),
                    "files_connection_duplicate"
                );
            }
        });
        assert_eq!(component.name(), "Concurrent name");
        assert_eq!(component.description(), "Concurrent description");
        assert_eq!(component.author(), "Hrafnix");
        assert_eq!(component.connections().len(), 1);
    }

    #[test]
    fn project_opening_allows_semantically_invalid_components_to_be_repaired() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxc");
        fs::write(
            project.components_dir().join(name),
            COMPONENT.replace("\"id\": \"exit\"", "\"id\": \"entry\""),
        )
        .unwrap();

        let component = project.open_component(name).unwrap();
        assert!(component.validate().is_err());
        assert!(component.save().is_err());
        component.set_interface_components(Vec::new());
        component.validate().unwrap();
        component.save().unwrap();
        assert_eq!(
            project.open_component(name).unwrap().interface_components(),
            Vec::<InterfaceComponent>::new()
        );
    }

    #[test]
    fn project_opening_rejects_invalid_names_and_missing_files_with_localized_errors() {
        let directory = TestDirectory::new();
        let project = directory.project();
        for name in [
            "../example.hxc",
            "nested/example.hxc",
            "example.hxm",
            "missing.hxc",
        ] {
            let error = project.open_component(Utf8Path::new(name)).unwrap_err();
            assert_eq!(error.category(), MessageCategory::File);
            assert_ne!(error.translate_data().message_key().as_str(), "");
        }
    }

    #[test]
    fn instantiating_a_copy_uses_current_interface_defaults_and_destination_source() {
        let source_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let target_directory = TestDirectory::new();
        let target_project =
            Project::create(target_directory.path.clone(), "target-project").unwrap();
        let source = Component::open(&source_project, Utf8Path::new("example.hxc")).unwrap();
        let input: PortKey = port_key!("edited_input").into();
        source
            .rename_port(&port_key!("in").into(), input.clone())
            .unwrap();
        source.set_name("Edited definition");
        let definition = ParameterObjectDefinition::builder()
            .with(
                ParameterKey::new("p_label".into()).unwrap(),
                StringDefinition::new_with_default("Label", "Edited default"),
            )
            .finish();
        source.set_parameter_definition(definition.clone());
        let mut child: editable::ComponentInstance =
            nested(&source, component_key!("child").into()).into();
        child
            .ports_mut()
            .iter_mut()
            .find(|port| port.id().as_str() == "in")
            .unwrap()
            .set_required(true);
        child
            .required_port_groups_mut()
            .push(vec![port_key!("in").into()]);
        source.add_component(child.into()).unwrap();
        source
            .add_connection(
                component_key!("entry").into(),
                input.clone(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
            .unwrap();
        assert!(!source.port(&input).unwrap().required());
        assert_eq!(
            source.source_required_port_groups(),
            Vec::<Vec<PortKey>>::new()
        );

        let destination = Utf8Path::new("copied.hxc");
        let copy = source
            .copy_to_project(&target_project, destination)
            .unwrap();
        let id: ComponentKey = component_key!("instance").into();
        let position = Position::new(120, 80);
        let rotation = Rotation::Degrees90;
        let instance = copy.instantiate(id.clone(), position, rotation).unwrap();

        assert_eq!(instance.id(), &id);
        assert_eq!(instance.position(), position);
        assert_eq!(instance.rotation(), rotation);
        assert_eq!(
            instance.source(),
            &ComponentSource::File {
                path: destination.to_owned(),
            }
        );
        assert_ne!(instance.source(), source.source());
        assert_eq!(instance.metadata(), &copy.metadata());
        assert_eq!(instance.metadata().display_name(), "Edited definition");
        assert_eq!(instance.gui_metadata(), &copy.gui_metadata());
        let mut required: editable::Port = copy.port(&input).unwrap().into();
        required.set_required(true);
        assert_eq!(
            instance.ports(),
            &[
                required.into(),
                copy.port(&port_key!("out").into()).unwrap()
            ]
        );
        assert_eq!(instance.required_port_groups(), &[vec![input]]);
        assert_eq!(
            instance.parameters(),
            &ParameterObjectFrozen::new(definition)
        );
        assert_eq!(
            instance
                .parameters()
                .get("p_label")
                .unwrap()
                .get_string()
                .unwrap()
                .value(),
            "Edited default"
        );
        assert!(
            instance.metadata().display_name().ptr_eq(
                &target_project
                    .shared_string_store()
                    .get("Edited definition")
            )
        );
        copy.set_name("Later edit");
        copy.set_ports(Vec::new());
        copy.set_parameter_definition(ParameterObjectDefinition::builder().finish());
        assert_eq!(instance.metadata().display_name(), "Edited definition");
        assert_eq!(instance.ports().len(), 2);
        assert_eq!(instance.parameters().definition().count(), 1);
        assert!(!target_project.components_dir().exists());
        let reopened = Component::open(&source_project, Utf8Path::new("example.hxc")).unwrap();
        assert_eq!(reopened.name(), "Example");
        assert_eq!(reopened.parameter_definition().count(), 0);
    }

    #[test]
    fn copied_drafts_validate_before_creating_components_directory() {
        let source_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let target_directory = TestDirectory::new();
        let target_project =
            Project::create(target_directory.path.clone(), "target-project").unwrap();
        let name = Utf8Path::new("example.hxc");
        let source = Component::open(&source_project, name).unwrap();
        let copy = source.copy_to_project(&target_project, name).unwrap();
        let child = nested(&copy, component_key!("child").into());
        copy.set_components(vec![child.clone(), child.clone()]);
        let before = copy.snapshot();

        assert!(copy.save().is_err());
        assert!(!target_project.components_dir().exists());
        assert_eq!(copy.snapshot(), before);

        let mut child: editable::ComponentInstance = child.into();
        child
            .ports_mut()
            .iter_mut()
            .find(|port| port.id().as_str() == "in")
            .unwrap()
            .set_required(true);
        child
            .required_port_groups_mut()
            .push(vec![port_key!("in").into()]);
        copy.set_components(vec![child.into()]);
        assert!(copy.validate().is_err());
        ComponentFile::try_from(&copy.snapshot())
            .unwrap()
            .validate_for_write()
            .unwrap();
        copy.save().unwrap();
        assert!(copy.file_path().is_file());
        let reopened = Component::open(&target_project, name).unwrap();
        assert_eq!(reopened.components(), copy.components());
        assert!(reopened.validate().is_err());
    }

    #[test]
    fn copied_components_replace_the_destination_without_changing_the_source() {
        let source_directory = TestDirectory::new();
        let target_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let target_project = target_directory.project();
        let name = Utf8Path::new("example.hxc");
        let source = Component::open(&source_project, name).unwrap();
        source.set_name("Replacement");
        let copy = source.copy_to_project(&target_project, name).unwrap();
        copy.save().unwrap();
        assert_eq!(
            Component::open(&target_project, name).unwrap().name(),
            "Replacement"
        );

        copy.set_name("Copy only");
        copy.save().unwrap();
        assert_eq!(
            Component::open(&target_project, name).unwrap().name(),
            "Copy only"
        );
        assert_ne!(
            Component::open(&source_project, name).unwrap().name(),
            "Copy only"
        );
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;
    use hrafnix_datastore::definition::StringDefinition;
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::constant::{
        BackgroundDecorationKind, Dimension, FontSize, ForegroundDecorationKind, PortGuiMetadata,
        PortLocation, Position, Rotation, TextDecoration,
    };
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_domain::{Icon, editable};
    use hrafnix_keys::{ParameterKey, VariableKey, component_key, port_key};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Local component with two exposed ports and their internal connection points.
    const COMPONENT: &str = r#"{
        "file-version": "1",
        "component": {
            "metadata": {
                "display-name": "Example", "description": "A component", "author": "Hrafnix",
                "minimum-version-major": 0, "minimum-version-minor": 1
            },
            "gui_metadata": {
                "dimensions": {"width": 10, "height": 10},
                "icon": {"type": "file", "path": "component.svg"}
            },
            "ports": [
                {
                    "id": "in", "display_name": "Input", "type": "input", "kind": "signal",
                    "required": false, "gui_metadata": {"location": {"x": 0, "y": 5}}
                },
                {
                    "id": "out", "display_name": "Output", "type": "output", "kind": "signal",
                    "required": false, "gui_metadata": {"location": {"x": 10, "y": 5}}
                }
            ],
            "foreground_decorations": [], "background_decorations": [],
            "components": [],
            "interface_components": [
                {"id": "entry", "port": "in", "position": {"x": 10, "y": 20}, "rotation": 0},
                {"id": "exit", "port": "out", "position": {"x": 40, "y": 20}, "rotation": 90}
            ],
            "connections": [],
            "translations": {"language": "en", "translations": {}},
            "parameter_definition": [], "variable_definition": []
        }
    }"#;

    /// Isolated temporary project for component lifecycle tests.
    struct TestDirectory {
        /// Directory owned by this fixture.
        path: Utf8PathBuf,
    }

    impl TestDirectory {
        /// Creates a uniquely named fixture directory.
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = Utf8PathBuf::try_from(std::env::current_dir().unwrap())
                .unwrap()
                .join(format!(
                    "hrafnix-design-component-{}-{}",
                    std::process::id(),
                    NEXT_ID.fetch_add(1, Ordering::Relaxed),
                ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }

        /// Creates a local project containing the component fixture.
        fn project(&self) -> Project {
            let project = Project::create(self.path.clone(), "test-project").unwrap();
            fs::create_dir(project.components_dir()).unwrap();
            fs::write(project.components_dir().join("example.hxc"), COMPONENT).unwrap();
            project
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.path).unwrap();
        }
    }

    /// Creates a nested instance with ordinary input/output snapshots.
    fn nested(component: &Component, id: ComponentKey) -> ComponentInstance {
        ComponentInstance::new(
            id,
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            component.metadata(),
            Position::new(80, 40),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(10, 10), Icon::File("child.svg".into())),
            vec![
                Port::new(
                    port_key!("in").into(),
                    "Input".into(),
                    PortType::Input(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(0, 5)),
                    false,
                ),
                Port::new(
                    port_key!("out").into(),
                    "Output".into(),
                    PortType::Output(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(10, 5)),
                    false,
                ),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            Vec::new(),
        )
    }

    #[test]
    fn create_save_reopen_and_instantiate_use_current_definition_snapshots() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let name = Utf8Path::new("created.hxc");
        let metadata = Metadata::new(
            "Created".into(),
            "".into(),
            "".into(),
            MinimumVersion::new(0, 1),
        );
        let gui = GuiMetadata::new(Dimension::new(20, 20), Icon::File("created.svg".into()));
        let component = Component::create(&project, name, metadata.clone(), gui.clone()).unwrap();
        assert_eq!(component.validate(), Ok(()));
        assert!(!component.status().is_dirty());
        let original_bytes = fs::read(component.file_path()).unwrap();
        assert!(Component::create(&project, name, metadata, gui).is_err());
        assert_eq!(fs::read(component.file_path()).unwrap(), original_bytes);
        let cached = project
            .data()
            .file_cache()
            .read_component_file(project.working_directory(), name, None)
            .unwrap();
        let original_hash = component.source_hash();
        component.set_name("Saved component");
        component.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    ParameterKey::new("p_label".into()).unwrap(),
                    StringDefinition::new_with_default("Label", "Default label"),
                )
                .finish(),
        );
        component.save().unwrap();
        assert!(!component.status().is_dirty());
        assert!(!cached.is_current());
        assert_eq!(component.source_hash(), original_hash);
        let reopened = Component::open(&project, name).unwrap();
        assert_eq!(reopened.snapshot(), component.snapshot());
        let instance = component
            .instantiate(
                component_key!("instance").into(),
                Position::new(80, 20),
                Rotation::Degrees90,
            )
            .unwrap();
        assert_eq!(instance.source(), component.source());
        assert_eq!(instance.metadata().display_name(), "Saved component");
        assert_eq!(instance.position(), Position::new(80, 20));
        assert_eq!(instance.rotation(), Rotation::Degrees90);
        assert_eq!(
            instance.parameters().definition(),
            &component.parameter_definition()
        );
        assert!(
            instance
                .metadata()
                .display_name()
                .ptr_eq(&project.shared_string_store().get("Saved component"))
        );
        assert!(component.undo());
        assert!(component.status().is_dirty());
        assert!(component.redo());
        assert!(!component.status().is_dirty());
    }

    fn assert_undoable(component: &Component, edit: impl FnOnce()) {
        let before = component.snapshot();
        let revision = component.status().revision();
        edit();
        let after = component.snapshot();
        assert_ne!(before, after);
        assert_eq!(component.status().revision(), revision + 1);
        assert!(component.clone().undo());
        assert_eq!(component.snapshot(), before);
        assert!(component.redo());
        assert_eq!(component.snapshot(), after);
    }

    #[test]
    fn every_editable_component_field_participates_in_undo_and_redo() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        assert_undoable(&component, || component.set_name("Edited"));
        assert_undoable(&component, || {
            component.set_description("Edited description");
        });
        assert_undoable(&component, || component.set_author("Edited author"));
        assert_undoable(&component, || {
            component.set_gui_metadata(GuiMetadata::new(
                Dimension::new(40, 40),
                Icon::File("edited.svg".into()),
            ));
        });
        assert_undoable(&component, || component.set_ports(Vec::new()));
        assert_undoable(&component, || {
            component.set_foreground_decorations(vec![ForegroundDecoration::new(
                "label".into(),
                Position::new(0, 0),
                Dimension::new(10, 10),
                ForegroundDecorationKind::Text(TextDecoration::new(
                    "Label".into(),
                    FontSize::new(1000),
                )),
            )]);
        });
        assert_undoable(&component, || {
            component.set_background_decorations(vec![BackgroundDecoration::new(
                "frame".into(),
                Position::new(20, 20),
                Dimension::new(10, 10),
                BackgroundDecorationKind::Frame,
            )]);
        });
        assert_undoable(&component, || {
            component.set_components(vec![nested(&component, component_key!("child").into())]);
        });
        assert_undoable(&component, || {
            component.set_interface_components(Vec::new());
        });
        assert_undoable(&component, || {
            component.set_connections(vec![Connection::new(
                component_key!("child").into(),
                port_key!("in").into(),
                component_key!("child").into(),
                port_key!("out").into(),
                ConnectionLine::new(Vec::new()),
            )]);
        });
        assert_undoable(&component, || {
            component.set_translations(Translations::new(
                "de".into(),
                std::collections::BTreeMap::new(),
            ));
        });
        assert_undoable(&component, || {
            component.set_parameter_definition(
                ParameterObjectDefinition::builder()
                    .with(
                        ParameterKey::new("p_label".into()).unwrap(),
                        StringDefinition::new("Label"),
                    )
                    .finish(),
            );
        });
        assert_undoable(&component, || {
            component.set_variable_definition(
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
    fn required_port_groups_are_derived_from_current_wiring_when_saved_or_instantiated() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxc");
        let component = Component::open(&project, name).unwrap();
        let mut child: editable::ComponentInstance =
            nested(&component, component_key!("child").into()).into();
        child
            .ports_mut()
            .iter_mut()
            .find(|port| port.id().as_str() == "in")
            .unwrap()
            .set_required(true);
        component.add_component(child.into()).unwrap();
        component
            .add_connection(
                component_key!("entry").into(),
                port_key!("in").into(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
            .unwrap();
        assert_eq!(
            component.source_required_port_groups(),
            Vec::<Vec<PortKey>>::new()
        );
        assert_eq!(
            component.required_port_groups().unwrap(),
            vec![vec![PortKey::from(port_key!("in"))]]
        );
        let instance = component
            .instantiate(
                component_key!("instance").into(),
                Position::new(200, 200),
                Rotation::Degrees0,
            )
            .unwrap();
        assert_eq!(
            instance.required_port_groups(),
            &[vec![PortKey::from(port_key!("in"))]]
        );
        assert!(
            instance
                .ports()
                .iter()
                .find(|port| port.id().as_str() == "in")
                .unwrap()
                .required()
        );
        assert_eq!(component.validate(), Ok(()));
        component.save().unwrap();
        let reopened = Component::open(&project, name).unwrap();
        assert_eq!(
            reopened.source_required_port_groups(),
            vec![vec![PortKey::from(port_key!("in"))]]
        );
        assert!(reopened.port(&port_key!("in").into()).unwrap().required());
        assert!(component.undo());
        assert_eq!(
            component.required_port_groups().unwrap(),
            Vec::<Vec<PortKey>>::new()
        );
        assert!(component.status().is_dirty());
    }

    #[test]
    fn removing_an_instance_restores_its_order_and_incident_connections_in_one_undo() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let first = nested(&component, component_key!("first").into());
        let second = nested(&component, component_key!("second").into());
        component.add_component(first.clone()).unwrap();
        component.add_component(second.clone()).unwrap();
        let before = component.status();
        assert!(component.add_component(first.clone()).is_err());
        assert!(
            component
                .add_component(nested(&component, component_key!("entry").into()))
                .is_err()
        );
        assert_eq!(component.status(), before);
        component
            .add_connection(
                component_key!("entry").into(),
                port_key!("in").into(),
                first.id().clone(),
                port_key!("in").into(),
            )
            .unwrap();
        component
            .add_connection(
                first.id().clone(),
                port_key!("out").into(),
                second.id().clone(),
                port_key!("in").into(),
            )
            .unwrap();
        component
            .add_connection(
                second.id().clone(),
                port_key!("out").into(),
                component_key!("exit").into(),
                port_key!("out").into(),
            )
            .unwrap();
        let (before, snapshot) = component.snapshot_with_status();
        assert_eq!(component.remove_component(first.id()).unwrap(), first);
        assert_eq!(component.status().revision(), before.revision() + 1);
        assert_eq!(component.components(), vec![second.clone()]);
        assert_eq!(component.connections().len(), 1);
        assert_eq!(
            component.connection(0).unwrap().from_component(),
            second.id()
        );
        assert!(component.undo());
        assert_eq!(component.snapshot(), snapshot);
        assert!(component.redo());
        assert_eq!(component.connections().len(), 1);
        let before = component.status();
        assert!(component.remove_component(first.id()).is_err());
        assert_eq!(component.status(), before);
    }

    #[test]
    fn invalid_component_save_keeps_dirty_state_history_and_last_saved_bytes() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxc");
        let component = Component::open(&project, name).unwrap();
        let bytes = fs::read(component.file_path()).unwrap();
        let cached = project
            .data()
            .file_cache()
            .read_component_file(project.working_directory(), name, None)
            .unwrap();
        component.set_gui_metadata(GuiMetadata::new(
            Dimension::new(1, 1),
            Icon::File("component.svg".into()),
        ));
        let before = component.status();
        assert!(component.validate().is_err());
        assert!(component.save().is_err());
        assert_eq!(component.status(), before);
        assert!(component.status().is_dirty());
        assert_eq!(fs::read(component.file_path()).unwrap(), bytes);
        assert!(cached.is_current());
        assert!(component.undo());
        assert!(!component.status().is_dirty());
    }

    #[test]
    fn component_batch_edits_all_topology_fields_and_can_be_revisited() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let clone = component.clone();
        let (status, before) = component.snapshot_with_status();
        let origin = component.history().current();
        let port_id: PortKey = port_key!("in").into();
        let entry_id: ComponentKey = component_key!("entry").into();
        let child = nested(&component, component_key!("child").into());
        let mut port: editable::Port = component.port(&port_id).unwrap().into();
        port.set_display_name("New input".into());
        let mut entry: editable::InterfaceComponent =
            component.interface_component(&entry_id).unwrap().into();
        entry.set_position(editable::Position::new(20, 40));
        let port: Port = port.into();
        let entry: InterfaceComponent = entry.into();
        let wire = Connection::new(
            entry_id.clone(),
            port_id.clone(),
            child.id().clone(),
            port_id.clone(),
            ConnectionLine::new(vec![Position::new(40, 40)]),
        );
        let label = "model_history_paste_selection";
        assert_eq!(
            component.apply_edit(
                status.revision(),
                ComponentEdit::new(
                    label,
                    vec![
                        ComponentOperation::UpdatePort(port.clone()),
                        ComponentOperation::UpdateInterfaceComponent(entry.clone()),
                        ComponentOperation::AddComponent(child.clone()),
                        ComponentOperation::AddConnection(wire.clone()),
                    ],
                ),
            ),
            Ok(true)
        );
        let batch_history = clone.history();
        let after = component.snapshot();
        assert_eq!(batch_history.status().revision(), status.revision() + 1);
        assert_eq!(batch_history.undo().len(), 1);
        assert_eq!(batch_history.undo()[0].label_key(), label);
        assert_eq!(batch_history.undo()[0].target(), origin);
        assert_eq!(component.port(&port_id), Ok(port));
        assert_eq!(component.interface_component(&entry_id), Ok(entry));
        assert_eq!(component.component(child.id()), Ok(child));
        assert_eq!(component.connections(), vec![wire]);

        component.set_name("Later edit");
        let latest = component.history();
        assert_eq!(
            latest.undo()[0].label_key(),
            "component_history_edit_metadata"
        );
        assert_eq!(clone.undo_to(origin), Ok(true));
        assert_eq!(component.snapshot(), before);
        assert_eq!(
            clone.history().status().revision(),
            latest.status().revision() + 1
        );
        assert_eq!(clone.history().redo()[0].label_key(), label);
        assert_eq!(component.redo_to(batch_history.current()), Ok(true));
        assert_eq!(clone.snapshot(), after);
    }

    #[test]
    fn rejected_and_noop_component_batches_preserve_snapshot_and_history() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        component.set_name("Undone");
        assert!(component.undo());
        let (status, before) = component.snapshot_with_status();
        let history = component.history();
        let label = "model_history_paste_selection";
        let child = nested(&component, component_key!("child").into());
        let collision = nested(&component, component_key!("entry").into());
        let error = component
            .apply_edit(
                status.revision(),
                ComponentEdit::new(
                    label,
                    vec![
                        ComponentOperation::AddComponent(child.clone()),
                        ComponentOperation::AddComponent(collision),
                    ],
                ),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
        let error = component
            .apply_edit(
                history.current().creation_revision(),
                ComponentEdit::new(label, vec![ComponentOperation::AddComponent(child.clone())]),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "component_edit_stale_revision"
        );
        assert_eq!(
            component.apply_edit(
                status.revision(),
                ComponentEdit::new(
                    label,
                    vec![
                        ComponentOperation::AddComponent(child.clone()),
                        ComponentOperation::RemoveComponent(child.id().clone()),
                    ],
                ),
            ),
            Ok(false)
        );
        assert_eq!(component.snapshot(), before);
        assert_eq!(component.history(), history);
    }

    #[test]
    fn component_history_has_a_hundred_step_limit_and_noop_setters_preserve_redo() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        for edit in 1..=101 {
            component.set_name(format!("Edit {edit}"));
        }
        assert_eq!(component.status().undo_count(), crate::HISTORY_LIMIT);
        for _ in 0..crate::HISTORY_LIMIT {
            assert!(component.undo());
        }
        assert_eq!(component.name(), "Edit 1");
        let before = component.status();
        component.set_name(component.name());
        assert!(
            component
                .remove_component(&component_key!("missing").into())
                .is_err()
        );
        assert!(!component.undo());
        assert_eq!(component.status(), before);
        component.set_author("New branch");
        assert!(!component.redo());
    }

    #[test]
    fn component_forks_detach_all_editable_fields_and_rebind_only_root_provenance() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        source.set_name("Current source");
        source
            .add_component(nested(&source, component_key!("child").into()))
            .unwrap();
        source
            .add_connection(
                component_key!("entry").into(),
                port_key!("in").into(),
                component_key!("child").into(),
                port_key!("in").into(),
            )
            .unwrap();
        source.set_translations(Translations::new(
            "de".into(),
            std::collections::BTreeMap::new(),
        ));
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
        source.set_name("Undone name");
        assert!(source.undo());
        let (source_status, snapshot) = source.snapshot_with_status();
        let name = Utf8Path::new("copy.hxc");
        let fork = source.fork(name).unwrap();
        let expected = constant::Component::new(
            snapshot.metadata().clone(),
            ComponentSource::File {
                path: name.to_owned(),
            },
            snapshot.gui_metadata().clone(),
            snapshot.ports().to_vec(),
            snapshot.foreground_decorations().to_vec(),
            snapshot.background_decorations().to_vec(),
            snapshot.components().to_vec(),
            snapshot.interface_components().to_vec(),
            snapshot.connections().to_vec(),
            snapshot.translations().clone(),
            snapshot.parameter_definition().clone(),
            snapshot.variable_definition().clone(),
        );
        assert_eq!(fork.snapshot(), expected);
        assert_eq!(source.status(), source_status);
        assert_eq!(fork.status().revision(), 0);
        assert_eq!(fork.status().undo_count(), 0);
        assert_eq!(fork.status().redo_count(), 0);
        assert!(fork.status().is_dirty());
        assert!(!fork.undo());
        assert!(!fork.redo());
        assert_eq!(fork.file_path(), project.components_dir().join(name));
        assert!(!fork.file_path().exists());
        assert_eq!(fork.source_hash(), source.source_hash());
        assert_eq!(fork.source_interface_hash(), source.source_interface_hash());
        assert_eq!(
            fork.source_required_port_groups(),
            source.source_required_port_groups()
        );
        assert!(fork.name().ptr_eq(&source.name()));
        assert_eq!(
            fork.components().first().unwrap().source(),
            source.components().first().unwrap().source()
        );
        for shared in [
            Arc::ptr_eq(&source.data.history, &fork.data.history),
            Arc::ptr_eq(&source.data.metadata, &fork.data.metadata),
            Arc::ptr_eq(&source.data.gui_metadata, &fork.data.gui_metadata),
            Arc::ptr_eq(&source.data.ports, &fork.data.ports),
            Arc::ptr_eq(
                &source.data.foreground_decorations,
                &fork.data.foreground_decorations,
            ),
            Arc::ptr_eq(
                &source.data.background_decorations,
                &fork.data.background_decorations,
            ),
            Arc::ptr_eq(&source.data.components, &fork.data.components),
            Arc::ptr_eq(
                &source.data.interface_components,
                &fork.data.interface_components,
            ),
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
        let clone = fork.clone();
        clone.set_name("Fork only");
        assert_eq!(fork.name(), "Fork only");
        assert_eq!(source.name(), "Source only");
        assert!(clone.undo());
        assert_eq!(fork.name(), "Current source");
        let mut port: editable::Port = fork.port(&port_key!("in").into()).unwrap().into();
        port.set_display_name("Fork input".into());
        clone.update_port(port.into()).unwrap();
        assert_eq!(
            fork.port(&port_key!("in").into()).unwrap().display_name(),
            "Fork input"
        );
        assert_eq!(
            source.port(&port_key!("in").into()).unwrap().display_name(),
            "Input"
        );
        let instance = fork
            .instantiate(
                component_key!("copy").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            )
            .unwrap();
        assert_eq!(
            instance.source(),
            &ComponentSource::File {
                path: name.to_owned()
            }
        );
    }

    #[test]
    fn component_forks_save_to_their_own_destination_and_preserve_the_source_cache() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let bytes = fs::read(source.file_path()).unwrap();
        let cached_source = project
            .data()
            .file_cache()
            .read_component_file(
                project.working_directory(),
                Utf8Path::new("example.hxc"),
                None,
            )
            .unwrap();
        let name = Utf8Path::new("copy.hxc");
        let fork = source.fork(name).unwrap();
        let clone = fork.clone();
        clone.save().unwrap();
        assert_eq!(fork.status().revision(), 1);
        assert!(!fork.status().is_dirty());
        assert_eq!(fork.status().undo_count(), 0);
        let cached_copy = project
            .data()
            .file_cache()
            .read_component_file(project.working_directory(), name, None)
            .unwrap();
        fork.set_name("Saved copy");
        clone.save().unwrap();
        assert!(!fork.status().is_dirty());
        assert!(!cached_copy.is_current());
        assert!(cached_source.is_current());
        assert_eq!(fs::read(source.file_path()).unwrap(), bytes);
        assert_eq!(source.status().revision(), 0);
        assert!(!source.status().is_dirty());
        let reopened = Component::open(&project, name).unwrap();
        assert_eq!(reopened.snapshot(), fork.snapshot());
        assert_eq!(
            reopened.source(),
            &ComponentSource::File {
                path: name.to_owned()
            }
        );
        assert!(fork.undo());
        assert!(fork.status().is_dirty());
        assert_eq!(fork.name(), source.name());
    }

    #[test]
    fn unsaved_component_forks_keep_dirty_state_on_validation_or_destination_failures() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let original_gui = source.gui_metadata();
        source.set_gui_metadata(GuiMetadata::new(
            Dimension::new(1, 1),
            Icon::File("component.svg".into()),
        ));
        let fork = source.fork(Utf8Path::new("invalid.hxc")).unwrap();
        assert_eq!(fork.gui_metadata(), source.gui_metadata());
        let before = fork.status();
        assert!(fork.save().is_err());
        assert_eq!(fork.status(), before);
        assert!(!fork.file_path().exists());
        fork.set_gui_metadata(original_gui);
        fork.save().unwrap();
        assert!(!fork.status().is_dirty());
        assert_eq!(source.gui_metadata().dimensions(), Dimension::new(1, 1));

        let occupied = fork.fork(Utf8Path::new("occupied.hxc")).unwrap();
        fs::write(occupied.file_path(), COMPONENT).unwrap();
        let cached = project
            .data()
            .file_cache()
            .read_component_file(
                project.working_directory(),
                Utf8Path::new("occupied.hxc"),
                None,
            )
            .unwrap();
        occupied.set_name("Must not overwrite");
        let before = occupied.status();
        assert!(occupied.save().is_err());
        assert_eq!(occupied.status(), before);
        assert!(occupied.status().is_dirty());
        assert_eq!(fs::read_to_string(occupied.file_path()).unwrap(), COMPONENT);
        assert!(cached.is_current());
    }

    #[test]
    fn component_save_rejects_external_byte_changes_and_deletion() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxc");
        let component = Component::open(&project, name).unwrap();
        let independently_opened = Component::open(&project, name).unwrap();
        let source_hash = component.source_hash();
        component.set_name("Unsaved");
        let before = component.status();
        let bytes = fs::read(component.file_path()).unwrap();
        // A BOM does not change the parsed snapshot but is still an external edit.
        let edited = [b"\xef\xbb\xbf".as_slice(), &bytes].concat();
        fs::write(component.file_path(), &edited).unwrap();
        let errors = component.save().unwrap_err();
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_save_conflict"
        );
        assert_eq!(fs::read(component.file_path()).unwrap(), edited);

        // Even bytes that cannot be parsed are detected as a conflict.
        fs::write(component.file_path(), [0xff]).unwrap();
        let errors = component.save().unwrap_err();
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_save_conflict"
        );
        assert_eq!(fs::read(component.file_path()).unwrap(), [0xff]);
        fs::remove_file(component.file_path()).unwrap();
        let errors = component.save().unwrap_err();
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_save_conflict"
        );
        assert!(!component.file_path().exists());
        assert_eq!(component.status(), before);

        component.save_overwriting().unwrap();
        assert!(!component.status().is_dirty());
        component.set_name("Follow-up");
        component.save().unwrap();
        assert_eq!(component.source_hash(), source_hash);
        assert_eq!(Component::open(&project, name).unwrap().name(), "Follow-up");
        let errors = independently_opened.save().unwrap_err();
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_save_conflict"
        );
    }

    #[test]
    fn copied_components_check_destination_versions_after_intentional_replacement() {
        let source_directory = TestDirectory::new();
        let target_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let target_project = target_directory.project();
        let name = Utf8Path::new("example.hxc");
        let source = Component::open(&source_project, name).unwrap();
        source.set_name("Replacement");
        let copy = source.copy_to_project(&target_project, name).unwrap();
        copy.save().unwrap();
        assert_eq!(
            Component::open(&target_project, name).unwrap().name(),
            "Replacement"
        );

        let other = Component::open(&target_project, name).unwrap();
        other.set_name("Newer");
        other.save().unwrap();
        copy.set_name("Stale");
        let errors = copy.save().unwrap_err();
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_save_conflict"
        );
        assert_eq!(
            Component::open(&target_project, name).unwrap().name(),
            "Newer"
        );
    }

    #[test]
    fn component_forks_reject_invalid_or_identical_destinations_without_side_effects() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        let before = source.status();
        for (name, key) in [
            ("example.hxc", "design_fork_same_destination"),
            ("../copy.hxc", "files_invalid_file_name"),
            ("nested/copy.hxc", "files_invalid_file_name"),
            ("copy.hxm", "files_invalid_file_name"),
        ] {
            let error = source.fork(Utf8Path::new(name)).unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
        }
        assert_eq!(source.status(), before);
        assert_eq!(fs::read_dir(project.components_dir()).unwrap().count(), 1);
    }

    #[test]
    fn cross_project_definition_copies_use_target_strings_and_replace_without_merging() {
        let source_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let source = Component::open(&source_project, Utf8Path::new("example.hxc")).unwrap();
        source.set_name("Source definition");
        source
            .add_component(nested(&source, component_key!("source_child").into()))
            .unwrap();
        let mut input: editable::Port = source.port(&port_key!("in").into()).unwrap().into();
        input.set_display_name("Copied input".into());
        source.update_port(input.into()).unwrap();
        let source_snapshot = source.snapshot();
        let source_status = source.status();
        let source_bytes = fs::read(source.file_path()).unwrap();
        let target_directory = TestDirectory::new();
        let target_project =
            Project::create(target_directory.path.clone(), "target-project").unwrap();
        let name = Utf8Path::new("copied.hxc");
        let old_target = Component::create(
            &target_project,
            name,
            Metadata::new(
                "Old target".into(),
                "".into(),
                "".into(),
                MinimumVersion::new(0, 1),
            ),
            source.gui_metadata(),
        )
        .unwrap();
        old_target.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    ParameterKey::new("p_target_only".into()).unwrap(),
                    StringDefinition::new("Old parameter"),
                )
                .finish(),
        );
        old_target.save().unwrap();
        let old_bytes = fs::read(old_target.file_path()).unwrap();
        let cached_target = target_project
            .data()
            .file_cache()
            .read_component_file(target_project.working_directory(), name, None)
            .unwrap();
        let target_name = target_project
            .shared_string_store()
            .get("Source definition".to_owned());
        let target_input = target_project
            .shared_string_store()
            .get("Copied input".to_owned());
        let copy = source.copy_to_project(&target_project, name).unwrap();
        assert_eq!(copy.status().revision(), 0);
        assert_eq!(copy.status().undo_count(), 0);
        assert_eq!(copy.status().redo_count(), 0);
        assert!(copy.status().is_dirty());
        assert!(copy.name().ptr_eq(&target_name));
        assert!(!source.name().ptr_eq(&target_name));
        assert!(
            copy.port(&port_key!("in").into())
                .unwrap()
                .display_name()
                .ptr_eq(&target_input)
        );
        assert_eq!(
            copy.source(),
            &ComponentSource::File {
                path: name.to_owned()
            }
        );
        assert_eq!(copy.components(), source_snapshot.components());
        assert_eq!(copy.ports(), source_snapshot.ports());
        assert_eq!(
            copy.interface_components(),
            source_snapshot.interface_components()
        );
        assert_eq!(copy.gui_metadata(), *source_snapshot.gui_metadata());
        assert_eq!(fs::read(copy.file_path()).unwrap(), old_bytes);
        assert!(cached_target.is_current());
        let instance = copy
            .instantiate(
                component_key!("instance").into(),
                Position::new(100, 100),
                Rotation::Degrees0,
            )
            .unwrap();
        assert_eq!(
            instance.source(),
            &ComponentSource::File {
                path: name.to_owned()
            }
        );
        copy.save().unwrap();
        assert!(!copy.status().is_dirty());
        assert!(!cached_target.is_current());
        let reopened = Component::open(&target_project, name).unwrap();
        assert_eq!(reopened.snapshot(), copy.snapshot());
        assert_eq!(reopened.parameter_definition().count(), 0);
        assert_eq!(fs::read(source.file_path()).unwrap(), source_bytes);
        assert_eq!(source.snapshot(), source_snapshot);
        assert_eq!(source.status(), source_status);
        assert!(!target_project.components_dir().join("child.hxc").exists());
        assert!(!target_project.data_dir().exists());
        copy.set_name("Copy only");
        assert_eq!(source.name(), "Source definition");
        assert!(copy.undo());
        assert!(!copy.status().is_dirty());
        assert_eq!(target_project.name(), "target-project");
    }

    #[test]
    fn raw_definition_copies_preserve_invalid_current_data_without_touching_disk() {
        let source_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let source = Component::open(&source_project, Utf8Path::new("example.hxc")).unwrap();
        source.set_gui_metadata(GuiMetadata::new(
            Dimension::new(1, 1),
            Icon::File("component.svg".into()),
        ));
        fs::remove_file(source.file_path()).unwrap();
        let target_directory = TestDirectory::new();
        let target_project =
            Project::create(target_directory.path.clone(), "target-project").unwrap();
        assert!(
            source
                .copy_to_project(&target_project, Utf8Path::new("../bad.hxc"))
                .is_err()
        );
        let copy = source
            .copy_to_project(&target_project, Utf8Path::new("example.hxc"))
            .unwrap();
        assert_eq!(copy.gui_metadata(), source.gui_metadata());
        assert_eq!(copy.ports(), source.ports());
        assert!(!target_project.components_dir().exists());
        let before = copy.status();
        assert!(copy.save().is_err());
        assert_eq!(copy.status(), before);
        assert!(!copy.file_path().exists());
        assert!(!source.file_path().exists());
    }

    #[test]
    fn verify_combines_file_and_expression_diagnostics_without_editing() {
        use hrafnix_datastore::definition::NumberDefinition;
        use hrafnix_keys::{parameter_key, variable_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let component = Component::open(&project, Utf8Path::new("example.hxc")).unwrap();
        component.set_gui_metadata(GuiMetadata::new(
            Dimension::new(1, 1),
            Icon::File("example.svg".into()),
        ));
        component.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_input"),
                    NumberDefinition::new_with_default("Input", "2.0"),
                )
                .finish(),
        );
        component.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_output"),
                    NumberDefinition::new_with_default("Output", "p_input / 0.0"),
                )
                .finish(),
        );
        let status = component.status();
        let bytes = fs::read(component.file_path()).unwrap();

        let diagnostics = component.verify().unwrap_err();
        assert!(diagnostics.iter().any(|message| {
            message.translate_data().message_key() == "files_component_dimensions_too_small"
        }));
        assert!(
            diagnostics.iter().any(|message| {
                message.translate_data().message_key()
                    == "expression_engine_evaluation_division_by_zero"
            }),
            "{diagnostics:?}"
        );
        assert_eq!(component.status(), status);
        assert_eq!(fs::read(component.file_path()).unwrap(), bytes);
    }
}
