use crate::common;
use crate::component::ComponentEditError;
use crate::edit::{self, DocumentEdit, DocumentFields};
use crate::instance_edit::{instantiate_builtin, set_parameters};
use crate::instance_refresh::{commit_refresh, connection_removals, refreshed_instance};
use crate::project::{Project, ProjectData};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::editable::ItemEditable;
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_domain::constant;
use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, ConnectionEndpoint, ConnectionLine,
    ForegroundDecoration, Metadata, Position, Rotation, Translations,
};
use hrafnix_domain::editable;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_files::data::model::ModelFile;
use hrafnix_files::formats::model::{model_file_exists, validate_file_name};
use hrafnix_keys::{BuiltinComponentKey, ComponentKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_model_settings::reconcile_model_global_settings;
use hrafnix_shareable_string::{ShareableString, SharedStringStore, SharedStringTranslationMap};
use hrafnix_validation::file_level_validation::{FileValidationMode, validate_model_snapshot};
use parking_lot::{Mutex, RwLock};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Shared constant model snapshots with an independent lock for each state field.
#[derive(Debug, Clone)]
pub(crate) struct ModelData {
    /// Serializes mutations, coherent snapshots, and saves across clones.
    mutation_lock: Arc<Mutex<()>>,
    /// Validated local filename used for persistence.
    file_name: Arc<Utf8PathBuf>,
    /// Shared project resources.
    project_data: ProjectData,
    /// Absolute path of the model file.
    file_path: Arc<Utf8PathBuf>,
    /// Hash of the last loaded, saved, or initial snapshot.
    source_hash: Arc<RwLock<[u8; 32]>>,
    /// Editable snapshot at the last successful load or save, if any.
    saved_snapshot: Arc<RwLock<Option<Arc<constant::Model>>>>,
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
    /// Ordered declarative boolean constraints.
    constraint_definition: Arc<RwLock<ConstraintObjectDefinition>>,
}

impl ModelData {
    /// Initializes editable state from a file snapshot at a validated filename.
    fn from_file(
        project_data: ProjectData,
        file_name: &Utf8Path,
        file: &ModelFile,
        in_memory: bool,
    ) -> Self {
        Self {
            mutation_lock: Arc::new(Mutex::new(())),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.models_dir().join(file_name)),
            source_hash: Arc::new(RwLock::new(file.file_hash())),
            saved_snapshot: Arc::new(RwLock::new((!in_memory).then(|| Arc::new(file.into())))),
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
            constraint_definition: Arc::new(RwLock::new(file.constraint_definition().clone())),
            project_data,
        }
    }

    /// Copies coherent document state into fresh locks while sharing project resources.
    fn fork(&self) -> Self {
        let _mutation = self.mutation_lock.lock();
        Self {
            mutation_lock: Arc::new(Mutex::new(())),
            file_name: Arc::clone(&self.file_name),
            project_data: self.project_data.clone(),
            file_path: Arc::clone(&self.file_path),
            source_hash: Arc::new(RwLock::new(self.source_hash())),
            saved_snapshot: Arc::new(RwLock::new(self.saved_snapshot.read().clone())),
            metadata: Arc::new(RwLock::new(self.metadata())),
            foreground_decorations: Arc::new(RwLock::new(self.foreground_decorations())),
            background_decorations: Arc::new(RwLock::new(self.background_decorations())),
            global_settings: Arc::new(RwLock::new(self.global_settings())),
            components: Arc::new(RwLock::new(self.components())),
            connections: Arc::new(RwLock::new(self.connections())),
            translations: Arc::new(RwLock::new(self.translations())),
            parameter_definition: Arc::new(RwLock::new(self.parameter_definition())),
            variable_definition: Arc::new(RwLock::new(self.variable_definition())),
            constraint_definition: Arc::new(RwLock::new(self.constraint_definition())),
        }
    }

    /// Copies coherent editing state into fresh locks owned by the destination project.
    fn copy_to_project(
        &self,
        project_data: ProjectData,
        file_name: &Utf8Path,
    ) -> Result<Self, Message> {
        validate_file_name(file_name)?;
        let (mut snapshot, source_hash) = {
            let _mutation = self.mutation_lock.lock();
            (self.snapshot_locked(), self.source_hash())
        };
        snapshot.launder(project_data.shared_string_store());
        Ok(Self {
            mutation_lock: Arc::new(Mutex::new(())),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.models_dir().join(file_name)),
            source_hash: Arc::new(RwLock::new(source_hash)),
            saved_snapshot: Arc::new(RwLock::new(None)),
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
            constraint_definition: Arc::new(RwLock::new(snapshot.constraint_definition().clone())),
            project_data,
        })
    }

    /// Returns the validated local filename under `models/`.
    #[must_use]
    pub(crate) fn file_name(&self) -> &Utf8Path {
        self.file_name.as_path()
    }

    /// Returns the absolute document destination.
    #[must_use]
    pub(crate) fn file_path(&self) -> &Utf8Path {
        self.file_path.as_path()
    }

    /// Returns the last loaded, saved, or initial snapshot's hash.
    #[must_use]
    pub(crate) fn source_hash(&self) -> [u8; 32] {
        *self.source_hash.read()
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
        let _mutation = self.mutation_lock.lock();
        *self.metadata.write() = metadata;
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
        let _mutation = self.mutation_lock.lock();
        common::update_metadata(
            &mut self.metadata.write(),
            self.shared_string_store(),
            update,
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
        let index = common::decoration_index(
            &decorations,
            id,
            "design_model_foreground_decoration_not_found",
        )?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "design_model_foreground_decoration_not_found")
        })
    }

    /// Inserts one foreground decoration without colliding with any document object ID.
    pub(crate) fn add_foreground_decoration(
        &self,
        mut decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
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
    }

    /// Replaces only the foreground decoration matching the snapshot's ID.
    pub(crate) fn update_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        common::update_decoration(
            &mut self.foreground_decorations.write(),
            decoration,
            self.shared_string_store(),
            "design_model_foreground_decoration_not_found",
        )
    }

    /// Renames a foreground decoration ID without colliding with any document object ID.
    pub(crate) fn rename_foreground_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        let _mutation = self.mutation_lock.lock();
        let mut foreground = self.foreground_decorations.write();
        let background = self.background_decorations.read();
        let components = self.components.read();
        let index = common::decoration_index(
            &foreground,
            id,
            "design_model_foreground_decoration_not_found",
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
            common::decoration_not_found(id, "design_model_foreground_decoration_not_found")
        })?;
        let new_id = self.shared_string_store().launder(&new_id);
        *existing = common::DecorationItem::with_id(existing, new_id);
        Ok(())
    }

    /// Removes and returns one foreground decoration by its unique ID.
    pub(crate) fn remove_foreground_decoration(
        &self,
        id: &str,
    ) -> Result<ForegroundDecoration, Message> {
        let _mutation = self.mutation_lock.lock();
        common::remove_decoration(
            &mut self.foreground_decorations.write(),
            id,
            "design_model_foreground_decoration_not_found",
        )
    }

    /// Replaces foreground decorations with constant snapshots.
    pub(crate) fn set_foreground_decorations(&self, mut decorations: Vec<ForegroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        let _mutation = self.mutation_lock.lock();
        *self.foreground_decorations.write() = decorations;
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
        let index = common::decoration_index(
            &decorations,
            id,
            "design_model_background_decoration_not_found",
        )?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "design_model_background_decoration_not_found")
        })
    }

    /// Inserts one background decoration without colliding with any document object ID.
    pub(crate) fn add_background_decoration(
        &self,
        mut decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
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
    }

    /// Replaces only the background decoration matching the snapshot's ID.
    pub(crate) fn update_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        common::update_decoration(
            &mut self.background_decorations.write(),
            decoration,
            self.shared_string_store(),
            "design_model_background_decoration_not_found",
        )
    }

    /// Renames a background decoration ID without colliding with any document object ID.
    pub(crate) fn rename_background_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        let _mutation = self.mutation_lock.lock();
        let foreground = self.foreground_decorations.read();
        let mut background = self.background_decorations.write();
        let components = self.components.read();
        let index = common::decoration_index(
            &background,
            id,
            "design_model_background_decoration_not_found",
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
            common::decoration_not_found(id, "design_model_background_decoration_not_found")
        })?;
        let new_id = self.shared_string_store().launder(&new_id);
        *existing = common::DecorationItem::with_id(existing, new_id);
        Ok(())
    }

    /// Removes and returns one background decoration by its unique ID.
    pub(crate) fn remove_background_decoration(
        &self,
        id: &str,
    ) -> Result<BackgroundDecoration, Message> {
        let _mutation = self.mutation_lock.lock();
        common::remove_decoration(
            &mut self.background_decorations.write(),
            id,
            "design_model_background_decoration_not_found",
        )
    }

    /// Replaces background decorations with constant snapshots.
    pub(crate) fn set_background_decorations(&self, mut decorations: Vec<BackgroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        let _mutation = self.mutation_lock.lock();
        *self.background_decorations.write() = decorations;
    }

    /// Returns a detached frozen global settings snapshot.
    #[must_use]
    pub(crate) fn global_settings(&self) -> GlobalObjectFrozen {
        self.global_settings.read().clone()
    }

    /// Replaces the frozen global settings values reconciled onto Hrafnix's canonical schema.
    pub(crate) fn set_global_settings(&self, settings: &GlobalObjectFrozen) {
        let mut settings = reconcile_model_global_settings(settings);
        settings.launder(self.shared_string_store());
        let _mutation = self.mutation_lock.lock();
        *self.global_settings.write() = settings;
    }

    /// Merges compatible frozen global edits while preserving current definitions.
    ///
    /// Thaw a copy with [`GlobalObjectFrozen::thaw`], edit and freeze it, then
    /// pass it here. Uses [`GlobalObjectFrozen::merge_from`].
    pub(crate) fn merge_global_settings(&self, settings: &GlobalObjectFrozen) {
        let _mutation = self.mutation_lock.lock();
        let mut value = self.global_settings.write();
        value.merge_from(settings);
        value.launder(self.shared_string_store());
    }

    /// Applies only settings changed since `baseline`, rejecting conflicting edits atomically.
    fn commit_global_settings_edit(
        &self,
        baseline: &GlobalObjectFrozen,
        edited: &GlobalObjectFrozen,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let mut current = self.global_settings.write();
        let mut staged = None;
        for (key, proposed) in edited.iter() {
            let original = baseline.get(key.as_str());
            let latest = current.get(key.as_str());
            if original == Some(proposed) || latest == Some(proposed) {
                continue;
            }
            if latest != original {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Datastore,
                    "design_model_global_setting_edit_conflict",
                )
                .with_param("key", key.as_str())
                .with_item_path(Path::new("global_settings").with_segment(key.as_str()))
                .build());
            }
            staged
                .get_or_insert_with(|| current.thaw())
                .edit_item(key.as_str(), |item| {
                    *item = ItemEditable::new_from_frozen(proposed);
                    Ok(())
                })?;
        }
        if let Some(staged) = staged {
            let mut committed = staged.freeze();
            committed.launder(self.shared_string_store());
            *current = committed;
        }
        Ok(())
    }

    /// Checks and applies a detached edit under the document mutation lock.
    fn commit_edit(&self, edit: DocumentEdit) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let store = self.shared_string_store();
        DocumentFields {
            constraints: &self.constraint_definition,
            translations: &self.translations,
            foreground: &self.foreground_decorations,
            background: &self.background_decorations,
            missing_foreground: "design_model_foreground_decoration_not_found",
            missing_background: "design_model_background_decoration_not_found",
            store,
        }
        .commit(
            edit,
            |edit| {
                edit::commit_instance(&mut self.components.write(), edit, store, |values, id| {
                    common::component_index(values, id, "design_model_component_not_found")
                })
            },
            |edit| {
                edit::commit_connection(&mut self.connections.write(), edit, store, |wire| {
                    self.validate_connection_endpoints(
                        wire.source_endpoint(),
                        wire.destination_endpoint(),
                    )
                })
            },
        )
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
        let index = common::component_index(&components, id, "design_model_component_not_found")?;
        components
            .get(index)
            .cloned()
            .ok_or_else(|| common::component_not_found(id, "design_model_component_not_found"))
    }

    /// Replaces only the component matching the snapshot's ID and removes its
    /// connections whose port no longer exists.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the ID is missing or ambiguous, without modifying state.
    pub(crate) fn update_component(&self, component: ComponentInstance) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let mut components = self.components.write();
        let mut connections = self.connections.write();
        let index = self.replace_instance(&mut components, component)?;
        if let Some(updated) = components.get(index) {
            common::remove_dangling_connections(&mut connections, updated);
        }
        Ok(())
    }

    /// Edits only the identified instance's parameters under the document mutation lock.
    fn set_component_parameters(
        &self,
        id: &ComponentKey,
        parameters: BTreeMap<String, String>,
    ) -> Result<(), ComponentEditError> {
        let _mutation = self.mutation_lock.lock();
        let mut components = self.components.write();
        let index = common::component_index(&components, id, "design_model_component_not_found")?;
        let instance = components
            .get_mut(index)
            .ok_or_else(|| common::component_not_found(id, "design_model_component_not_found"))?;
        set_parameters(instance, parameters, self.shared_string_store())
    }

    /// Refreshes an instance from its local file or registered built-in under the mutation lock.
    fn refresh_instance(&self, id: &ComponentKey) -> Result<Vec<Connection>, Message> {
        let _mutation = self.mutation_lock.lock();
        let missing = || common::component_not_found(id, "design_model_component_not_found");
        let (index, current) = {
            let instances = self.components.read();
            let index =
                common::component_index(&instances, id, "design_model_component_not_found")?;
            let current = instances.get(index).cloned().ok_or_else(missing)?;
            (index, current)
        };
        let replacement = refreshed_instance(self.project_data.working_directory(), &current)?;
        let mut instances = self.components.write();
        let mut connections = self.connections.write();
        let removals =
            connection_removals(&instances, &[], &[], &connections, &current, &replacement);
        let current = instances.get_mut(index).ok_or_else(missing)?;
        Ok(commit_refresh(
            current,
            &mut connections,
            removals,
            replacement,
            self.shared_string_store(),
        ))
    }

    /// Replaces a uniquely identified component and returns its index.
    fn replace_instance(
        &self,
        components: &mut [ComponentInstance],
        mut component: ComponentInstance,
    ) -> Result<usize, Message> {
        let index = common::component_index(
            components,
            component.id(),
            "design_model_component_not_found",
        )?;
        let existing = components.get_mut(index).ok_or_else(|| {
            common::component_not_found(component.id(), "design_model_component_not_found")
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
        let _mutation = self.mutation_lock.lock();
        *self.components.write() = components;
    }

    /// Returns detached connection snapshots.
    #[must_use]
    pub(crate) fn connections(&self) -> Vec<Connection> {
        self.connections.read().clone()
    }

    /// Returns the first connection matching the directed endpoints.
    pub(crate) fn connection(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<Connection, Message> {
        let connections = self.connections.read();
        let index = common::first_connection_index(
            &connections,
            source,
            destination,
            "design_model_connection_not_found",
        )?;
        connections.get(index).cloned().ok_or_else(|| {
            common::connection_endpoint_error(
                source,
                destination,
                "design_model_connection_not_found",
            )
        })
    }

    /// Appends an interned connection after atomically checking duplicate endpoints.
    ///
    /// # Errors
    ///
    /// Returns a localized error for missing or ambiguous endpoints, or a duplicate
    /// pair. Does not modify state on error.
    pub(crate) fn add_connection(
        &self,
        source: ConnectionEndpoint,
        destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        self.validate_connection_endpoints(&source, &destination)?;
        let connection =
            Connection::from_endpoints(source, destination, ConnectionLine::new(Vec::new()));
        common::add_connection(
            &mut self.connections.write(),
            connection,
            self.shared_string_store(),
        )
    }

    /// Resolves both endpoints while the caller holds the model's mutation lock.
    fn validate_connection_endpoints(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<(), Message> {
        let components = self.components.read();
        for endpoint in [source, destination] {
            common::validate_connection_endpoint(
                &components,
                &[],
                &[],
                endpoint.component(),
                endpoint.port(),
                "design_model_component_not_found",
            )?;
        }
        Ok(())
    }

    /// Validates and reconnects a wire under a single mutation lock.
    fn set_connection_endpoints(
        &self,
        original_source: &ConnectionEndpoint,
        original_destination: &ConnectionEndpoint,
        new_source: ConnectionEndpoint,
        new_destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        self.validate_connection_endpoints(&new_source, &new_destination)?;
        common::set_connection_endpoints(
            &mut self.connections.write(),
            original_source,
            original_destination,
            new_source,
            new_destination,
            "design_model_connection_not_found",
            self.shared_string_store(),
        )
    }

    /// Updates a route while holding the model's mutation lock.
    fn set_connection_midpoints(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
        midpoints: Vec<constant::Position>,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let mut connections = self.connections.write();
        let connection = connections
            .iter_mut()
            .find(|connection| common::connection_matches(connection, source, destination))
            .ok_or_else(|| {
                common::connection_endpoint_error(
                    source,
                    destination,
                    "design_model_connection_not_found",
                )
            })?;
        *connection = Connection::from_endpoints(
            connection.source_endpoint().clone(),
            connection.destination_endpoint().clone(),
            ConnectionLine::new(midpoints),
        );
        Ok(())
    }

    /// Replaces a wire's endpoints and route atomically under the model's mutation lock.
    fn update_connection(
        &self,
        original_source: &ConnectionEndpoint,
        original_destination: &ConnectionEndpoint,
        connection: Connection,
    ) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        if (original_source, original_destination)
            != (
                connection.source_endpoint(),
                connection.destination_endpoint(),
            )
        {
            self.validate_connection_endpoints(
                connection.source_endpoint(),
                connection.destination_endpoint(),
            )?;
        }
        common::update_connection(
            &mut self.connections.write(),
            original_source,
            original_destination,
            connection,
            "design_model_connection_not_found",
            self.shared_string_store(),
        )
    }

    /// Removes and returns only the first connection matching the directed endpoints.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists, without modifying state.
    pub(crate) fn remove_connection(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<Connection, Message> {
        let _mutation = self.mutation_lock.lock();
        common::remove_connection(
            &mut self.connections.write(),
            source,
            destination,
            "design_model_connection_not_found",
        )
    }

    /// Replaces connections with constant snapshots.
    pub(crate) fn set_connections(&self, mut connections: Vec<Connection>) {
        for connection in &mut connections {
            connection.launder(self.shared_string_store());
        }
        let _mutation = self.mutation_lock.lock();
        *self.connections.write() = connections;
    }

    /// Returns a detached translations snapshot.
    #[must_use]
    pub(crate) fn translations(&self) -> Translations {
        self.translations.read().clone()
    }

    /// Replaces translations with a constant snapshot.
    pub(crate) fn set_translations(&self, mut translations: Translations) {
        translations.launder(self.shared_string_store());
        let _mutation = self.mutation_lock.lock();
        *self.translations.write() = translations;
    }

    /// Returns a detached parameter definition snapshot.
    #[must_use]
    pub(crate) fn parameter_definition(&self) -> ParameterObjectDefinition {
        self.parameter_definition.read().clone()
    }

    /// Replaces parameter definitions with a definition snapshot.
    pub(crate) fn set_parameter_definition(&self, mut definition: ParameterObjectDefinition) {
        definition.launder(self.shared_string_store());
        let _mutation = self.mutation_lock.lock();
        *self.parameter_definition.write() = definition;
    }

    /// Returns a detached variable definition snapshot.
    #[must_use]
    pub(crate) fn variable_definition(&self) -> VariableObjectDefinition {
        self.variable_definition.read().clone()
    }

    /// Replaces variable definitions with a definition snapshot.
    pub(crate) fn set_variable_definition(&self, mut definition: VariableObjectDefinition) {
        definition.launder(self.shared_string_store());
        let _mutation = self.mutation_lock.lock();
        *self.variable_definition.write() = definition;
    }

    /// Returns a detached constraint definition snapshot.
    #[must_use]
    pub(crate) fn constraint_definition(&self) -> ConstraintObjectDefinition {
        self.constraint_definition.read().clone()
    }

    /// Replaces declarative constraint definitions with an interned snapshot.
    pub(crate) fn set_constraint_definition(&self, mut definition: ConstraintObjectDefinition) {
        definition.launder(self.shared_string_store());
        let _mutation = self.mutation_lock.lock();
        *self.constraint_definition.write() = definition;
    }

    /// Returns a coherent snapshot of the current editing state.
    pub(crate) fn snapshot(&self) -> constant::Model {
        let _mutation = self.mutation_lock.lock();
        self.snapshot_locked()
    }

    /// Whether this editing state has no loaded or saved baseline.
    fn is_in_memory(&self) -> bool {
        self.saved_snapshot.read().is_none()
    }

    /// Compares the current editing state with its saved baseline.
    fn is_dirty(&self) -> bool {
        let _mutation = self.mutation_lock.lock();
        self.saved_snapshot
            .read()
            .as_deref()
            .is_none_or(|saved| *saved != self.snapshot_locked())
    }

    /// Applies a complete snapshot to every editable field; callers hold the mutation lock.
    fn apply_snapshot(&self, snapshot: &constant::Model) {
        *self.metadata.write() = snapshot.metadata().clone();
        *self.foreground_decorations.write() = snapshot.foreground_decorations().to_vec();
        *self.background_decorations.write() = snapshot.background_decorations().to_vec();
        *self.global_settings.write() = snapshot.global_settings().clone();
        *self.components.write() = snapshot.components().to_vec();
        *self.connections.write() = snapshot.connections().to_vec();
        *self.translations.write() = snapshot.translations().clone();
        *self.parameter_definition.write() = snapshot.parameter_definition().clone();
        *self.variable_definition.write() = snapshot.variable_definition().clone();
        *self.constraint_definition.write() = snapshot.constraint_definition().clone();
    }

    /// Restores the saved fields under the document mutation lock.
    fn revert_to_last_save(&self) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let baseline = self.saved_snapshot.read();
        let saved = baseline.as_deref().ok_or_else(|| {
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "design_model_no_saved_snapshot",
            )
            .build()
        })?;
        self.apply_snapshot(saved);
        Ok(())
    }

    /// Replaces all editable fields from a constant snapshot, interning its strings.
    fn restore_snapshot(&self, snapshot: &constant::Model) {
        let mut snapshot = snapshot.clone();
        snapshot.launder(self.shared_string_store());
        let _mutation = self.mutation_lock.lock();
        self.apply_snapshot(&snapshot);
    }

    /// Re-reads the model file from disk, refreshing the cache and saved baseline.
    fn reload(&self) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let root = self.project_data.working_directory();
        self.project_data
            .file_cache()
            .invalidate_model(root, &self.file_name);
        let cached = self
            .project_data
            .file_cache()
            .read_model_file(root, &self.file_name)?;
        let snapshot: constant::Model = cached.file().into();
        self.apply_snapshot(&snapshot);
        *self.source_hash.write() = cached.file().file_hash();
        *self.saved_snapshot.write() = Some(Arc::new(snapshot));
        Ok(())
    }

    /// Returns all current values; callers must hold the mutation lock.
    fn snapshot_locked(&self) -> constant::Model {
        constant::Model::new(
            self.metadata(),
            self.foreground_decorations(),
            self.background_decorations(),
            &self.global_settings(),
            self.components(),
            self.connections(),
            self.translations(),
            self.parameter_definition(),
            self.variable_definition(),
            self.constraint_definition(),
        )
    }

    /// Writes a snapshot to the model's current destination.
    pub(crate) fn save(&self) -> Result<(), MessageCollector> {
        self.write_to(&self.file_name)
    }

    /// Writes a snapshot under the given local filename and adopts it on success.
    fn save_as(&mut self, file_name: &Utf8Path) -> Result<(), MessageCollector> {
        validate_file_name(file_name)?;
        let mut fork = self.fork();
        fork.write_to(file_name)?;
        fork.file_path = Arc::new(fork.project_data.models_dir().join(file_name));
        fork.file_name = Arc::new(file_name.to_owned());
        *self = fork;
        Ok(())
    }

    /// Saves exactly one coherent editing state through the project's write-through cache.
    fn write_to(&self, file_name: &Utf8Path) -> Result<(), MessageCollector> {
        let _mutation = self.mutation_lock.lock();
        let snapshot = self.snapshot_locked();
        let file = ModelFile::from(&snapshot);
        let models_dir = self.project_data.models_dir();
        if !models_dir.exists() {
            file.validate_for_write().map_err(|errors| {
                errors.with_file_path(&Path::new(models_dir.join(file_name).as_str()))
            })?;
            std::fs::create_dir_all(&models_dir).map_err(|error| {
                MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "files_io_error")
                    .with_params([("path".into(), models_dir.as_str().into())].into())
                    .with_extra_detail(Some(error.to_string().into()))
                    .build()
            })?;
        }
        let file_hash = file.file_hash();
        self.project_data.file_cache().write_model_file(
            file,
            self.project_data.working_directory(),
            file_name,
        )?;
        *self.source_hash.write() = file_hash;
        *self.saved_snapshot.write() = Some(Arc::new(snapshot));
        Ok(())
    }

    /// Inserts one instance without implicitly replacing an existing identifier.
    pub(crate) fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        let _mutation = self.mutation_lock.lock();
        let foreground = self.foreground_decorations.read();
        let background = self.background_decorations.read();
        self.insert_instance(
            &foreground,
            &background,
            &mut self.components.write(),
            component,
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
        let _mutation = self.mutation_lock.lock();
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
        let index = common::component_index(components, id, "design_model_component_not_found")?;
        if id == &new_id {
            return Ok(());
        }
        common::ensure_component_id_available(foreground, background, components, &[], &new_id)?;
        let instance = components
            .get_mut(index)
            .ok_or_else(|| common::component_not_found(id, "design_model_component_not_found"))?;
        new_id.launder(self.shared_string_store());
        let mut component: editable::ComponentInstance = instance.clone().into();
        component.set_id(new_id.clone());
        *instance = component.into();
        common::rename_connection_node(connections, id, &new_id);
        Ok(())
    }

    /// Removes an instance and all its incident connections atomically.
    pub(crate) fn remove_component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        let _mutation = self.mutation_lock.lock();
        let mut components = self.components.write();
        let index = common::component_index(&components, id, "design_model_component_not_found")?;
        let mut connections = self.connections.write();
        let removed = components.remove(index);
        Self::remove_incident_connections(&mut connections, id);
        Ok(removed)
    }

    /// Removes all incoming and outgoing connections of an instance.
    fn remove_incident_connections(connections: &mut Vec<Connection>, id: &ComponentKey) {
        connections
            .retain(|wire| wire.source_component() != id && wire.destination_component() != id);
    }
}

/// Top-level interface to an open simulation model and its shared resources.
///
/// Clones share edits.
/// Fields have independent read locks; commands and coherent snapshots are serialized.
/// Separate getter calls are not a transaction; use [`Self::snapshot`]
/// for a coherent frontend view. No lock guards escape this interface.
/// Use [`Self::fork`] instead of cloning for independent editing state.
///
/// Loading checks filenames and schema but does not run full semantic or canvas
/// validation, so invalid documents can be opened and repaired. Bulk `set_*` methods
/// publish snapshots without validating the document or repairing related fields.
/// Single-item commands check their documented preconditions, not the entire document.
/// Use [`Self::validate`] with [`FileValidationMode::Structure`] to check the document
/// structure. [`Self::save`] rejects write-scope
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
    /// Copies coherent state into an independently editable handle without accessing disk.
    ///
    /// The fork retains the current path until saved elsewhere with [`Self::save_as`].
    /// Its original source hash is unchanged.
    #[must_use]
    pub fn fork(&self) -> Self {
        Self {
            data: self.data.fork(),
        }
    }

    /// Copies current model state into an independent handle owned by `project`.
    ///
    /// Does not inspect, merge, or write any destination file. The copy uses the
    /// target project's string store and retains the original source hash.
    /// [`Self::save`] creates or replaces the destination file. Component references
    /// and expressions are unchanged; dependencies, assets, and other files are not copied.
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

    /// Returns a coherent immutable snapshot of the current editing state.
    #[must_use]
    pub fn snapshot(&self) -> constant::Model {
        self.data.snapshot()
    }

    /// Runs the selected validation checks on one snapshot without touching disk.
    ///
    /// Expression checks evaluate parameter and variable defaults, model global settings,
    /// declarative constraints, and immediate instances' parameter expressions, variables, and
    /// constraints in that order. If a stage fails, dependent stages are skipped. Referenced
    /// component sources are not loaded.
    ///
    /// Returns the collected diagnostics for the selected mode, attributed to this model's file.
    #[must_use]
    pub fn validate(&self, mode: FileValidationMode) -> MessageCollector {
        validate_model_snapshot(&self.snapshot(), mode)
            .with_file_path(&Path::new(self.file_path().as_str()))
    }

    /// Checks saved local definitions and registered built-ins against immediate instances.
    ///
    /// Reads local definitions directly from disk. Does not refresh instances or recurse.
    ///
    /// # Errors
    ///
    /// Reports missing or unreadable definitions, stale interfaces, and unresolved external
    /// sources, attributed to this model's file.
    pub fn check_component_sources(&self) -> Result<(), MessageCollector> {
        crate::source_checks::check_component_sources(
            self.data.project_data.working_directory(),
            &self.components(),
        )
        .map_err(|errors| errors.with_file_path(&Path::new(self.file_path().as_str())))
    }

    /// Atomically writes current state to the model's path and refreshes the project's cache.
    ///
    /// Creates `models/` if necessary and replaces any existing file without
    /// checking for external changes. Rejects write-scope semantic and canvas errors.
    /// Unsatisfied required connections are allowed so incomplete drafts can be saved.
    ///
    /// # Errors
    ///
    /// Returns write-scope validation or I/O errors.
    pub fn save(&self) -> Result<(), MessageCollector> {
        self.data.save()
    }

    /// Atomically writes current state to the given single `.hxm` filename in this project.
    ///
    /// The current filename is allowed. Uses the same validation and replacement rules as
    /// [`Self::save`]. Only on success does this handle detach its editable state from
    /// existing clones and adopt the new filename. Its source hash and the destinations
    /// of existing clones are unchanged.
    ///
    /// # Errors
    ///
    /// Returns filename, write-scope validation, or I/O errors.
    pub fn save_as(&mut self, file_name: &Utf8Path) -> Result<(), MessageCollector> {
        self.data.save_as(file_name)
    }

    /// Inserts a constant instance atomically.
    ///
    /// # Errors
    ///
    /// Rejects duplicate identifiers without modifying state.
    pub fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        self.data.add_component(component)
    }

    /// Places an exact built-in version with defaults and numeric expression overrides.
    ///
    /// # Errors
    ///
    /// Rejects an unregistered built-in, an invalid override, or an occupied instance ID.
    pub fn add_builtin_component(
        &self,
        key: &BuiltinComponentKey,
        id: ComponentKey,
        position: Position,
        rotation: Rotation,
        parameters: BTreeMap<String, String>,
    ) -> Result<(), ComponentEditError> {
        let instance = instantiate_builtin(key, id, position, rotation, parameters)?;
        self.add_component(instance)?;
        Ok(())
    }

    /// Updates numeric expressions on an existing instance without changing its connections.
    ///
    /// # Errors
    ///
    /// Rejects an unknown or ambiguous instance or an invalid override without changing state.
    pub fn set_component_parameters(
        &self,
        id: &ComponentKey,
        parameters: BTreeMap<String, String>,
    ) -> Result<(), ComponentEditError> {
        self.data.set_component_parameters(id, parameters)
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
    pub(crate) fn open(project_data: ProjectData, file_name: &Utf8Path) -> Result<Self, Message> {
        let root = project_data.working_directory();
        let data = if model_file_exists(root, file_name)? {
            let cached = project_data.file_cache().read_model_file(root, file_name)?;
            ModelData::from_file(project_data, file_name, cached.file(), false)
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
            ModelData::from_file(project_data, file_name, &file, true)
        };
        Ok(Self { data })
    }

    /// Returns whether this model was neither loaded from a file nor successfully saved.
    ///
    /// A draft or project copy is in memory until its first successful save,
    /// even if a file already exists at the intended destination.
    #[must_use]
    pub fn is_in_memory(&self) -> bool {
        self.data.is_in_memory()
    }

    /// Returns whether this model needs saving.
    ///
    /// True for an in-memory model or when the current snapshot differs from
    /// the last loaded or successfully saved editing state. Does not check
    /// for filesystem changes.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.data.is_dirty()
    }

    /// Returns the validated single `.hxm` filename under `models/`.
    #[must_use]
    pub fn file_name(&self) -> &Utf8Path {
        self.data.file_name()
    }

    /// Discards unsaved edits and restores the last loaded or successfully saved state.
    ///
    /// Updates all clones sharing this model without reading or writing its file.
    ///
    /// # Errors
    ///
    /// Returns a localized error without modifying an unsaved draft or project copy.
    pub fn revert_to_last_save(&self) -> Result<(), Message> {
        self.data.revert_to_last_save()
    }

    /// Restores all editable fields from a previously captured model snapshot without
    /// modifying the saved baseline or reading from disk.
    pub fn restore_snapshot(&self, snapshot: &constant::Model) {
        self.data.restore_snapshot(snapshot);
    }

    /// Re-reads the model file from disk, replacing current edits and refreshing
    /// the project's file cache, saved baseline, and [`Self::source_hash`] across all clones.
    ///
    /// Does not modify editable state or the saved baseline if reading fails.
    ///
    /// # Errors
    ///
    /// Returns localized I/O or schema errors if the file is missing or cannot be read.
    pub fn reload(&self) -> Result<(), Message> {
        self.data.reload()
    }

    /// Returns the absolute path where the model is saved.
    #[must_use]
    pub fn file_path(&self) -> &Utf8Path {
        self.data.file_path()
    }

    /// Returns the root of the project that owns the model.
    #[must_use]
    pub fn project_directory(&self) -> &Utf8Path {
        self.data.project_data.working_directory()
    }

    /// Returns the hash of the last loaded, saved, or initial snapshot, updated by
    /// [`Self::save`], [`Self::save_as`], and [`Self::reload`].
    #[must_use]
    pub fn source_hash(&self) -> [u8; 32] {
        self.data.source_hash()
    }

    /// Returns the project's shared string store for interning edited values.
    #[must_use]
    pub const fn shared_string_store(&self) -> &SharedStringStore {
        self.data.shared_string_store()
    }

    /// Returns the owning project's translation catalog.
    #[must_use]
    pub const fn translation_map(&self) -> &SharedStringTranslationMap {
        self.data.project_data.translation_map()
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

    /// Replaces frozen global settings values, reconciling onto Hrafnix's canonical schema.
    ///
    /// Missing canonical settings reset to defaults and non-canonical keys are ignored.
    /// Use [`Self::merge_global_settings`] to edit a subset of values while retaining other current values.
    pub fn set_global_settings(&self, settings: &GlobalObjectFrozen) {
        self.data.set_global_settings(settings);
    }

    /// Merges compatible frozen global edits while preserving current definitions.
    ///
    /// Thaw a copy with [`GlobalObjectFrozen::thaw`], edit and freeze it, then
    /// pass it here. Uses [`GlobalObjectFrozen::merge_from`].
    pub fn merge_global_settings(&self, settings: &GlobalObjectFrozen) {
        self.data.merge_global_settings(settings);
    }

    /// Applies changes from an edited copy of `baseline`, preserving unrelated current settings.
    ///
    /// Each setting is compared as a whole, including its units. Changes already present are
    /// accepted without modifying the model.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic without changing the model if a changed setting has a conflicting
    /// current value or cannot be applied to the current schema.
    pub fn commit_global_settings_edit(
        &self,
        baseline: &GlobalObjectFrozen,
        edited: &GlobalObjectFrozen,
    ) -> Result<(), Message> {
        self.data.commit_global_settings_edit(baseline, edited)
    }

    /// Commits a detached edit without overwriting newer conflicting changes.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic on conflict or validation failure without changing the model.
    pub fn commit_edit(&self, edit: DocumentEdit) -> Result<(), Message> {
        self.data.commit_edit(edit)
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

    /// Refreshes an instance from its saved local definition or registered built-in in one edit.
    ///
    /// Reads local definitions directly from disk. Preserves the instance's ID, placement, and
    /// compatible stored parameter values. Removes and returns wires with a newly missing port
    /// or newly incompatible types, in document order.
    ///
    /// # Errors
    ///
    /// Returns an error if the instance ID is missing or ambiguous, a local definition cannot
    /// be read, a built-in key is not registered, or the source is an unresolved external package.
    pub fn refresh_instance(&self, id: &ComponentKey) -> Result<Vec<Connection>, Message> {
        self.data.refresh_instance(id)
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

    /// Returns a detached snapshot of the first connection matching the directed endpoints.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists.
    pub fn connection(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<Connection, Message> {
        self.data.connection(source, destination)
    }

    /// Appends a directed connection from `from` to `to`.
    ///
    /// The new connection has no bend points. Duplicate endpoint pairs are rejected
    /// in either direction.
    /// This resolves endpoint IDs and checks duplicates, but does not perform full
    /// semantic or canvas validation.
    ///
    /// ```
    /// use hrafnix_design::model::Model;
    /// use hrafnix_domain::constant::ConnectionEndpoint;
    /// use hrafnix_keys::{component_key, port_key};
    /// use hrafnix_message::message::Message;
    ///
    /// fn connect_then_disconnect(model: &Model) -> Result<(), Message> {
    ///     let source = ConnectionEndpoint::new(component_key!("first").into(), port_key!("out").into());
    ///     let destination = ConnectionEndpoint::new(component_key!("second").into(), port_key!("in").into());
    ///     model.add_connection(source.clone(), destination.clone())?;
    ///     let removed = model.remove_connection(&source, &destination)?;
    ///     assert_eq!(removed.source_endpoint(), &source);
    ///     assert_eq!(removed.line().midpoints(), &[]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a localized error for missing or ambiguous endpoints, or a duplicate
    /// pair. Does not modify state on error.
    pub fn add_connection(
        &self,
        source: ConnectionEndpoint,
        destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        self.data.add_connection(source, destination)
    }

    /// Reconnects the first wire directed from `original_source` to `original_destination`.
    ///
    /// The wire keeps its list position and bend points, even when both endpoints change.
    /// Connection semantics such as port compatibility are checked by
    /// [`Self::validate`] with [`FileValidationMode::Structure`].
    ///
    /// # Errors
    ///
    /// Returns a localized error if the wire does not exist, a new endpoint
    /// is missing or ambiguous, or another wire already connects the new
    /// endpoints in either direction. On error nothing changes.
    pub fn set_connection_endpoints(
        &self,
        original_source: &ConnectionEndpoint,
        original_destination: &ConnectionEndpoint,
        new_source: ConnectionEndpoint,
        new_destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        self.data.set_connection_endpoints(
            original_source,
            original_destination,
            new_source,
            new_destination,
        )
    }

    /// Replaces the midpoint list of the first connection matching the directed endpoints.
    ///
    /// An empty list clears the bend points. Connection order and endpoints are unchanged.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists, without modifying state.
    pub fn set_connection_midpoints(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
        midpoints: Vec<constant::Position>,
    ) -> Result<(), Message> {
        self.data
            .set_connection_midpoints(source, destination, midpoints)
    }

    /// Replaces the first connection matching the original directed endpoints atomically.
    ///
    /// Both endpoints and midpoints are updated under a single lock while keeping the
    /// connection's list position.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists, a changed endpoint is missing or
    /// ambiguous, or another wire already connects the new endpoints in either direction.
    /// On error nothing changes.
    pub fn update_connection(
        &self,
        original_source: &ConnectionEndpoint,
        original_destination: &ConnectionEndpoint,
        connection: Connection,
    ) -> Result<(), Message> {
        self.data
            .update_connection(original_source, original_destination, connection)
    }

    /// Removes and returns the first connection matching the directed endpoints.
    ///
    /// Repeated connections are removed one at a time, in list order. Other
    /// connections retain their order.
    ///
    /// # Errors
    ///
    /// Returns a localized error if no match exists, without modifying state.
    pub fn remove_connection(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<Connection, Message> {
        self.data.remove_connection(source, destination)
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

    /// Returns a detached constraint definition snapshot.
    #[must_use]
    pub fn constraint_definition(&self) -> ConstraintObjectDefinition {
        self.data.constraint_definition()
    }

    /// Replaces declarative constraint definitions with an interned snapshot.
    pub fn set_constraint_definition(&self, definition: ConstraintObjectDefinition) {
        self.data.set_constraint_definition(definition);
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
    use hrafnix_keys::{GlobalKey, PortKey, component_key, port_key};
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
            "variable_definition": [],
            "constraint_definition": []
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
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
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

    #[test]
    fn component_source_checks_detect_disk_changes_without_editing_instances() {
        use hrafnix_domain::constant::Rotation;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let definition = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        model
            .add_component(
                definition
                    .instantiate(
                        component_key!("first").into(),
                        Position::new(0, 0),
                        Rotation::Degrees0,
                    )
                    .unwrap(),
            )
            .unwrap();
        let before = model.snapshot();
        let missing = model.check_component_sources().unwrap_err();
        let message = missing.iter().next().unwrap();
        assert_eq!(message.translate_data().message_key(), "files_io_not_found");
        assert_eq!(
            message.object_path().unwrap().object_key().as_str(),
            "first"
        );
        definition.save().unwrap();
        assert!(model.check_component_sources().is_ok());

        definition.set_name("Changed interface");
        assert!(model.check_component_sources().is_ok());
        hrafnix_files::formats::component::write_component_file(
            &hrafnix_files::data::component::ComponentFile::try_from(&definition.snapshot())
                .unwrap(),
            project.working_directory(),
            definition.file_name(),
        )
        .unwrap();
        let stale = model.check_component_sources().unwrap_err();
        assert_eq!(
            stale.iter().next().unwrap().translate_data().message_key(),
            "design_instance_source_stale"
        );
        assert_eq!(model.snapshot(), before);
    }

    #[test]
    fn expression_validation_evaluates_local_instance_constraints() {
        use hrafnix_datastore::definition::{ConstraintDefinition, NumberDefinition};
        use hrafnix_datastore::editable::ItemEditable;
        use hrafnix_domain::constant::Rotation;
        use hrafnix_keys::{parameter_key, variable_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        model.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_limit"),
                    NumberDefinition::new_with_default("Limit", "10.0"),
                )
                .finish(),
        );
        let definition = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        definition.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_min"),
                    NumberDefinition::new_with_default("Min", "1.0"),
                )
                .with(
                    parameter_key!("p_max"),
                    NumberDefinition::new_with_default("Max", "2.0"),
                )
                .finish(),
        );
        definition.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_range"),
                    NumberDefinition::new_with_default("Range", "p_max - p_min"),
                )
                .finish(),
        );
        definition.set_constraint_definition(
            ConstraintObjectDefinition::builder()
                .with(ConstraintDefinition::new(
                    "v_range >= 0.0",
                    "Minimum must not exceed maximum.",
                ))
                .finish(),
        );
        let instance = definition
            .instantiate(
                component_key!("first").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            )
            .unwrap();
        model.add_component(instance.clone()).unwrap();
        assert!(model.validate(FileValidationMode::Expression).is_empty());

        let mut parameters = instance.parameters().thaw();
        parameters
            .edit_item("p_min", |item| {
                let ItemEditable::Number(number) = item else {
                    panic!("expected number parameter");
                };
                number.set("p_limit");
                Ok(())
            })
            .unwrap();
        let mut updated: editable::ComponentInstance = instance.into();
        updated.merge_parameters(&parameters.freeze());
        model.set_components(vec![updated.into()]);
        let diagnostics = model.validate(FileValidationMode::Expression);
        assert_eq!(diagnostics.len(), 1);
        let message = diagnostics.first().unwrap();
        assert_eq!(
            message.translate_data().message_key(),
            "expression_engine_evaluation_constraint_failed"
        );
        assert_eq!(
            message.translate_data().message_params()["message"],
            "Minimum must not exceed maximum."
        );
        assert_eq!(message.category(), MessageCategory::Constraint);
        assert_eq!(
            message.object_path().unwrap().object_key().as_str(),
            "first"
        );
    }

    #[test]
    fn expression_validation_evaluates_local_instance_variables() {
        use hrafnix_datastore::definition::NumberDefinition;
        use hrafnix_datastore::editable::ItemEditable;
        use hrafnix_domain::constant::Rotation;
        use hrafnix_keys::{parameter_key, variable_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let definition = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        definition.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_divisor"),
                    NumberDefinition::new_with_default("Divisor", "1.0"),
                )
                .finish(),
        );
        definition.set_variable_definition(
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_inverse"),
                    NumberDefinition::new_with_default("Inverse", "1.0 / p_divisor"),
                )
                .finish(),
        );
        let instance = definition
            .instantiate(
                component_key!("first").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            )
            .unwrap();
        model.add_component(instance.clone()).unwrap();
        assert!(model.validate(FileValidationMode::Expression).is_empty());

        let mut parameters = instance.parameters().thaw();
        parameters
            .edit_item("p_divisor", |item| {
                let ItemEditable::Number(number) = item else {
                    panic!("expected number parameter");
                };
                number.set("0.0");
                Ok(())
            })
            .unwrap();
        let mut updated: editable::ComponentInstance = instance.into();
        updated.merge_parameters(&parameters.freeze());
        model.set_components(vec![updated.into()]);
        let diagnostics = model.validate(FileValidationMode::Expression);
        assert!(diagnostics.has_errors());
        assert_eq!(diagnostics.len(), 1);
        let message = diagnostics.first().unwrap();
        assert_eq!(
            message.translate_data().message_key(),
            "expression_engine_evaluation_division_by_zero"
        );
        assert_eq!(
            message.object_path().unwrap().object_key().as_str(),
            "first"
        );
    }

    #[test]
    fn component_source_checks_handle_builtin_and_external_sources() {
        use hrafnix_domain::project::{PackageVersion, ProjectPackage};
        use hrafnix_domain::source::ComponentSource;
        use hrafnix_files::data::component_instance::ComponentInstance as FileInstance;
        use hrafnix_keys::{builtin_component_key, project_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let template = test_component(
            &model,
            component_key!("template").into(),
            Position::new(0, 0),
        );
        let with_source = |id: ComponentKey, source: ComponentSource| {
            ComponentInstance::new(
                id,
                source,
                template.metadata().clone(),
                template.position(),
                template.rotation(),
                template.gui_metadata().clone(),
                template.ports().to_vec(),
                template.parameters().clone(),
                template.variables().clone(),
                template.constraints().clone(),
                template.required_port_groups().to_vec(),
            )
        };

        let stale_builtin = with_source(
            component_key!("stale_builtin").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("signal", "gain", 1).into(),
            },
        );
        let matching_builtin = ComponentInstance::from(&FileInstance::from(&with_source(
            component_key!("matching_builtin").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("signal", "gain", 1).into(),
            },
        )));
        let missing_builtin = with_source(
            component_key!("missing_builtin").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("builtin", "unknown", 1).into(),
            },
        );
        let external = with_source(
            component_key!("external").into(),
            ComponentSource::ExternalFile {
                package: ProjectPackage::new(project_key!("dep").into(), PackageVersion::new()),
                path: Utf8PathBuf::from("ext.hxc"),
            },
        );

        model.set_components(vec![matching_builtin]);
        assert!(model.check_component_sources().is_ok());

        model.set_components(vec![stale_builtin, missing_builtin, external]);
        let diagnostics = model.check_component_sources().unwrap_err();
        let results: Vec<_> = diagnostics
            .iter()
            .map(|message| {
                (
                    message.object_path().unwrap().object_key().as_str(),
                    message.translate_data().message_key().as_str(),
                )
            })
            .collect();
        assert_eq!(
            results,
            [
                ("stale_builtin", "design_instance_source_stale"),
                ("missing_builtin", "design_instance_builtin_source_missing"),
                ("external", "design_instance_external_source_unresolved"),
            ]
        );
    }

    #[test]
    fn instance_refresh_merges_parameters_and_returns_removed_wires() {
        use hrafnix_datastore::definition::{NumberDefinition, StringDefinition};
        use hrafnix_domain::constant::{Port, Rotation};
        use hrafnix_keys::parameter_key;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let definition = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        let id = component_key!("first").into();
        let peer = test_component(
            &model,
            component_key!("second").into(),
            Position::new(40, 0),
        );
        let template = test_component(&model, id, Position::new(0, 0));
        let old_out = template.ports()[0].clone();
        let kept_in = template.ports()[1].clone();
        definition.set_ports(template.ports().to_vec());
        definition.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_keep"),
                    NumberDefinition::new_with_default("Old", "7"),
                )
                .with(
                    parameter_key!("p_change"),
                    NumberDefinition::new_with_default("Old", "9"),
                )
                .finish(),
        );
        let original = definition
            .instantiate(
                template.id().clone(),
                Position::new(4, 5),
                Rotation::Degrees180,
            )
            .unwrap();
        model.set_components(vec![original.clone(), peer.clone()]);
        let source = ConnectionEndpoint::new(original.id().clone(), old_out.id().clone());
        let destination = ConnectionEndpoint::new(peer.id().clone(), kept_in.id().clone());
        model.add_connection(source, destination).unwrap();
        model
            .add_connection(
                ConnectionEndpoint::new(peer.id().clone(), old_out.id().clone()),
                ConnectionEndpoint::new(original.id().clone(), kept_in.id().clone()),
            )
            .unwrap();
        let before = model.connections();

        definition.set_name("Refreshed");
        definition.set_ports(vec![
            Port::new(
                old_out.id().clone(),
                "Changed".into(),
                PortType::Input(SignalKind::Scalar),
                *old_out.gui_metadata(),
                false,
            ),
            kept_in,
        ]);
        definition.set_parameter_definition(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_keep"),
                    NumberDefinition::new_with_default("New", "1"),
                )
                .with(
                    parameter_key!("p_change"),
                    StringDefinition::new_with_default("New", "reset"),
                )
                .finish(),
        );
        definition.save().unwrap();
        let removed = model.refresh_instance(original.id()).unwrap();
        assert_eq!(removed, before[..1]);
        let refreshed = model.component(original.id()).unwrap();
        assert_eq!(refreshed.position(), original.position());
        assert_eq!(refreshed.rotation(), original.rotation());
        assert_eq!(refreshed.metadata().display_name().as_str(), "Refreshed");
        assert_eq!(
            refreshed
                .parameters()
                .get("p_keep")
                .unwrap()
                .get_number()
                .unwrap()
                .value(),
            "7"
        );
        assert_eq!(
            refreshed
                .parameters()
                .get("p_change")
                .unwrap()
                .get_string()
                .unwrap()
                .value(),
            "reset"
        );
        assert_eq!(model.connections(), before[1..]);
    }

    #[test]
    fn instance_refresh_preserves_preexisting_missing_port_wires() {
        use hrafnix_domain::constant::{ConnectionLine, Rotation};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let definition = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        let peer = test_component(
            &model,
            component_key!("second").into(),
            Position::new(40, 0),
        );
        let template = test_component(&model, component_key!("first").into(), Position::new(0, 0));
        let kept_port = template.ports()[0].clone();
        let removed_port = template.ports()[1].clone();
        definition.set_ports(vec![kept_port.clone(), removed_port.clone()]);
        let original = definition
            .instantiate(
                component_key!("first").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            )
            .unwrap();
        let preexisting_broken = Connection::from_endpoints(
            ConnectionEndpoint::new(original.id().clone(), port_key!("ghost").into()),
            ConnectionEndpoint::new(peer.id().clone(), kept_port.id().clone()),
            ConnectionLine::new(Vec::new()),
        );
        let newly_broken = Connection::from_endpoints(
            ConnectionEndpoint::new(peer.id().clone(), kept_port.id().clone()),
            ConnectionEndpoint::new(original.id().clone(), removed_port.id().clone()),
            ConnectionLine::new(Vec::new()),
        );
        model.set_components(vec![original.clone(), peer]);
        model.set_connections(vec![preexisting_broken.clone(), newly_broken.clone()]);

        definition.set_ports(vec![kept_port]);
        definition.save().unwrap();
        let removed = model.refresh_instance(original.id()).unwrap();
        assert_eq!(removed, vec![newly_broken]);
        assert_eq!(model.connections(), vec![preexisting_broken]);
    }

    #[test]
    fn instance_refresh_preserves_wires_to_ambiguous_peers() {
        use hrafnix_domain::constant::{ConnectionLine, Port, Rotation};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let definition = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        let peer = test_component(
            &model,
            component_key!("second").into(),
            Position::new(40, 0),
        );
        let output = &peer.ports()[0];
        let input = &peer.ports()[1];
        definition.set_ports(vec![output.clone()]);
        let original = definition
            .instantiate(
                component_key!("first").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            )
            .unwrap();
        let wire = Connection::from_endpoints(
            ConnectionEndpoint::new(original.id().clone(), output.id().clone()),
            ConnectionEndpoint::new(peer.id().clone(), input.id().clone()),
            ConnectionLine::new(Vec::new()),
        );
        definition.set_ports(vec![Port::new(
            output.id().clone(),
            "Changed".into(),
            PortType::Input(SignalKind::Scalar),
            *output.gui_metadata(),
            false,
        )]);
        definition.save().unwrap();

        let mut duplicate_ports: editable::ComponentInstance = peer.clone().into();
        duplicate_ports.ports_mut().push(input.clone().into());
        duplicate_ports.ports_mut().push(input.clone().into());
        for peers in [
            vec![peer.clone(), peer.clone(), peer.clone()],
            vec![duplicate_ports.into()],
        ] {
            model.set_components(std::iter::once(original.clone()).chain(peers).collect());
            model.set_connections(vec![wire.clone()]);
            assert_eq!(model.refresh_instance(original.id()).unwrap(), []);
            assert_eq!(model.connections(), vec![wire.clone()]);
        }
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
    fn reconnecting_preserves_the_route_and_order_and_rolls_back_on_error() {
        let directory = TestDirectory::new();
        let model = directory
            .project()
            .open_model(Utf8Path::new("example.hxm"))
            .unwrap();
        set_connection_components(&model);
        let original = test_connection(Position::new(10, 20));
        model.set_connections(vec![original.clone()]);
        model
            .add_connection(
                ConnectionEndpoint::new(component_key!("third").into(), port_key!("out").into()),
                ConnectionEndpoint::new(component_key!("fourth").into(), port_key!("in").into()),
            )
            .unwrap();
        let before = model.connections();
        let other = &before[1];
        let source = original.source_endpoint();
        let destination = original.destination_endpoint();

        for (original_source, original_destination, new_source, new_destination, key) in [
            (
                source,
                destination,
                other.destination_endpoint().clone(),
                other.source_endpoint().clone(),
                "files_connection_duplicate",
            ),
            (
                source,
                destination,
                ConnectionEndpoint::new(source.component().clone(), port_key!("missing").into()),
                destination.clone(),
                "files_connection_unknown_port",
            ),
            (
                destination,
                source,
                source.clone(),
                destination.clone(),
                "design_model_connection_not_found",
            ),
        ] {
            let error = model
                .set_connection_endpoints(
                    original_source,
                    original_destination,
                    new_source,
                    new_destination,
                )
                .unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
            assert_eq!(model.connections(), before);
        }

        model
            .set_connection_endpoints(source, destination, source.clone(), destination.clone())
            .unwrap();
        assert_eq!(model.connections(), before);
        let latest_bend = Position::new(30, 40);
        model
            .set_connection_midpoints(
                &ConnectionEndpoint::new(source.component().clone(), source.port().clone()),
                &ConnectionEndpoint::new(
                    destination.component().clone(),
                    destination.port().clone(),
                ),
                vec![latest_bend],
            )
            .unwrap();
        let updated = model.clone();
        model
            .set_connection_endpoints(
                source,
                destination,
                ConnectionEndpoint::new(component_key!("fifth").into(), port_key!("out").into()),
                ConnectionEndpoint::new(component_key!("sixth").into(), port_key!("in").into()),
            )
            .unwrap();
        let connections = updated.connections();
        let wire = &connections[0];
        assert_eq!(wire.source_component().as_str(), "fifth");
        assert_eq!(wire.destination_component().as_str(), "sixth");
        assert_eq!(wire.line().midpoints(), &[latest_bend]);
        assert_eq!(&connections[1], other);
    }

    #[test]
    fn update_connection_allows_midpoint_edits_when_duplicate_wires_exist() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        let source =
            ConnectionEndpoint::new(component_key!("first").into(), port_key!("out").into());
        let destination =
            ConnectionEndpoint::new(component_key!("second").into(), port_key!("in").into());
        let other_destination =
            ConnectionEndpoint::new(component_key!("fourth").into(), port_key!("in").into());
        let wire = Connection::from_endpoints(
            source.clone(),
            destination.clone(),
            ConnectionLine::new(vec![]),
        );
        let other_wire = Connection::from_endpoints(
            source.clone(),
            other_destination.clone(),
            ConnectionLine::new(vec![]),
        );
        model.set_connections(vec![wire.clone(), wire, other_wire.clone()]);

        let bend = Position::new(15, 25);
        model
            .update_connection(
                &source,
                &destination,
                Connection::from_endpoints(
                    source.clone(),
                    destination.clone(),
                    ConnectionLine::new(vec![bend]),
                ),
            )
            .unwrap();
        let connections = model.connections();
        assert_eq!(connections[0].line().midpoints(), &[bend]);
        assert_eq!(connections[1].line().midpoints(), []);

        let error = model
            .update_connection(
                &source,
                &destination,
                Connection::from_endpoints(
                    source.clone(),
                    other_destination,
                    ConnectionLine::new(vec![bend]),
                ),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_connection_duplicate"
        );
        assert_eq!(model.connections()[2], other_wire);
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
            (
                Vec::new(),
                first_id.clone(),
                "design_model_component_not_found",
            ),
            (
                vec![first.clone()],
                component_key!("missing").into(),
                "design_model_component_not_found",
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
    fn connection_snapshots_are_detached() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        model.set_connections(vec![first.clone(), second.clone()]);
        let clone = model.clone();
        let snapshot = model.connections()[1].clone();
        assert!(model.data.connections.try_write().is_some());
        let mut connection: editable::Connection = snapshot.clone().into();
        connection
            .line_mut()
            .set_midpoints(vec![editable::Position::new(80, 80)]);
        connection.set_destination_component(component_key!("third").into());
        assert_eq!(clone.connections()[1], second);
        let edited: Connection = connection.into();
        assert_eq!(edited.line().midpoints(), &[Position::new(80, 80)]);
        assert_eq!(edited.destination_component().as_str(), "third");
        assert_eq!(clone.connections(), vec![first, second.clone()]);
        assert_eq!(snapshot, second);
    }

    #[test]
    fn setting_connection_midpoints_changes_only_the_first_directed_match() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let original = test_connection(Position::new(1, 2));
        let duplicate = test_connection(Position::new(3, 4));
        let update = |midpoints| {
            model.set_connection_midpoints(
                original.source_endpoint(),
                original.destination_endpoint(),
                midpoints,
            )
        };
        // Bulk replacement can introduce duplicates in an invalid draft.
        model.set_connections(vec![original.clone(), duplicate.clone()]);
        let midpoints = vec![Position::new(5, 6), Position::new(7, 8)];
        update(midpoints.clone()).unwrap();
        let connections = model.connections();
        let updated = &connections[0];
        assert_eq!(updated.line().midpoints(), midpoints);
        assert_eq!(updated.source_component(), original.source_component());
        assert_eq!(updated.source_port(), original.source_port());
        assert_eq!(
            updated.destination_component(),
            original.destination_component()
        );
        assert_eq!(updated.destination_port(), original.destination_port());
        assert_eq!(connections[1], duplicate);

        update(Vec::new()).unwrap();
        assert_eq!(model.connections()[0].line().midpoints(), &[]);
        let before = model.connections();
        let error = model
            .set_connection_midpoints(
                original.destination_endpoint(),
                original.source_endpoint(),
                midpoints,
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key(),
            "design_model_connection_not_found"
        );
        assert_eq!(model.connections(), before);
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
        clone
            .add_connection(
                ConnectionEndpoint::new(
                    ComponentKey::new("first".to_owned().into()).unwrap(),
                    PortKey::new("out".to_owned().into()).unwrap(),
                ),
                ConnectionEndpoint::new(
                    ComponentKey::new("second".to_owned().into()).unwrap(),
                    PortKey::new("in".to_owned().into()).unwrap(),
                ),
            )
            .unwrap();
        let added = model.connections()[1].clone();
        for (key, text) in [
            (added.source_component().as_shareable_string(), "first"),
            (added.source_port().as_shareable_string(), "out"),
            (
                added.destination_component().as_shareable_string(),
                "second",
            ),
            (added.destination_port().as_shareable_string(), "in"),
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
        for (source_component, source_port, destination_component, destination_port) in [
            (
                original.source_component(),
                original.source_port(),
                original.destination_component(),
                original.destination_port(),
            ),
            (
                original.destination_component(),
                original.destination_port(),
                original.source_component(),
                original.source_port(),
            ),
        ] {
            let error = model
                .add_connection(
                    ConnectionEndpoint::new(source_component.clone(), source_port.clone()),
                    ConnectionEndpoint::new(
                        destination_component.clone(),
                        destination_port.clone(),
                    ),
                )
                .unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_connection_duplicate"
            );
            assert_eq!(model.connections(), vec![original.clone()]);
        }
        model
            .add_connection(
                ConnectionEndpoint::new(component_key!("first").into(), port_key!("in").into()),
                ConnectionEndpoint::new(component_key!("second").into(), port_key!("out").into()),
            )
            .unwrap();
        assert_eq!(model.connections()[0], original);
        assert_eq!(model.connections().len(), 2);
    }

    #[test]
    fn input_multi_connection_adds_reject_repeated_pairs_in_either_orientation() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        set_second_input_type(&model, PortType::InputMulti(SignalKind::Scalar));
        let endpoints = test_connection(Position::new(10, 10));
        model
            .add_connection(
                ConnectionEndpoint::new(
                    endpoints.source_component().clone(),
                    endpoints.source_port().clone(),
                ),
                ConnectionEndpoint::new(
                    endpoints.destination_component().clone(),
                    endpoints.destination_port().clone(),
                ),
            )
            .unwrap();
        let original = model.connections()[0].clone();
        for reverse in [false, true] {
            let (source_component, source_port, destination_component, destination_port) =
                if reverse {
                    (
                        endpoints.destination_component(),
                        endpoints.destination_port(),
                        endpoints.source_component(),
                        endpoints.source_port(),
                    )
                } else {
                    (
                        endpoints.source_component(),
                        endpoints.source_port(),
                        endpoints.destination_component(),
                        endpoints.destination_port(),
                    )
                };
            let error = model
                .add_connection(
                    ConnectionEndpoint::new(source_component.clone(), source_port.clone()),
                    ConnectionEndpoint::new(
                        destination_component.clone(),
                        destination_port.clone(),
                    ),
                )
                .unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_connection_duplicate"
            );
            assert_eq!(model.connections(), vec![original.clone()]);
        }
    }

    #[test]
    fn connection_adds_reject_missing_and_ambiguous_endpoint_ids() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        set_connection_components(&model);
        for (source_component, source_port, destination_component, destination_port, key) in [
            (
                component_key!("missing"),
                port_key!("out"),
                component_key!("second"),
                port_key!("in"),
                "design_model_component_not_found",
            ),
            (
                component_key!("first"),
                port_key!("out"),
                component_key!("missing"),
                port_key!("in"),
                "design_model_component_not_found",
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
                    ConnectionEndpoint::new(source_component.into(), source_port.into()),
                    ConnectionEndpoint::new(destination_component.into(), destination_port.into()),
                )
                .unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), key);
            assert_eq!(model.connections(), Vec::<Connection>::new());
        }
        let first = model.component(&component_key!("first").into()).unwrap();
        let second = model.component(&component_key!("second").into()).unwrap();
        let add = || {
            model.add_connection(
                ConnectionEndpoint::new(component_key!("first").into(), port_key!("out").into()),
                ConnectionEndpoint::new(component_key!("second").into(), port_key!("in").into()),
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
                            ConnectionEndpoint::new(
                                component_key!("first").into(),
                                port_key!("out").into(),
                            ),
                            ConnectionEndpoint::new(
                                component_key!("second").into(),
                                port_key!("in").into(),
                            ),
                        )
                    }));
                }
                handles
                    .into_iter()
                    .map(|handle| handle.join().unwrap())
                    .collect::<Vec<_>>()
            });
            assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
            for error in results.into_iter().filter_map(Result::err) {
                assert_eq!(
                    error.translate_data().message_key().as_str(),
                    "files_connection_duplicate"
                );
            }
            assert_eq!(model.connections().len(), 1);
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
        unrelated.set_destination_port(port_key!("other").into());
        let unrelated: Connection = unrelated.into();
        model.set_connections(vec![
            unrelated.clone(),
            first.clone(),
            second.clone(),
            unrelated.clone(),
            third.clone(),
        ]);

        let removed = clone
            .remove_connection(first.source_endpoint(), first.destination_endpoint())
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
        assert_eq!(model.connections()[1], second);

        for expected in [&second, &third] {
            let removed = model
                .remove_connection(expected.source_endpoint(), expected.destination_endpoint())
                .unwrap();
            assert_eq!(&removed, expected);
        }
        let remaining = vec![unrelated.clone(), unrelated];
        assert_eq!(clone.connections(), remaining);
        let error = model
            .remove_connection(first.source_endpoint(), first.destination_endpoint())
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_model_connection_not_found"
        );
        assert_eq!(model.connections(), remaining);
    }

    #[test]
    fn connection_lookup_returns_the_first_directed_match_without_modifying_state() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let first = test_connection(Position::new(10, 10));
        let second = test_connection(Position::new(20, 20));
        model.set_connections(vec![first.clone(), second.clone()]);

        assert_eq!(
            model.connection(first.source_endpoint(), first.destination_endpoint()),
            Ok(first.clone())
        );
        let error = model
            .connection(first.destination_endpoint(), first.source_endpoint())
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_model_connection_not_found"
        );
        assert_eq!(model.connections(), vec![first, second]);
    }

    #[test]
    fn removing_connections_requires_all_four_directed_ids_and_reports_missing_matches() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let original = test_connection(Position::new(10, 10));
        let error = model
            .remove_connection(original.source_endpoint(), original.destination_endpoint())
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_model_connection_not_found"
        );
        assert_eq!(model.connections(), Vec::<Connection>::new());

        model.set_connections(vec![original.clone()]);
        let other_component: ComponentKey = component_key!("other").into();
        let other_port: PortKey = port_key!("other").into();
        for (source_component, source_port, destination_component, destination_port) in [
            (
                other_component.clone(),
                original.source_port().clone(),
                original.destination_component().clone(),
                original.destination_port().clone(),
            ),
            (
                original.source_component().clone(),
                other_port.clone(),
                original.destination_component().clone(),
                original.destination_port().clone(),
            ),
            (
                original.source_component().clone(),
                original.source_port().clone(),
                other_component,
                original.destination_port().clone(),
            ),
            (
                original.source_component().clone(),
                original.source_port().clone(),
                original.destination_component().clone(),
                other_port,
            ),
            (
                original.destination_component().clone(),
                original.destination_port().clone(),
                original.source_component().clone(),
                original.source_port().clone(),
            ),
        ] {
            let error = model
                .remove_connection(
                    &ConnectionEndpoint::new(source_component, source_port),
                    &ConnectionEndpoint::new(destination_component, destination_port),
                )
                .unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "design_model_connection_not_found"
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
        unrelated.set_source_component(component_key!("third").into());
        unrelated.set_destination_component(component_key!("fourth").into());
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
                            endpoints.source_endpoint(),
                            endpoints.destination_endpoint(),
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
                    ConnectionEndpoint::new(
                        addition.source_component().clone(),
                        addition.source_port().clone(),
                    ),
                    ConnectionEndpoint::new(
                        addition.destination_component().clone(),
                        addition.destination_port().clone(),
                    ),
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
            .edit_item("g_label", |item| {
                item.get_mut_string().unwrap().set("edited");
                Ok(())
            })
            .unwrap();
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
    fn revert_model_restores_the_latest_save_across_clones_without_disk_access() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();
        let loaded = model.snapshot();
        model.set_name("Unsaved model");
        clone.revert_to_last_save().unwrap();
        assert_eq!(model.snapshot(), loaded);

        model.set_name("Saved model");
        model.save().unwrap();
        let saved = model.snapshot();
        model.set_name("Another edit");
        fs::remove_file(model.file_path()).unwrap();

        clone.revert_to_last_save().unwrap();
        assert_eq!(model.snapshot(), saved);
        assert!(!model.is_dirty());
        assert!(!model.file_path().exists());
    }

    #[test]
    fn opening_a_missing_model_leaves_it_in_memory_until_saved() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let file_name = Utf8Path::new("missing.hxm");
        let model = project.open_model(file_name).unwrap();
        let clone = model.clone();
        assert!(model.is_in_memory());
        assert!(model.is_dirty());
        assert_eq!(model.name(), "missing");
        assert_eq!(model.snapshot(), constant::Model::empty(model.metadata()));
        assert_eq!(model.file_path(), project.models_dir().join(file_name));
        assert!(!project.models_dir().exists());

        model.set_name("Saved model");
        let before = model.snapshot();
        let error = model.revert_to_last_save().unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_model_no_saved_snapshot"
        );
        assert_eq!(model.snapshot(), before);
        assert_eq!(project.open_model(file_name).unwrap().name(), "missing");
        model.save().unwrap();

        assert!(!clone.is_in_memory());
        assert!(!clone.is_dirty());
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
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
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
        let wire = model.connections()[0].clone();
        assert_eq!(wire.source_component(), &renamed);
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
            .add_connection(
                ConnectionEndpoint::new(first.clone(), output.clone()),
                ConnectionEndpoint::new(second.clone(), input.clone()),
            )
            .unwrap();
        model
            .add_connection(
                ConnectionEndpoint::new(second.clone(), output.clone()),
                ConnectionEndpoint::new(third.clone(), input.clone()),
            )
            .unwrap();
        model
            .add_connection(
                ConnectionEndpoint::new(third, output),
                ConnectionEndpoint::new(first, input),
            )
            .unwrap();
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
        assert!(model.validate(FileValidationMode::Structure).is_empty());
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
        if let constant::ForegroundDecorationKind::Text(text) = updated.kind() {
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
            (
                Vec::new(),
                "fg",
                "design_model_foreground_decoration_not_found",
            ),
            (
                vec![fg.clone()],
                "missing",
                "design_model_foreground_decoration_not_found",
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
            (
                Vec::new(),
                "bg",
                "design_model_background_decoration_not_found",
            ),
            (
                vec![bg.clone()],
                "missing",
                "design_model_background_decoration_not_found",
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

    #[test]
    fn copying_a_model_to_another_project_preserves_edits_until_saved() {
        let source_directory = TestDirectory::new();
        let target_directory = TestDirectory::new();
        let source_project = source_directory.project();
        let target_project = target_directory.project();
        let name = Utf8Path::new("example.hxm");
        let source = source_project.open_model(name).unwrap();
        source.set_name("Unsaved model copy");
        let before = source.snapshot();
        let original_destination = fs::read(target_project.models_dir().join(name)).unwrap();
        let target_name = target_project
            .shared_string_store()
            .launder("Unsaved model copy");

        let copy = source.copy_to_project(&target_project, name).unwrap();
        assert!(copy.is_in_memory());
        assert!(copy.is_dirty());
        assert_eq!(copy.file_path(), target_project.models_dir().join(name));
        assert_eq!(copy.snapshot(), before);
        assert_eq!(copy.source_hash(), source.source_hash());
        assert!(copy.name().ptr_eq(&target_name));
        assert!(!source.name().ptr_eq(&target_name));
        assert_eq!(fs::read(copy.file_path()).unwrap(), original_destination);

        copy.set_author("Target author");
        assert_eq!(source.snapshot(), before);
        copy.save().unwrap();
        assert!(!copy.is_in_memory());
        assert!(!copy.is_dirty());
        assert!(source.is_dirty());
        let saved = target_project.open_model(name).unwrap();
        assert_eq!(saved.name(), "Unsaved model copy");
        assert_eq!(saved.author(), "Target author");
        assert_eq!(source_project.open_model(name).unwrap().name(), "Example");
    }

    #[test]
    fn copying_a_model_rejects_an_invalid_destination_filename() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let source = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let invalid = Utf8Path::new("subdir/example.hxm");
        assert_eq!(
            source.copy_to_project(&project, invalid).unwrap_err(),
            validate_file_name(invalid).unwrap_err()
        );
    }

    #[test]
    fn model_fork_save_as_rebinds_subsequent_saves() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let current_name = Utf8Path::new("example.hxm");
        let mut source = project.open_model(current_name).unwrap();
        for (name, key) in [
            ("nested/copy.hxm", "files_invalid_file_name"),
            ("copy.hxc", "files_invalid_file_name"),
        ] {
            let errors = source.save_as(Utf8Path::new(name)).unwrap_err();
            assert!(
                errors
                    .iter()
                    .any(|error| error.translate_data().message_key() == key)
            );
        }

        let bytes = fs::read(source.file_path()).unwrap();
        source.set_name("Before fork");
        source
            .add_component(test_component(
                &source,
                component_key!("child").into(),
                Position::new(0, 0),
            ))
            .unwrap();
        let name = Utf8Path::new("copy.hxm");
        let destination = project.models_dir().join(name);
        let mut fork = source.fork();
        assert_eq!(fork.snapshot(), source.snapshot());
        assert_eq!(fork.source_hash(), source.source_hash());
        assert_eq!(fork.file_path(), source.file_path());
        assert!(!destination.exists());
        source.set_name("Source only");
        fork.set_name("Fork only");
        fork.remove_component(&component_key!("child").into())
            .unwrap();
        assert_eq!(source.components().len(), 1);

        let blocked = Utf8Path::new("blocked.hxm");
        fs::create_dir(project.models_dir().join(blocked)).unwrap();
        assert!(fork.save_as(blocked).is_err());
        assert_eq!(fork.file_path(), source.file_path());

        fs::write(&destination, MODEL).unwrap();
        assert_eq!(project.open_model(name).unwrap().name(), "Example");
        fork.save_as(name).unwrap();
        let saved_fork_hash = ModelFile::from(&fork.snapshot()).file_hash();
        assert_eq!(project.open_model(name).unwrap().name(), "Fork only");
        assert_eq!(fork.file_path(), destination);
        assert_eq!(fork.source_hash(), saved_fork_hash);
        assert_ne!(fork.source_hash(), source.source_hash());
        assert_eq!(source.file_path(), project.models_dir().join(current_name));
        assert_eq!(source.name(), "Source only");
        assert_eq!(fs::read(source.file_path()).unwrap(), bytes);

        fork.set_name("Saved again");
        fork.save().unwrap();
        assert_eq!(
            fork.source_hash(),
            ModelFile::from(&fork.snapshot()).file_hash()
        );
        assert_ne!(fork.source_hash(), saved_fork_hash);
        assert_eq!(fs::read(source.file_path()).unwrap(), bytes);
        source.save_as(current_name).unwrap();
        assert_eq!(
            project.open_model(current_name).unwrap().name(),
            "Source only"
        );
        assert_eq!(project.open_model(name).unwrap().name(), "Saved again");
    }

    #[test]
    fn model_save_as_detaches_existing_clones_only_on_success() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let original_name = Utf8Path::new("example.hxm");
        let copy_name = Utf8Path::new("copy.hxm");
        let original = project.open_model(original_name).unwrap();
        let mut copy = original.clone();
        assert!(!original.is_in_memory());
        assert!(!original.is_dirty());
        let initial_name = original.name();
        original.set_name("Unsaved model rename");
        assert!(copy.is_dirty());
        original.set_name(initial_name);
        assert!(!copy.is_dirty());

        let blocked = Utf8Path::new("blocked.hxm");
        fs::create_dir(project.models_dir().join(blocked)).unwrap();
        original.set_name("Before failed save as");
        assert!(copy.save_as(blocked).is_err());
        assert!(copy.is_dirty());
        assert_eq!(copy.file_path(), original.file_path());
        copy.set_name("After failed save as");
        assert_eq!(original.name(), "After failed save as");

        original.set_name("Before save as");
        copy.save_as(copy_name).unwrap();
        assert!(original.is_dirty());
        assert!(!copy.is_in_memory());
        assert!(!copy.is_dirty());
        assert_eq!(
            project.open_model(copy_name).unwrap().name(),
            "Before save as"
        );
        assert_eq!(
            copy.source_hash(),
            ModelFile::from(&copy.snapshot()).file_hash()
        );
        assert_ne!(copy.source_hash(), original.source_hash());
        assert_eq!(
            original.file_path(),
            project.models_dir().join(original_name)
        );

        copy.set_name("Copy only");
        assert_eq!(original.name(), "Before save as");
        original.set_name("Original only");
        assert_eq!(copy.name(), "Copy only");
    }

    #[test]
    fn validation_evaluates_globals_and_reports_each_failing_immediate_instance() {
        use hrafnix_datastore::definition::NumberDefinition;
        use hrafnix_datastore::frozen::ParameterObjectFrozen;
        use hrafnix_domain::Icon;
        use hrafnix_domain::constant::{Dimension, GuiMetadata, Rotation};
        use hrafnix_domain::source::ComponentSource;
        use hrafnix_keys::{parameter_key, variable_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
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
        let mut globals = model.global_settings().thaw();
        globals
            .edit_item("g_stop_time", |item| {
                item.get_mut_number_with_units()
                    .unwrap()
                    .set("v_output + 1.0");
                Ok(())
            })
            .unwrap();
        model.set_global_settings(&globals.freeze());
        let child = |id, position, expression| {
            ComponentInstance::new(
                id,
                ComponentSource::File {
                    path: "child.hxc".into(),
                },
                model.metadata(),
                position,
                Rotation::Degrees0,
                GuiMetadata::new(Dimension::new(20, 20), Icon::File("child.svg".into())),
                Vec::new(),
                ParameterObjectFrozen::new(
                    ParameterObjectDefinition::builder()
                        .with(
                            parameter_key!("p_scale"),
                            NumberDefinition::new_with_default("Scale", expression),
                        )
                        .finish(),
                ),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
                Vec::new(),
            )
        };
        model
            .add_component(child(
                component_key!("valid").into(),
                Position::new(50, 0),
                "g_stop_time + v_output + p_input",
            ))
            .unwrap();
        assert!(model.validate(FileValidationMode::Full).is_empty());

        for id in [component_key!("first"), component_key!("second")] {
            model
                .add_component(child(id.into(), Position::new(0, 0), "g_stop_time / 0.0"))
                .unwrap();
        }

        let structure = model.validate(FileValidationMode::Structure);
        assert!(structure.has_errors());
        assert!(
            structure.iter().all(|message| {
                message.translate_data().message_key() == "files_canvas_overlap"
            })
        );
        let expressions = model.validate(FileValidationMode::Expression);
        assert!(expressions.has_errors());
        assert!(
            expressions
                .iter()
                .all(|message| message.category() == MessageCategory::ExpressionEvaluation)
        );
        let diagnostics = model.validate(FileValidationMode::Full);
        assert!(diagnostics.has_errors());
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

    #[test]
    fn validation_keeps_identical_errors_from_two_files_separate() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let first = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let second = project.open_model(Utf8Path::new("other.hxm")).unwrap();
        for model in [&first, &second] {
            model.set_components(vec![
                test_component(model, component_key!("first").into(), Position::new(0, 0)),
                test_component(model, component_key!("second").into(), Position::new(0, 0)),
            ]);
        }

        let mut combined = first.validate(FileValidationMode::Save);
        combined.extend(second.validate(FileValidationMode::Save));

        assert_eq!(combined.len(), 2);
        for (diagnostic, model) in combined.iter().zip([&first, &second]) {
            assert_eq!(
                diagnostic.translate_data().message_key(),
                "files_canvas_overlap"
            );
            assert_eq!(
                diagnostic.file_path(),
                Some(&Path::new(model.file_path().as_str()))
            );
            assert_eq!(diagnostic.occurrence_count(), 1);
        }
    }

    #[test]
    fn check_component_sources_keeps_identical_errors_from_two_files_separate() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let first = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let second = project.open_model(Utf8Path::new("other.hxm")).unwrap();
        for model in [&first, &second] {
            model.set_components(vec![test_component(
                model,
                component_key!("pump").into(),
                Position::new(0, 0),
            )]);
        }

        let mut combined = first.check_component_sources().unwrap_err();
        combined.extend(second.check_component_sources().unwrap_err());

        assert_eq!(combined.len(), 2);
        for (diagnostic, model) in combined.iter().zip([&first, &second]) {
            assert_eq!(
                diagnostic.file_path(),
                Some(&Path::new(model.file_path().as_str()))
            );
            assert_eq!(diagnostic.object_path(), Some(&Path::new("pump")));
            assert_eq!(diagnostic.occurrence_count(), 1);
        }
    }

    #[test]
    fn save_validation_allows_unconnected_required_ports_but_rejects_write_errors() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let mut required: editable::ComponentInstance =
            test_component(&model, component_key!("first").into(), Position::new(0, 0)).into();
        required.ports_mut()[0].set_required(true);
        model.set_components(vec![required.into()]);
        model.set_connections(Vec::new());

        assert!(model.validate(FileValidationMode::Save).is_empty());
        assert!(model.validate(FileValidationMode::Structure).has_errors());

        model
            .add_component(test_component(
                &model,
                component_key!("overlap").into(),
                Position::new(0, 0),
            ))
            .unwrap();
        let errors = model.validate(FileValidationMode::Save);
        assert!(errors.has_errors());
        assert!(
            errors.iter().all(|message| {
                message.translate_data().message_key() == "files_canvas_overlap"
            })
        );
    }

    #[test]
    fn file_name_tracks_open_and_save_as() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let mut model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        assert_eq!(model.file_name(), Utf8Path::new("example.hxm"));
        model.save_as(Utf8Path::new("renamed.hxm")).unwrap();
        assert_eq!(model.file_name(), Utf8Path::new("renamed.hxm"));
        assert_eq!(
            model.file_path(),
            project.models_dir().join("renamed.hxm").as_path()
        );
    }

    #[test]
    fn reload_reads_external_disk_changes_and_preserves_state_on_error() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let clone = model.clone();
        model.set_name("Local unsaved edit");
        assert!(model.is_dirty());

        // Write an external change directly to disk via a separate handle/project.
        project.save().unwrap();
        let external_project = Project::open(project.working_directory().to_owned()).unwrap();
        let external = external_project
            .open_model(Utf8Path::new("example.hxm"))
            .unwrap();
        external.set_name("External disk update");
        external.save().unwrap();

        let original_hash = model.source_hash();
        model.reload().unwrap();
        let reloaded_hash = ModelFile::from(&model.snapshot()).file_hash();
        assert_ne!(reloaded_hash, original_hash);
        assert_eq!(model.source_hash(), reloaded_hash);
        assert_eq!(clone.source_hash(), reloaded_hash);
        assert_eq!(model.name(), "External disk update");
        assert_eq!(clone.name(), "External disk update");
        assert!(!model.is_in_memory());
        assert!(!model.is_dirty());

        // Failing reload (missing file for an unsaved draft) leaves state intact.
        let draft = project.open_model(Utf8Path::new("unsaved.hxm")).unwrap();
        let draft_hash = draft.source_hash();
        draft.set_name("Draft name");
        assert!(draft.reload().is_err());
        assert_eq!(draft.name(), "Draft name");
        assert_eq!(draft.source_hash(), draft_hash);
        assert!(draft.is_in_memory());
        assert!(draft.is_dirty());
    }

    #[test]
    fn builtin_instance_refresh_rebuilds_from_registry_and_prunes_removed_port_wires() {
        use hrafnix_domain::constant::{ConnectionLine, Rotation};
        use hrafnix_domain::project::{PackageVersion, ProjectPackage};
        use hrafnix_domain::source::ComponentSource;
        use hrafnix_keys::{builtin_component_key, project_key};

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let template = test_component(
            &model,
            component_key!("template").into(),
            Position::new(0, 0),
        );
        let peer = test_component(&model, component_key!("peer").into(), Position::new(40, 0));
        let stale_port = template.ports()[0].clone();
        let peer_in = peer.ports()[1].clone();
        let make_instance = |id: ComponentKey, source: ComponentSource| {
            ComponentInstance::new(
                id,
                source,
                template.metadata().clone(),
                Position::new(3, 7),
                Rotation::Degrees90,
                template.gui_metadata().clone(),
                vec![stale_port.clone()],
                template.parameters().clone(),
                template.variables().clone(),
                template.constraints().clone(),
                template.required_port_groups().to_vec(),
            )
        };
        let stale_builtin = make_instance(
            component_key!("gain").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("signal", "gain", 1).into(),
            },
        );
        let unknown_builtin = make_instance(
            component_key!("unknown").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("builtin", "unknown", 1).into(),
            },
        );
        let external = make_instance(
            component_key!("external").into(),
            ComponentSource::ExternalFile {
                package: ProjectPackage::new(project_key!("dep").into(), PackageVersion::new()),
                path: Utf8PathBuf::from("ext.hxc"),
            },
        );
        let broken_wire = Connection::from_endpoints(
            ConnectionEndpoint::new(stale_builtin.id().clone(), stale_port.id().clone()),
            ConnectionEndpoint::new(peer.id().clone(), peer_in.id().clone()),
            ConnectionLine::new(Vec::new()),
        );
        model.set_components(vec![
            stale_builtin.clone(),
            unknown_builtin.clone(),
            external.clone(),
            peer,
        ]);
        model.set_connections(vec![broken_wire.clone()]);

        let before = model.snapshot();
        let unresolved = model.refresh_instance(external.id()).unwrap_err();
        assert_eq!(
            unresolved.translate_data().message_key(),
            "design_instance_external_source_unresolved"
        );
        let missing = model.refresh_instance(unknown_builtin.id()).unwrap_err();
        assert_eq!(
            missing.translate_data().message_key(),
            "design_instance_builtin_source_missing"
        );
        assert_eq!(model.snapshot(), before);

        let removed = model.refresh_instance(stale_builtin.id()).unwrap();
        assert_eq!(removed, vec![broken_wire]);
        assert_eq!(model.connections(), Vec::new());
        let refreshed = model.component(stale_builtin.id()).unwrap();
        assert_eq!(refreshed.position(), stale_builtin.position());
        assert_eq!(refreshed.rotation(), stale_builtin.rotation());
        model.set_components(vec![refreshed]);
        assert!(model.check_component_sources().is_ok());
    }

    #[test]
    fn set_global_settings_reconciles_to_canonical_schema_across_save_and_reload() {
        use hrafnix_datastore::definition::NumberDefinition;
        use hrafnix_keys::global_key;

        let directory = TestDirectory::new();
        let project = directory.project();
        let model = project.open_model(Utf8Path::new("example.hxm")).unwrap();
        let non_canonical = GlobalObjectFrozen::new(
            GlobalObjectDefinition::builder()
                .with(
                    global_key!("g_scale"),
                    NumberDefinition::new_with_default("Scale", "2.0"),
                )
                .finish(),
        );
        model.set_global_settings(&non_canonical);
        assert!(!model.global_settings().contains_key("g_scale"));
        assert!(model.global_settings().contains_key("g_stop_time"));

        let saved_settings = model.global_settings();
        model.save().unwrap();
        model.reload().unwrap();
        assert_eq!(model.global_settings(), saved_settings);
    }
}
