use crate::common;
use crate::edit::{self, DocumentEdit, DocumentFields, Edit};
pub use crate::instance_edit::ComponentEditError;
use crate::instance_edit::{instantiate_builtin, set_parameters};
use crate::instance_refresh::{commit_refresh, connection_removals, refreshed_instance};
use crate::project::{Project, ProjectData};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_domain::constant;
use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, ConnectionEndpoint, ConnectionLine,
    ForegroundDecoration, GuiMetadata, InterfaceComponent, Metadata, Port, Position, Rotation,
    Translations,
};
use hrafnix_domain::editable;
use hrafnix_domain::source::ComponentSource;
use hrafnix_domain::{Icon, MINIMUM_COMPONENT_SIZE, minimum_version::MinimumVersion};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::formats::component::component_file_exists;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_shareable_string::{ShareableString, SharedStringStore, SharedStringTranslationMap};
use hrafnix_validation::file_level_validation::{FileValidationMode, validate_component_snapshot};
use parking_lot::{Mutex, RwLock};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Shared user-component snapshots, with an independent lock for each editable field.
#[derive(Debug, Clone)]
pub(crate) struct ComponentData {
    /// Serializes edits, coherent snapshots, and saves across clones.
    edits: Arc<Mutex<()>>,
    /// Validated local filename used for persistence.
    file_name: Arc<Utf8PathBuf>,
    /// Resources owned by the containing project.
    project_data: ProjectData,
    /// Absolute destination path; it may not exist yet for an unsaved copy.
    file_path: Arc<Utf8PathBuf>,
    /// Local provenance used by snapshots and generated instances.
    source: Arc<ComponentSource>,
    /// Last loaded, saved, or initial file hash.
    source_hash: Arc<RwLock<[u8; 32]>>,
    /// Editable snapshot at the last successful load or save, if any.
    saved_snapshot: Arc<RwLock<Option<Arc<constant::Component>>>>,
    /// Last loaded, saved, or initial external-interface hash.
    source_interface_hash: Arc<RwLock<[u8; 32]>>,
    /// Last loaded, saved, or initial derived port requirements.
    source_required_port_groups: Arc<RwLock<Vec<Vec<PortKey>>>>,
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
    /// Declarative boolean constraints.
    constraint_definition: Arc<RwLock<ConstraintObjectDefinition>>,
}

impl ComponentData {
    /// Loads a local component or initializes an unsaved draft.
    pub(crate) fn open(project_data: ProjectData, file_name: &Utf8Path) -> Result<Self, Message> {
        let root = project_data.working_directory();
        if component_file_exists(root, file_name)? {
            let cached = project_data
                .file_cache()
                .read_component_file(root, file_name, None)?;
            return Ok(Self::from_file(
                project_data,
                file_name,
                cached.file(),
                false,
            ));
        }

        project_data
            .file_cache()
            .invalidate_component(root, file_name);
        let metadata = Metadata::new(
            file_name.file_stem().unwrap_or(file_name.as_str()).into(),
            "".into(),
            "".into(),
            MinimumVersion::CURRENT,
        );
        let source = ComponentSource::File {
            path: file_name.as_str().into(),
        };
        let gui_metadata = GuiMetadata::new(
            constant::Dimension::new(MINIMUM_COMPONENT_SIZE, MINIMUM_COMPONENT_SIZE),
            Icon::File("component.svg".into()),
        );
        let mut file =
            ComponentFile::try_from(&constant::Component::empty(metadata, source, gui_metadata))?;
        file.launder(project_data.shared_string_store());
        Ok(Self::from_file(project_data, file_name, &file, true))
    }

    /// Initializes editable state and source baselines from a component snapshot.
    fn from_file(
        project_data: ProjectData,
        file_name: &Utf8Path,
        file: &ComponentFile,
        in_memory: bool,
    ) -> Self {
        Self {
            edits: Arc::new(Mutex::new(())),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.components_dir().join(file_name)),
            source: Arc::new(file.source().clone()),
            source_hash: Arc::new(RwLock::new(file.file_hash())),
            saved_snapshot: Arc::new(RwLock::new((!in_memory).then(|| Arc::new(file.into())))),
            source_interface_hash: Arc::new(RwLock::new(file.interface_hash())),
            source_required_port_groups: Arc::new(RwLock::new(
                file.required_port_groups().to_vec(),
            )),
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
            constraint_definition: Arc::new(RwLock::new(file.constraint_definition().clone())),
            project_data,
        }
    }

    /// Copies coherent definition state into fresh locks within the same project.
    fn fork(&self) -> Self {
        let _edits = self.edits.lock();
        Self {
            edits: Arc::new(Mutex::new(())),
            file_name: Arc::clone(&self.file_name),
            project_data: self.project_data.clone(),
            file_path: Arc::clone(&self.file_path),
            source: Arc::clone(&self.source),
            source_hash: Arc::new(RwLock::new(self.source_hash())),
            saved_snapshot: Arc::new(RwLock::new(self.saved_snapshot.read().clone())),
            source_interface_hash: Arc::new(RwLock::new(self.source_interface_hash())),
            source_required_port_groups: Arc::new(RwLock::new(self.source_required_port_groups())),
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
            constraint_definition: Arc::new(RwLock::new(self.constraint_definition())),
        }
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
        let (mut snapshot, source_hash, source_interface_hash, mut source_required_port_groups) = {
            let _edits = self.edits.lock();
            (
                self.snapshot_locked(self.source().clone()),
                self.source_hash(),
                self.source_interface_hash(),
                self.source_required_port_groups(),
            )
        };
        snapshot.launder(store);
        for group in &mut source_required_port_groups {
            for key in group {
                key.launder(store);
            }
        }
        let mut source = ComponentSource::File {
            path: file_name.as_str().into(),
        };
        source.launder(store);
        Ok(Self {
            edits: Arc::new(Mutex::new(())),
            file_name: Arc::new(file_name.to_owned()),
            file_path: Arc::new(project_data.components_dir().join(file_name)),
            source: Arc::new(source),
            source_hash: Arc::new(RwLock::new(source_hash)),
            saved_snapshot: Arc::new(RwLock::new(None)),
            source_interface_hash: Arc::new(RwLock::new(source_interface_hash)),
            source_required_port_groups: Arc::new(RwLock::new(source_required_port_groups)),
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
            constraint_definition: Arc::new(RwLock::new(snapshot.constraint_definition().clone())),
            project_data,
        })
    }

    /// Returns the validated local filename under `components/`.
    pub(crate) fn file_name(&self) -> &Utf8Path {
        self.file_name.as_path()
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
    pub(crate) fn source_hash(&self) -> [u8; 32] {
        *self.source_hash.read()
    }

    /// Returns the loaded file's external-interface hash.
    pub(crate) fn source_interface_hash(&self) -> [u8; 32] {
        *self.source_interface_hash.read()
    }

    /// Returns a detached copy of the loaded file's derived requirements.
    pub(crate) fn source_required_port_groups(&self) -> Vec<Vec<PortKey>> {
        self.source_required_port_groups.read().clone()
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
        let _edits = self.edits.lock();
        *self.metadata.write() = metadata;
    }

    /// Returns the display name.
    pub(crate) fn name(&self) -> ShareableString {
        self.metadata.read().display_name().clone()
    }

    /// Updates the name without overwriting other metadata fields.
    pub(crate) fn set_name<S: Into<ShareableString>>(&self, name: S) {
        let name = name.into();
        let _edits = self.edits.lock();
        common::update_metadata(
            &mut self.metadata.write(),
            self.shared_string_store(),
            |metadata| {
                metadata.set_display_name(name);
            },
        );
    }

    /// Returns the description.
    pub(crate) fn description(&self) -> ShareableString {
        self.metadata.read().description().clone()
    }

    /// Updates the description without overwriting other metadata fields.
    pub(crate) fn set_description<S: Into<ShareableString>>(&self, description: S) {
        let description = description.into();
        let _edits = self.edits.lock();
        common::update_metadata(
            &mut self.metadata.write(),
            self.shared_string_store(),
            |metadata| {
                metadata.set_description(description);
            },
        );
    }

    /// Returns the author.
    pub(crate) fn author(&self) -> ShareableString {
        self.metadata.read().author().clone()
    }

    /// Updates the author without overwriting other metadata fields.
    pub(crate) fn set_author<S: Into<ShareableString>>(&self, author: S) {
        let author = author.into();
        let _edits = self.edits.lock();
        common::update_metadata(
            &mut self.metadata.write(),
            self.shared_string_store(),
            |metadata| {
                metadata.set_author(author);
            },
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
        let _edits = self.edits.lock();
        *self.gui_metadata.write() = metadata;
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
        let _edits = self.edits.lock();
        *self.ports.write() = ports;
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
        let _edits = self.edits.lock();
        self.replace_port(&mut self.ports.write(), port)
    }

    /// Replaces an exposed port while preserving its stored `required` flag.
    fn replace_port(&self, ports: &mut [Port], port: Port) -> Result<(), Message> {
        let index = common::port_index(ports, port.id())?;
        let existing = ports
            .get_mut(index)
            .ok_or_else(|| common::port_not_found(port.id()))?;
        let mut edited: editable::Port = port.into();
        edited.set_required(existing.required());
        let mut updated: Port = edited.into();
        updated.launder(self.shared_string_store());
        *existing = updated;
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
            "design_component_foreground_decoration_not_found",
        )?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "design_component_foreground_decoration_not_found")
        })
    }

    /// Inserts one foreground decoration without colliding with any document object ID.
    pub(crate) fn add_foreground_decoration(
        &self,
        mut decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
    }

    /// Replaces only the foreground decoration matching the snapshot's ID.
    pub(crate) fn update_foreground_decoration(
        &self,
        decoration: ForegroundDecoration,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
        common::update_decoration(
            &mut self.foreground_decorations.write(),
            decoration,
            self.shared_string_store(),
            "design_component_foreground_decoration_not_found",
        )
    }

    /// Renames a foreground decoration without colliding with any document object ID.
    pub(crate) fn rename_foreground_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        let _edits = self.edits.lock();
        let mut foreground = self.foreground_decorations.write();
        let background = self.background_decorations.read();
        let components = self.components.read();
        let interfaces = self.interface_components.read();
        let index = common::decoration_index(
            &foreground,
            id,
            "design_component_foreground_decoration_not_found",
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
            common::decoration_not_found(id, "design_component_foreground_decoration_not_found")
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
        let _edits = self.edits.lock();
        common::remove_decoration(
            &mut self.foreground_decorations.write(),
            id,
            "design_component_foreground_decoration_not_found",
        )
    }

    /// Publishes interned constant foreground decorations.
    pub(crate) fn set_foreground_decorations(&self, mut decorations: Vec<ForegroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        let _edits = self.edits.lock();
        *self.foreground_decorations.write() = decorations;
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
            "design_component_background_decoration_not_found",
        )?;
        decorations.get(index).cloned().ok_or_else(|| {
            common::decoration_not_found(id, "design_component_background_decoration_not_found")
        })
    }

    /// Inserts one background decoration without colliding with any document object ID.
    pub(crate) fn add_background_decoration(
        &self,
        mut decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
    }

    /// Replaces only the background decoration matching the snapshot's ID.
    pub(crate) fn update_background_decoration(
        &self,
        decoration: BackgroundDecoration,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
        common::update_decoration(
            &mut self.background_decorations.write(),
            decoration,
            self.shared_string_store(),
            "design_component_background_decoration_not_found",
        )
    }

    /// Renames a background decoration without colliding with any document object ID.
    pub(crate) fn rename_background_decoration<S: Into<ShareableString>>(
        &self,
        id: &str,
        new_id: S,
    ) -> Result<(), Message> {
        let new_id = new_id.into();
        let _edits = self.edits.lock();
        let foreground = self.foreground_decorations.read();
        let mut background = self.background_decorations.write();
        let components = self.components.read();
        let interfaces = self.interface_components.read();
        let index = common::decoration_index(
            &background,
            id,
            "design_component_background_decoration_not_found",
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
            common::decoration_not_found(id, "design_component_background_decoration_not_found")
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
        let _edits = self.edits.lock();
        common::remove_decoration(
            &mut self.background_decorations.write(),
            id,
            "design_component_background_decoration_not_found",
        )
    }

    /// Publishes interned constant background decorations.
    pub(crate) fn set_background_decorations(&self, mut decorations: Vec<BackgroundDecoration>) {
        for decoration in &mut decorations {
            decoration.launder(self.shared_string_store());
        }
        let _edits = self.edits.lock();
        *self.background_decorations.write() = decorations;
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
        let _edits = self.edits.lock();
        *self.components.write() = components;
    }

    /// Returns one detached nested instance.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous instance identifiers.
    pub(crate) fn component(&self, id: &ComponentKey) -> Result<ComponentInstance, Message> {
        let components = self.components.read();
        let index =
            common::component_index(&components, id, "design_component_instance_not_found")?;
        components
            .get(index)
            .cloned()
            .ok_or_else(|| common::component_not_found(id, "design_component_instance_not_found"))
    }

    /// Updates only the nested instance matching the constant snapshot's identifier.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous identifiers without modifying state.
    pub(crate) fn update_component(&self, component: ComponentInstance) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let mut components = self.components.write();
        let interfaces = self.interface_components.read();
        let mut connections = self.connections.write();
        let index = self.replace_instance(&mut components, &interfaces, component)?;
        if let Some(updated) = components.get(index) {
            common::remove_dangling_connections(&mut connections, updated);
        }
        Ok(())
    }

    /// Edits only the identified instance's parameters under the document edit lock.
    fn set_component_parameters(
        &self,
        id: &ComponentKey,
        parameters: BTreeMap<String, String>,
    ) -> Result<(), ComponentEditError> {
        let _edits = self.edits.lock();
        let mut components = self.components.write();
        let interfaces = self.interface_components.read();
        let index = Self::removable_instance_index(&components, &interfaces, id)?;
        let instance = components.get_mut(index).ok_or_else(|| {
            common::component_not_found(id, "design_component_instance_not_found")
        })?;
        set_parameters(instance, parameters, self.shared_string_store())
    }

    /// Refreshes a nested instance from its local file or registered built-in under the edit lock.
    fn refresh_instance(&self, id: &ComponentKey) -> Result<Vec<Connection>, Message> {
        let _edits = self.edits.lock();
        let missing = || common::component_not_found(id, "design_component_instance_not_found");
        let (index, current) = {
            let instances = self.components.read();
            let interfaces = self.interface_components.read();
            let index = Self::removable_instance_index(&instances, &interfaces, id)?;
            let current = instances.get(index).cloned().ok_or_else(missing)?;
            (index, current)
        };
        let replacement = refreshed_instance(self.project_data.working_directory(), &current)?;
        let mut instances = self.components.write();
        let interfaces = self.interface_components.read();
        let ports = self.ports.read();
        let mut connections = self.connections.write();
        let removals = connection_removals(
            &instances,
            &interfaces,
            &ports,
            &connections,
            &current,
            &replacement,
        );
        let current = instances.get_mut(index).ok_or_else(missing)?;
        Ok(commit_refresh(
            current,
            &mut connections,
            removals,
            replacement,
            self.shared_string_store(),
        ))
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
            common::component_not_found(component.id(), "design_component_instance_not_found")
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
        let _edits = self.edits.lock();
        *self.interface_components.write() = interfaces;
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
        interface: InterfaceComponent,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
        self.update_interface_locked(interface, None)
    }

    /// Rebinds the interface and its incident wires while holding the document edit lock.
    fn update_interface_locked(
        &self,
        mut interface: InterfaceComponent,
        baseline: Option<InterfaceComponent>,
    ) -> Result<(), Message> {
        let components = self.components.read();
        let mut interfaces = self.interface_components.write();
        let index = Self::checked_interface_index(&components, &interfaces, interface.id())?;
        let existing = interfaces
            .get(index)
            .ok_or_else(|| common::interface_component_not_found(interface.id()))?;
        if let Some(baseline) = baseline {
            let path = Path::new("interface_components").with_segment(baseline.id().as_str());
            interface = edit::merge_interface(
                existing,
                &Edit {
                    baseline,
                    proposed: interface,
                },
                &path,
            )?;
            if interface == *existing {
                return Ok(());
            }
        }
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
    }

    /// Checks and applies a detached edit under the document edit lock.
    fn commit_edit(&self, edit: DocumentEdit) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let store = self.shared_string_store();
        DocumentFields {
            constraints: &self.constraint_definition,
            translations: &self.translations,
            foreground: &self.foreground_decorations,
            background: &self.background_decorations,
            missing_foreground: "design_component_foreground_decoration_not_found",
            missing_background: "design_component_background_decoration_not_found",
            store,
        }
        .commit(
            edit,
            |edit| {
                edit::commit_instance(&mut self.components.write(), edit, store, |values, id| {
                    Self::removable_instance_index(values, &self.interface_components.read(), id)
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

    /// Merges GUI fields independently under the document edit lock.
    fn commit_gui_edit(&self, edit: &Edit<GuiMetadata>) -> Result<(), Message> {
        if edit.baseline == edit.proposed {
            return Ok(());
        }
        let _edits = self.edits.lock();
        let mut current = self.gui_metadata.write();
        let merged = edit::merge_gui(&current, edit)?;
        if *current != merged {
            *current = merged;
        }
        Ok(())
    }

    /// Merges exposed port fields, keeping the current derived required flag.
    fn commit_port_edit(&self, edit: &Edit<Port>) -> Result<(), Message> {
        if edit.baseline == edit.proposed {
            return Ok(());
        }
        let _edits = self.edits.lock();
        let id = edit.baseline.id();
        let path = Path::new("ports").with_segment(id.as_str());
        if id != edit.proposed.id() {
            return Err(edit::conflict(&path));
        }
        let mut ports = self.ports.write();
        let index = common::port_index(&ports, id)?;
        let current = ports
            .get_mut(index)
            .ok_or_else(|| common::port_not_found(id))?;
        let mut merged = edit::merge_port(current, edit, &path)?;
        if *current != merged {
            merged.launder(self.shared_string_store());
            *current = merged;
        }
        Ok(())
    }

    /// Merges interface fields and rewrites wires only if the port binding changed.
    fn commit_interface_edit(&self, edit: Edit<InterfaceComponent>) -> Result<(), Message> {
        if edit.baseline == edit.proposed {
            return Ok(());
        }
        let _edits = self.edits.lock();
        if edit.baseline.id() != edit.proposed.id() {
            return Err(edit::conflict(
                &Path::new("interface_components").with_segment(edit.baseline.id().as_str()),
            ));
        }
        self.update_interface_locked(edit.proposed, Some(edit.baseline))
    }

    /// Returns detached internal connections.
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
            "design_component_connection_not_found",
        )?;
        connections.get(index).cloned().ok_or_else(|| {
            common::connection_endpoint_error(
                source,
                destination,
                "design_component_connection_not_found",
            )
        })
    }

    /// Publishes interned constant internal connections.
    pub(crate) fn set_connections(&self, mut connections: Vec<Connection>) {
        for connection in &mut connections {
            connection.launder(self.shared_string_store());
        }
        let _edits = self.edits.lock();
        *self.connections.write() = connections;
    }

    /// Validates both endpoints and atomically appends a non-duplicate connection.
    ///
    /// # Errors
    ///
    /// Rejects missing or ambiguous endpoints and duplicate pairs.
    pub(crate) fn add_connection(
        &self,
        source: ConnectionEndpoint,
        destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
        self.validate_connection_endpoints(&source, &destination)?;
        let connection =
            Connection::from_endpoints(source, destination, ConnectionLine::new(Vec::new()));
        common::add_connection(
            &mut self.connections.write(),
            connection,
            self.shared_string_store(),
        )
    }

    /// Resolves both endpoints while the caller holds the component's edit lock.
    fn validate_connection_endpoints(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<(), Message> {
        let components = self.components.read();
        let interfaces = self.interface_components.read();
        let ports = self.ports.read();
        for endpoint in [source, destination] {
            common::validate_connection_endpoint(
                &components,
                &interfaces,
                &ports,
                endpoint.component(),
                endpoint.port(),
                "design_component_instance_not_found",
            )?;
        }
        Ok(())
    }

    /// Validates and reconnects a wire under a single edit lock.
    fn set_connection_endpoints(
        &self,
        original_source: &ConnectionEndpoint,
        original_destination: &ConnectionEndpoint,
        new_source: ConnectionEndpoint,
        new_destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
        self.validate_connection_endpoints(&new_source, &new_destination)?;
        common::set_connection_endpoints(
            &mut self.connections.write(),
            original_source,
            original_destination,
            new_source,
            new_destination,
            "design_component_connection_not_found",
            self.shared_string_store(),
        )
    }

    /// Updates a route while holding the component's edit lock.
    fn set_connection_midpoints(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
        midpoints: Vec<constant::Position>,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let mut connections = self.connections.write();
        let connection = connections
            .iter_mut()
            .find(|connection| common::connection_matches(connection, source, destination))
            .ok_or_else(|| {
                common::connection_endpoint_error(
                    source,
                    destination,
                    "design_component_connection_not_found",
                )
            })?;
        *connection = Connection::from_endpoints(
            connection.source_endpoint().clone(),
            connection.destination_endpoint().clone(),
            ConnectionLine::new(midpoints),
        );
        Ok(())
    }

    /// Replaces a wire's endpoints and route atomically under the component's edit lock.
    fn update_connection(
        &self,
        original_source: &ConnectionEndpoint,
        original_destination: &ConnectionEndpoint,
        connection: Connection,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
            "design_component_connection_not_found",
            self.shared_string_store(),
        )
    }

    /// Removes and returns only the first directed endpoint match.
    ///
    /// # Errors
    ///
    /// Rejects missing connections without modifying state.
    pub(crate) fn remove_connection(
        &self,
        source: &ConnectionEndpoint,
        destination: &ConnectionEndpoint,
    ) -> Result<Connection, Message> {
        let _edits = self.edits.lock();
        common::remove_connection(
            &mut self.connections.write(),
            source,
            destination,
            "design_component_connection_not_found",
        )
    }

    /// Returns detached source-language and translation data.
    pub(crate) fn translations(&self) -> Translations {
        self.translations.read().clone()
    }

    /// Publishes interned constant translations.
    pub(crate) fn set_translations(&self, mut translations: Translations) {
        translations.launder(self.shared_string_store());
        let _edits = self.edits.lock();
        *self.translations.write() = translations;
    }

    /// Returns a detached parameter-definition snapshot.
    pub(crate) fn parameter_definition(&self) -> ParameterObjectDefinition {
        self.parameter_definition.read().clone()
    }

    /// Publishes an interned parameter-definition snapshot.
    pub(crate) fn set_parameter_definition(&self, mut definition: ParameterObjectDefinition) {
        definition.launder(self.shared_string_store());
        let _edits = self.edits.lock();
        *self.parameter_definition.write() = definition;
    }

    /// Returns a detached variable-definition snapshot.
    pub(crate) fn variable_definition(&self) -> VariableObjectDefinition {
        self.variable_definition.read().clone()
    }

    /// Publishes an interned variable-definition snapshot.
    pub(crate) fn set_variable_definition(&self, mut definition: VariableObjectDefinition) {
        definition.launder(self.shared_string_store());
        let _edits = self.edits.lock();
        *self.variable_definition.write() = definition;
    }

    /// Returns a detached constraint-definition snapshot.
    pub(crate) fn constraint_definition(&self) -> ConstraintObjectDefinition {
        self.constraint_definition.read().clone()
    }

    /// Publishes an interned constraint-definition snapshot.
    pub(crate) fn set_constraint_definition(&self, mut definition: ConstraintObjectDefinition) {
        definition.launder(self.shared_string_store());
        let _edits = self.edits.lock();
        *self.constraint_definition.write() = definition;
    }

    /// Returns a coherent snapshot of the current editing state.
    pub(crate) fn snapshot(&self) -> constant::Component {
        let _edits = self.edits.lock();
        self.snapshot_locked(self.source().clone())
    }

    /// Whether this editing state has no loaded or saved baseline.
    fn is_in_memory(&self) -> bool {
        self.saved_snapshot.read().is_none()
    }

    /// Compares the current editing state with its saved baseline.
    fn is_dirty(&self) -> bool {
        let _edits = self.edits.lock();
        self.saved_snapshot
            .read()
            .as_deref()
            .is_none_or(|saved| *saved != self.snapshot_locked(self.source().clone()))
    }

    /// Applies a complete snapshot to every editable field; callers hold the edit lock.
    fn apply_snapshot(&self, snapshot: &constant::Component) {
        *self.metadata.write() = snapshot.metadata().clone();
        *self.gui_metadata.write() = snapshot.gui_metadata().clone();
        *self.ports.write() = snapshot.ports().to_vec();
        *self.foreground_decorations.write() = snapshot.foreground_decorations().to_vec();
        *self.background_decorations.write() = snapshot.background_decorations().to_vec();
        *self.components.write() = snapshot.components().to_vec();
        *self.interface_components.write() = snapshot.interface_components().to_vec();
        *self.connections.write() = snapshot.connections().to_vec();
        *self.translations.write() = snapshot.translations().clone();
        *self.parameter_definition.write() = snapshot.parameter_definition().clone();
        *self.variable_definition.write() = snapshot.variable_definition().clone();
        *self.constraint_definition.write() = snapshot.constraint_definition().clone();
    }

    /// Restores the saved fields under the document edit lock.
    fn revert_to_last_save(&self) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let baseline = self.saved_snapshot.read();
        let saved = baseline.as_deref().ok_or_else(|| {
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "design_component_no_saved_snapshot",
            )
            .build()
        })?;
        self.apply_snapshot(saved);
        Ok(())
    }

    /// Replaces all editable fields from a constant snapshot, interning its strings.
    fn restore_snapshot(&self, snapshot: &constant::Component) {
        let mut snapshot = snapshot.clone();
        snapshot.launder(self.shared_string_store());
        let _edits = self.edits.lock();
        self.apply_snapshot(&snapshot);
    }

    /// Re-reads the component file from disk, refreshing the cache and saved baseline.
    fn reload(&self) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let root = self.project_data.working_directory();
        self.project_data
            .file_cache()
            .invalidate_component(root, &self.file_name);
        let cached =
            self.project_data
                .file_cache()
                .read_component_file(root, &self.file_name, None)?;
        let snapshot: constant::Component = cached.file().into();
        self.apply_snapshot(&snapshot);
        *self.source_hash.write() = cached.file().file_hash();
        *self.source_interface_hash.write() = cached.file().interface_hash();
        *self.source_required_port_groups.write() = cached.file().required_port_groups().to_vec();
        *self.saved_snapshot.write() = Some(Arc::new(snapshot));
        Ok(())
    }

    /// Captures all fields with the selected root provenance; callers hold the edit lock.
    fn snapshot_locked(&self, source: ComponentSource) -> constant::Component {
        constant::Component::new(
            self.metadata(),
            source,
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
            self.constraint_definition(),
        )
    }

    /// Saves a coherent current snapshot, deriving current required flags/groups.
    pub(crate) fn save(&self) -> Result<(), MessageCollector> {
        self.write_to(&self.file_name, self.source().clone())
    }

    /// Writes a snapshot under the given local filename and adopts it on success.
    fn save_as(&mut self, file_name: &Utf8Path) -> Result<(), MessageCollector> {
        hrafnix_files::formats::component::validate_file_name(file_name)?;
        let mut fork = self.fork();
        let mut source = ComponentSource::File {
            path: file_name.as_str().into(),
        };
        source.launder(fork.project_data.shared_string_store());
        fork.write_to(file_name, source.clone())?;
        fork.file_path = Arc::new(fork.project_data.components_dir().join(file_name));
        fork.file_name = Arc::new(file_name.to_owned());
        fork.source = Arc::new(source);
        *self = fork;
        Ok(())
    }

    /// Writes one coherent snapshot through the project's cache.
    fn write_to(
        &self,
        file_name: &Utf8Path,
        source: ComponentSource,
    ) -> Result<(), MessageCollector> {
        let _edits = self.edits.lock();
        let snapshot = self.snapshot_locked(source);
        let directory = self.project_data.components_dir();
        let scope = |errors: MessageCollector| {
            errors.with_file_path(&Path::new(directory.join(file_name).as_str()))
        };
        let file = ComponentFile::try_from(&snapshot)
            .map_err(|error| scope(MessageCollector::from(error)))?;
        if !directory.exists() {
            file.validate_for_write().map_err(scope)?;
            std::fs::create_dir_all(&directory).map_err(|error| {
                MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "files_io_error")
                    .with_params([("path".into(), directory.as_str().into())].into())
                    .with_extra_detail(Some(error.to_string().into()))
                    .build()
            })?;
        }
        let file_hash = file.file_hash();
        let interface_hash = file.interface_hash();
        let required_port_groups = file.required_port_groups().to_vec();
        self.project_data.file_cache().write_component_file(
            file,
            self.project_data.working_directory(),
            file_name,
        )?;
        *self.source_hash.write() = file_hash;
        *self.source_interface_hash.write() = interface_hash;
        *self.source_required_port_groups.write() = required_port_groups;
        *self.saved_snapshot.write() = Some(Arc::new(snapshot));
        Ok(())
    }

    /// Adds a single exposed port.
    fn add_port(&self, mut port: Port) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let mut ports = self.ports.write();
        common::ensure_port_id_available(&ports, port.id())?;
        Self::check_exposed_port(&port)?;
        port.launder(self.shared_string_store());
        ports.push(port);
        Ok(())
    }

    /// Renames an exposed port and updates its interface binding and wires.
    fn rename_port(&self, id: &PortKey, new_id: PortKey) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
    }

    /// Returns the removed port and discards any bound interface node and its incident wires.
    fn remove_port(&self, id: &PortKey) -> Result<Port, Message> {
        let _edits = self.edits.lock();
        let components = self.components.read();
        let mut interfaces = self.interface_components.write();
        let mut ports = self.ports.write();
        let index = common::port_index(&ports, id)?;
        if let Some(node) = Self::bound_interface(&interfaces, id)? {
            let node_index = Self::checked_interface_index(&components, &interfaces, node.id())?;
            let mut connections = self.connections.write();
            let removed = interfaces.remove(node_index);
            Self::remove_incident_connections(&mut connections, removed.id());
            Ok(ports.remove(index))
        } else {
            Ok(ports.remove(index))
        }
    }

    /// Renames a nested instance and updates its wires.
    fn rename_component(&self, id: &ComponentKey, mut new_id: ComponentKey) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
            common::component_not_found(id, "design_component_instance_not_found")
        })?;
        let mut connections = self.connections.write();
        new_id.launder(self.shared_string_store());
        let mut edited: editable::ComponentInstance = instance.clone().into();
        edited.set_id(new_id.clone());
        *instance = edited.into();
        common::rename_connection_node(&mut connections, id, &new_id);
        Ok(())
    }

    /// Adds an interface node bound to an existing port.
    fn add_interface_component(&self, mut interface: InterfaceComponent) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
    }

    /// Renames an interface node and updates its wires.
    fn rename_interface_component(
        &self,
        id: &ComponentKey,
        mut new_id: ComponentKey,
    ) -> Result<(), Message> {
        let _edits = self.edits.lock();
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
    }

    /// Returns the removed interface node and discards its incident wires.
    fn remove_interface_component(&self, id: &ComponentKey) -> Result<InterfaceComponent, Message> {
        let _edits = self.edits.lock();
        let components = self.components.read();
        let mut interfaces = self.interface_components.write();
        let index = Self::checked_interface_index(&components, &interfaces, id)?;
        let mut connections = self.connections.write();
        let removed = interfaces.remove(index);
        Self::remove_incident_connections(&mut connections, id);
        Ok(removed)
    }

    /// Inserts one nested instance, respecting the shared instance/interface namespace.
    pub(crate) fn add_component(&self, component: ComponentInstance) -> Result<(), Message> {
        let _edits = self.edits.lock();
        let interfaces = self.interface_components.read();
        self.insert_instance(&mut self.components.write(), &interfaces, component)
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
        let _edits = self.edits.lock();
        let interfaces = self.interface_components.read();
        let mut components = self.components.write();
        let index = Self::removable_instance_index(&components, &interfaces, id)?;
        let mut connections = self.connections.write();
        let removed = components.remove(index);
        Self::remove_incident_connections(&mut connections, id);
        Ok(removed)
    }

    /// Resolves an instance without accepting a collision with an interface node.
    fn removable_instance_index(
        components: &[ComponentInstance],
        interfaces: &[InterfaceComponent],
        id: &ComponentKey,
    ) -> Result<usize, Message> {
        let index = common::component_index(components, id, "design_component_instance_not_found")?;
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
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "files_duplicate_interface_component_port",
        )
        .with_param("key", port.as_str())
        .build()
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
        if port.port_type().is_multi_port() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "files_component_multi_port",
            )
            .with_params(
                [
                    ("port".into(), port.id().as_str().into()),
                    ("type".into(), port.port_type().as_str().into()),
                ]
                .into(),
            )
            .build());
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
            let rename_source = wire.source_component() == node && wire.source_port() == id;
            let rename_destination =
                wire.destination_component() == node && wire.destination_port() == id;
            if rename_source || rename_destination {
                let mut edited: editable::Connection = wire.clone().into();
                if rename_source {
                    edited.set_source_port(new_id.clone());
                }
                if rename_destination {
                    edited.set_destination_port(new_id.clone());
                }
                *wire = edited.into();
            }
        }
    }

    /// Removes incoming and outgoing connections of an instance.
    fn remove_incident_connections(connections: &mut Vec<Connection>, id: &ComponentKey) {
        connections
            .retain(|wire| wire.source_component() != id && wire.destination_component() != id);
    }
}

/// Authoring interface to a local `.hxc` component definition.
///
/// Clones share edits; each editable field has its own lock. Reads return detached
/// constant snapshots, never lock guards. Commands and coherent snapshots are serialized;
/// separate getter calls are not a transaction.
/// Use [`Self::copy_to_project`] for an independent editing handle.
///
/// Loading checks filenames and schema but does not run full semantic or canvas
/// validation, so invalid documents can be opened and repaired. Bulk `set_*` methods
/// publish snapshots without validating the document or repairing related fields.
/// Single-item commands check their documented preconditions, not the entire document.
/// Use [`Self::validate`] with [`FileValidationMode::Structure`] to check the document
/// structure. [`Self::save`] rejects write-scope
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
/// Source hashes and derived requirements describe the last loaded or saved snapshot
/// (updated by [`Self::save`], [`Self::save_as`], and [`Self::reload`]) or the initial
/// snapshot for an unsaved draft.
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
    /// Copies coherent state into an independently editable handle without accessing disk.
    ///
    /// The fork retains the current path and root provenance until saved elsewhere with
    /// [`Self::save_as`].
    #[must_use]
    pub fn fork(&self) -> Self {
        Self {
            data: self.data.fork(),
        }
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

    /// Runs the selected validation checks on one snapshot without touching disk.
    ///
    /// Expression checks evaluate parameter and variable defaults, declarative constraints,
    /// and immediate instances' parameter expressions, variables, and constraints in that
    /// order. If a stage fails, dependent stages are skipped. Referenced component sources
    /// are not loaded.
    ///
    /// Returns the collected diagnostics for the selected mode, attributed to this component's file.
    #[must_use]
    pub fn validate(&self, mode: FileValidationMode) -> MessageCollector {
        validate_component_snapshot(&self.snapshot(), mode)
            .with_file_path(&Path::new(self.file_path().as_str()))
    }

    /// Checks saved local definitions and registered built-ins against immediate nested instances.
    ///
    /// Reads local definitions directly from disk. Does not refresh instances or recurse.
    ///
    /// # Errors
    ///
    /// Reports missing or unreadable definitions, stale interfaces, and unresolved external
    /// sources, attributed to this component's file.
    pub fn check_component_sources(&self) -> Result<(), MessageCollector> {
        crate::source_checks::check_component_sources(
            self.data.project_data.working_directory(),
            &self.components(),
        )
        .map_err(|errors| errors.with_file_path(&Path::new(self.file_path().as_str())))
    }

    /// Atomically writes current state and refreshes the project's cache.
    ///
    /// Creates `components/` if necessary and replaces an existing destination
    /// without checking for external changes. Rejects write-scope semantic and canvas
    /// errors. Unlike full validation, saving allows unsatisfied required connections.
    ///
    /// # Errors
    ///
    /// Returns derivation, write-scope validation, or I/O errors.
    pub fn save(&self) -> Result<(), MessageCollector> {
        self.data.save()
    }

    /// Atomically writes current state to the given single `.hxc` filename in this project.
    ///
    /// The current filename is allowed. Uses the same validation and replacement rules as
    /// [`Self::save`]. Only on success does this handle detach its editable state from
    /// existing clones and adopt the new filename for its destination and root provenance.
    /// Nested sources, original hashes, and existing clones' destinations are unchanged.
    ///
    /// # Errors
    ///
    /// Returns filename, derivation, write-scope validation, or I/O errors.
    pub fn save_as(&mut self, file_name: &Utf8Path) -> Result<(), MessageCollector> {
        self.data.save_as(file_name)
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

    /// Updates numeric expressions on a nested instance without changing its connections.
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

    /// Opens a local component through the project's shared file cache, or starts an
    /// empty component in memory if the file is missing.
    pub(crate) fn open(project: &Project, file_name: &Utf8Path) -> Result<Self, Message> {
        Ok(Self {
            data: ComponentData::open(project.data().clone(), file_name)?,
        })
    }

    /// Returns whether this component was neither loaded from a file nor successfully saved.
    ///
    /// A draft or project copy is in memory until its first successful save,
    /// even if a file already exists at the intended destination.
    #[must_use]
    pub fn is_in_memory(&self) -> bool {
        self.data.is_in_memory()
    }

    /// Returns whether this component needs saving.
    ///
    /// True for an in-memory component or when the current snapshot differs from
    /// the last loaded or successfully saved editing state. Does not check
    /// for filesystem changes.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.data.is_dirty()
    }

    /// Returns the validated single `.hxc` filename under `components/`.
    #[must_use]
    pub fn file_name(&self) -> &Utf8Path {
        self.data.file_name()
    }

    /// Discards unsaved edits and restores the last loaded or successfully saved state.
    ///
    /// Updates all clones sharing this component without reading or writing its file.
    ///
    /// # Errors
    ///
    /// Returns a localized error without modifying an unsaved draft or project copy.
    pub fn revert_to_last_save(&self) -> Result<(), Message> {
        self.data.revert_to_last_save()
    }

    /// Restores all editable fields from a previously captured component snapshot without
    /// modifying the saved baseline or reading from disk.
    pub fn restore_snapshot(&self, snapshot: &constant::Component) {
        self.data.restore_snapshot(snapshot);
    }

    /// Re-reads the component file from disk, replacing current edits and refreshing
    /// the project's file cache, saved baseline, and source hashes/requirements across all clones.
    ///
    /// Does not modify editable state or the saved baseline if reading fails.
    ///
    /// # Errors
    ///
    /// Returns localized I/O or schema errors if the file is missing or cannot be read.
    pub fn reload(&self) -> Result<(), Message> {
        self.data.reload()
    }

    /// Returns the absolute destination, which may not exist yet for an unsaved draft or copy.
    #[must_use]
    pub fn file_path(&self) -> &Utf8Path {
        self.data.file_path()
    }

    /// Returns the root of the project that owns the component.
    #[must_use]
    pub fn project_directory(&self) -> &Utf8Path {
        self.data.project_data.working_directory()
    }

    /// Returns the local provenance used for snapshots and generated instances.
    #[must_use]
    pub fn source(&self) -> &ComponentSource {
        self.data.source()
    }

    /// Returns the last loaded, saved, or initial snapshot's file hash, updated by
    /// [`Self::save`], [`Self::save_as`], and [`Self::reload`].
    #[must_use]
    pub fn source_hash(&self) -> [u8; 32] {
        self.data.source_hash()
    }

    /// Returns the last loaded, saved, or initial external-interface hash, updated by
    /// [`Self::save`], [`Self::save_as`], and [`Self::reload`].
    #[must_use]
    pub fn source_interface_hash(&self) -> [u8; 32] {
        self.data.source_interface_hash()
    }

    /// Returns the last loaded, saved, or initial derived requirements, updated by
    /// [`Self::save`], [`Self::save_as`], and [`Self::reload`].
    #[must_use]
    pub fn source_required_port_groups(&self) -> Vec<Vec<PortKey>> {
        self.data.source_required_port_groups()
    }

    /// Returns the owning project's shared string store.
    #[must_use]
    pub const fn shared_string_store(&self) -> &SharedStringStore {
        self.data.shared_string_store()
    }

    /// Returns the owning project's translation catalog.
    #[must_use]
    pub const fn translation_map(&self) -> &SharedStringTranslationMap {
        self.data.project_data.translation_map()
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

    /// Removes and returns an exposed port.
    ///
    /// Any bound interface node and its incident wires are also removed but not returned.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous port or an ambiguous interface binding.
    pub fn remove_port(&self, id: &PortKey) -> Result<Port, Message> {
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
    /// Does not insert a port, rename an existing identifier, or change its stored `required` flag.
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

    /// Refreshes a nested instance from its saved local definition or registered built-in in one edit.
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

    /// Removes and returns an interface node, leaving the exposed port in place.
    ///
    /// Incident wires are also removed but not returned.
    ///
    /// # Errors
    ///
    /// Rejects a missing or ambiguous node.
    pub fn remove_interface_component(
        &self,
        id: &ComponentKey,
    ) -> Result<InterfaceComponent, Message> {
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

    /// Commits a detached edit without overwriting newer conflicting changes.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic on conflict or validation failure without changing the component.
    pub fn commit_edit(&self, edit: DocumentEdit) -> Result<(), Message> {
        self.data.commit_edit(edit)
    }

    /// Commits independent GUI metadata changes.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic on conflict without changing the component.
    pub fn commit_gui_edit(&self, edit: &Edit<GuiMetadata>) -> Result<(), Message> {
        self.data.commit_gui_edit(edit)
    }

    /// Commits independent fields of an exposed port.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic on conflict or an invalid port identifier.
    pub fn commit_port_edit(&self, edit: &Edit<Port>) -> Result<(), Message> {
        self.data.commit_port_edit(edit)
    }

    /// Commits independent fields of an interface node, including port rebinding.
    ///
    /// # Errors
    ///
    /// Returns a diagnostic on conflict or an invalid port binding.
    pub fn commit_interface_edit(&self, edit: Edit<InterfaceComponent>) -> Result<(), Message> {
        self.data.commit_interface_edit(edit)
    }

    /// Returns detached internal connections.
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

    /// Replaces internal connections with interned constant snapshots.
    ///
    /// Not checked, so invalid drafts can be repaired in place. [`Self::validate`]
    /// reports problems and [`Self::save`] rejects write-scope errors.
    pub fn set_connections(&self, connections: Vec<Connection>) {
        self.data.set_connections(connections);
    }

    /// Appends a connection between nested instances or exposed-port interface nodes.
    ///
    /// Duplicate endpoint pairs are rejected in either direction. New routes have no
    /// bend points. This does not perform full port compatibility or canvas validation.
    ///
    /// # Errors
    ///
    /// Returns localized missing/ambiguous endpoint or duplicate errors, without modifying state.
    pub fn add_connection(
        &self,
        source: ConnectionEndpoint,
        destination: ConnectionEndpoint,
    ) -> Result<(), Message> {
        self.data.add_connection(source, destination)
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

    /// Replaces the first internal wire matching the original directed endpoints atomically.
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

    /// Reconnects the first wire directed from `original_source` to `original_destination`.
    ///
    /// Endpoints may refer to a nested instance or an interface node. The wire
    /// keeps its list position and bend points, even when both endpoints change.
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

    /// Removes and returns the first connection matching the directed endpoints.
    ///
    /// Other connections retain their order.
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

    /// Returns a detached constraint-definition snapshot.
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
            "parameter_definition": [], "variable_definition": [],
            "constraint_definition": []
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
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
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
                "design_component_foreground_decoration_not_found",
            ),
            (
                vec![fg.clone()],
                "missing",
                "design_component_foreground_decoration_not_found",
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
                "design_component_background_decoration_not_found",
            ),
            (
                vec![bg.clone()],
                "missing",
                "design_component_background_decoration_not_found",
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
        let wire = |source_component: &str,
                    source_port: &str,
                    destination_component: &str,
                    destination_port: &str| {
            Connection::new(
                ComponentKey::new(source_component.to_owned().into()).unwrap(),
                PortKey::new(source_port.to_owned().into()).unwrap(),
                ComponentKey::new(destination_component.to_owned().into()).unwrap(),
                PortKey::new(destination_port.to_owned().into()).unwrap(),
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
    fn instance_refresh_reports_removed_ports_and_preserves_compatible_interface_wires() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let parent = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let child = project.open_component(Utf8Path::new("child.hxc")).unwrap();
        let original = nested(&parent, component_key!("child").into());
        let in_port = original.ports()[0].clone();
        parent.set_components(vec![original.clone()]);
        parent.set_ports(original.ports().to_vec());
        parent.set_interface_components(vec![
            InterfaceComponent::new(
                component_key!("entry").into(),
                port_key!("in").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            ),
            InterfaceComponent::new(
                component_key!("exit").into(),
                port_key!("out").into(),
                Position::new(20, 0),
                Rotation::Degrees0,
            ),
        ]);
        parent.set_connections(Vec::new());
        let endpoint = |node: ComponentKey, port: PortKey| ConnectionEndpoint::new(node, port);
        parent
            .add_connection(
                endpoint(component_key!("entry").into(), port_key!("in").into()),
                endpoint(original.id().clone(), port_key!("in").into()),
            )
            .unwrap();
        parent
            .add_connection(
                endpoint(component_key!("exit").into(), port_key!("out").into()),
                endpoint(original.id().clone(), port_key!("out").into()),
            )
            .unwrap();
        let old_wires = parent.connections();
        let before = parent.snapshot();
        let error = parent.refresh_instance(original.id()).unwrap_err();
        assert_eq!(error.translate_data().message_key(), "files_io_not_found");
        assert_eq!(parent.snapshot(), before);
        child.set_ports(vec![in_port]);
        child.save().unwrap();
        let removed = parent.refresh_instance(original.id()).unwrap();
        assert_eq!(removed, old_wires[1..]);
        assert_eq!(parent.connections(), old_wires[..1]);
        assert_eq!(parent.component(original.id()).unwrap().ports().len(), 1);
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
                ConnectionEndpoint::new(entry.clone(), port_key!("in").into()),
                ConnectionEndpoint::new(component_key!("child").into(), port_key!("in").into()),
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
        let wire = |source_component: &str,
                    source_port: &str,
                    destination_component: &str,
                    destination_port: &str| {
            Connection::new(
                ComponentKey::new(source_component.to_owned().into()).unwrap(),
                PortKey::new(source_port.to_owned().into()).unwrap(),
                ComponentKey::new(destination_component.to_owned().into()).unwrap(),
                PortKey::new(destination_port.to_owned().into()).unwrap(),
                ConnectionLine::new(vec![if source_component == "entry" {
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
        assert!(component.validate(FileValidationMode::Structure).is_empty());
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
            (
                port_key!("missing").into(),
                "design_component_port_not_found",
            ),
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
        port.set_required(!input.required());
        assert_eq!(clone.port(input.id()).unwrap(), input);
        component.update_port(port.into()).unwrap();
        assert_eq!(clone.ports(), vec![clone.port(input.id()).unwrap(), output]);
        assert_eq!(clone.port(input.id()).unwrap().required(), input.required());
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
        let removed_exit = component.remove_interface_component(exit.id()).unwrap();
        assert_eq!(removed_exit, exit);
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
            .add_connection(
                ConnectionEndpoint::new(entry.clone(), input.clone()),
                ConnectionEndpoint::new(child.clone(), input.clone()),
            )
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

        let connection = component.connections()[0].clone();
        assert_eq!(connection.source_component(), &renamed_entry);
        assert_eq!(connection.source_port(), &renamed_input);
        assert_eq!(connection.destination_component(), &renamed_child);
        assert_eq!(connection.destination_port(), &input);
        assert_eq!(
            component
                .interface_component(&renamed_entry)
                .unwrap()
                .port(),
            &renamed_input
        );

        let port = component.port(&renamed_input).unwrap();
        let interface = component.interface_component(&renamed_entry).unwrap();
        let removed_port = component.remove_port(&renamed_input).unwrap();
        assert_eq!(removed_port, port);
        assert!(component.interface_component(&renamed_entry).is_err());
        assert_eq!(component.connections(), Vec::<Connection>::new());
        component.add_port(removed_port).unwrap();
        component
            .add_interface_component(interface.clone())
            .unwrap();
        let removed_interface = component
            .remove_interface_component(&renamed_entry)
            .unwrap();
        assert_eq!(removed_interface, interface);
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
                ConnectionEndpoint::new(component_key!("entry").into(), port_key!("in").into()),
                ConnectionEndpoint::new(component_key!("child").into(), port_key!("in").into()),
            )
        };
        add().unwrap();
        let original = component.connections()[0].clone();
        assert_eq!(original.line().midpoints(), &[]);
        let midpoint = Position::new(20, 40);
        component
            .set_connection_midpoints(
                original.source_endpoint(),
                original.destination_endpoint(),
                vec![midpoint],
            )
            .unwrap();
        let original = component.connections()[0].clone();
        assert_eq!(original.line().midpoints(), &[midpoint]);
        assert!(
            original
                .source_component()
                .as_shareable_string()
                .ptr_eq(&project.shared_string_store().get("entry"))
        );
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_connection_duplicate"
        );
        let error = component
            .add_connection(
                ConnectionEndpoint::new(component_key!("child").into(), port_key!("in").into()),
                ConnectionEndpoint::new(component_key!("entry").into(), port_key!("in").into()),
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
        assert_eq!(
            add().unwrap_err().translate_data().message_key().as_str(),
            "files_connection_duplicate"
        );
        assert_eq!(component.connections(), vec![original.clone()]);
        let removed = component
            .remove_connection(original.source_endpoint(), original.destination_endpoint())
            .unwrap();
        assert_eq!(removed, original);
        assert_eq!(component.connections(), Vec::new());
    }

    #[test]
    fn reconnecting_an_internal_wire_checks_interface_ports_and_keeps_its_route() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let left: ComponentKey = component_key!("left").into();
        let right: ComponentKey = component_key!("right").into();
        let entry: ComponentKey = component_key!("entry").into();
        let input: PortKey = port_key!("in").into();
        let output: PortKey = port_key!("out").into();
        component.set_components(vec![
            nested(&component, left.clone()),
            nested(&component, right.clone()),
        ]);
        let line = ConnectionLine::new(vec![Position::new(20, 40)]);
        let original = Connection::new(
            left,
            output.clone(),
            right.clone(),
            input.clone(),
            line.clone(),
        );
        component.set_connections(vec![original.clone()]);
        let destination = ConnectionEndpoint::new(right.clone(), input.clone());

        let error = component
            .set_connection_endpoints(
                original.source_endpoint(),
                original.destination_endpoint(),
                ConnectionEndpoint::new(entry.clone(), output),
                destination.clone(),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_connection_unknown_port"
        );
        assert_eq!(component.connections()[0], original);

        component
            .set_connection_endpoints(
                original.source_endpoint(),
                original.destination_endpoint(),
                ConnectionEndpoint::new(entry.clone(), input.clone()),
                destination,
            )
            .unwrap();
        assert_eq!(
            component.connections()[0],
            Connection::new(entry, input.clone(), right, input, line)
        );
    }

    #[test]
    fn removing_connections_uses_the_first_directed_match_and_preserves_order() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let entry: ComponentKey = component_key!("entry").into();
        let child: ComponentKey = component_key!("child").into();
        let exit: ComponentKey = component_key!("exit").into();
        let input: PortKey = port_key!("in").into();
        let output: PortKey = port_key!("out").into();
        let routed = |midpoint| {
            Connection::new(
                entry.clone(),
                input.clone(),
                child.clone(),
                input.clone(),
                ConnectionLine::new(vec![midpoint]),
            )
        };
        let first = routed(Position::new(1, 2));
        let second = routed(Position::new(3, 4));
        let unrelated = Connection::new(
            child.clone(),
            output.clone(),
            exit.clone(),
            output.clone(),
            ConnectionLine::new(Vec::new()),
        );
        let initial = vec![first.clone(), unrelated.clone(), second.clone()];
        component.set_connections(initial.clone());
        for (source_component, source_port, destination_component, destination_port) in [
            (&child, &input, &entry, &input),
            (&exit, &input, &child, &input),
            (&entry, &output, &child, &input),
            (&entry, &input, &exit, &input),
            (&entry, &input, &child, &output),
        ] {
            let error = component
                .remove_connection(
                    &ConnectionEndpoint::new(source_component.clone(), source_port.clone()),
                    &ConnectionEndpoint::new(
                        destination_component.clone(),
                        destination_port.clone(),
                    ),
                )
                .unwrap_err();
            assert_eq!(
                error.translate_data().message_key(),
                "design_component_connection_not_found"
            );
            assert_eq!(component.connections(), initial);
        }

        assert_eq!(
            component.remove_connection(
                &ConnectionEndpoint::new(entry.clone(), input.clone()),
                &ConnectionEndpoint::new(child.clone(), input.clone())
            ),
            Ok(first)
        );
        assert_eq!(
            component.connections(),
            vec![unrelated.clone(), second.clone()]
        );
        assert_eq!(
            component.remove_connection(
                &ConnectionEndpoint::new(entry.clone(), input.clone()),
                &ConnectionEndpoint::new(child.clone(), input.clone())
            ),
            Ok(second)
        );
        assert_eq!(component.connections(), vec![unrelated]);
    }

    #[test]
    fn concurrent_connection_addition_and_removal_preserve_other_connections() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let entry: ComponentKey = component_key!("entry").into();
        let child: ComponentKey = component_key!("child").into();
        let exit: ComponentKey = component_key!("exit").into();
        let input: PortKey = port_key!("in").into();
        let output: PortKey = port_key!("out").into();
        component.set_components(vec![nested(&component, child.clone())]);
        component
            .add_connection(
                ConnectionEndpoint::new(entry.clone(), input.clone()),
                ConnectionEndpoint::new(child.clone(), input.clone()),
            )
            .unwrap();
        component
            .add_connection(
                ConnectionEndpoint::new(child.clone(), output.clone()),
                ConnectionEndpoint::new(exit.clone(), output.clone()),
            )
            .unwrap();
        let connections = component.connections();
        let removed = connections[0].clone();
        let retained = connections[1].clone();
        let barrier = Barrier::new(2);
        let clone = component.clone();
        std::thread::scope(|scope| {
            let remove = scope.spawn(|| {
                barrier.wait();
                clone.remove_connection(
                    &ConnectionEndpoint::new(entry.clone(), input.clone()),
                    &ConnectionEndpoint::new(child.clone(), input.clone()),
                )
            });
            barrier.wait();
            component
                .add_connection(
                    ConnectionEndpoint::new(entry.clone(), input.clone()),
                    ConnectionEndpoint::new(exit.clone(), output.clone()),
                )
                .unwrap();
            assert_eq!(remove.join().unwrap(), Ok(removed));
        });
        let addition = Connection::new(entry, input, exit, output, ConnectionLine::new(Vec::new()));
        assert_eq!(component.connections(), vec![retained, addition]);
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
                ConnectionEndpoint::new(component_key!("entry").into(), port_key!("out").into()),
                ConnectionEndpoint::new(component_key!("child").into(), port_key!("in").into()),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_connection_unknown_port"
        );
        let add = || {
            component.add_connection(
                ConnectionEndpoint::new(component_key!("entry").into(), port_key!("in").into()),
                ConnectionEndpoint::new(component_key!("child").into(), port_key!("in").into()),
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
            "design_component_instance_not_found"
        );
        assert_eq!(
            component
                .interface_component(&missing_id)
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "design_component_interface_component_not_found"
        );
        assert_eq!(
            component
                .port(&missing_port)
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "design_component_port_not_found"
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
            "design_component_port_not_found"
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
            "design_component_interface_component_not_found"
        );
        assert_eq!(component.interface_components(), interfaces);
        assert_eq!(
            component
                .update_component(nested(&component, missing_id.clone()))
                .unwrap_err()
                .translate_data()
                .message_key()
                .as_str(),
            "design_component_instance_not_found"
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
                &ConnectionEndpoint::new(missing_id, missing_port),
                &ConnectionEndpoint::new(component_key!("other").into(), port_key!("out").into()),
            )
            .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_component_connection_not_found"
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
                        ConnectionEndpoint::new(
                            component_key!("entry").into(),
                            port_key!("in").into(),
                        ),
                        ConnectionEndpoint::new(
                            component_key!("child").into(),
                            port_key!("in").into(),
                        ),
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
    fn concurrent_saves_persist_the_latest_edit_across_clones() {
        use std::sync::Barrier;

        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxc");
        let component = project.open_component(name).unwrap();
        let barrier = Barrier::new(8);
        std::thread::scope(|scope| {
            for worker in 0..8 {
                let component = component.clone();
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    for iteration in 0..4 {
                        component.set_name(format!("Saved {worker}-{iteration}"));
                        component.save().unwrap();
                    }
                });
            }
        });

        let on_disk = hrafnix_files::formats::component::read_component_file(
            project.working_directory(),
            name,
            None,
        )
        .unwrap();
        assert_eq!(on_disk.metadata().display_name(), &component.name());
        assert_eq!(
            project.open_component(name).unwrap().name(),
            component.name()
        );
    }

    #[test]
    fn copying_a_component_rejects_an_invalid_destination_filename() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let invalid = Utf8Path::new("nested/example.hxc");
        let expected = hrafnix_files::formats::component::validate_file_name(invalid).unwrap_err();
        assert_eq!(
            component.copy_to_project(&project, invalid).unwrap_err(),
            expected
        );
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
        assert!(
            component
                .validate(FileValidationMode::Structure)
                .has_errors()
        );
        assert!(component.save().is_err());
        component.set_interface_components(Vec::new());
        assert!(component.validate(FileValidationMode::Structure).is_empty());
        component.save().unwrap();
        assert_eq!(
            project.open_component(name).unwrap().interface_components(),
            Vec::<InterfaceComponent>::new()
        );
    }

    #[test]
    fn revert_component_restores_saved_interface_and_wiring_across_clones() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let clone = component.clone();
        let saved = component.snapshot();
        component.set_name("Unsaved component");
        component.set_ports(Vec::new());
        component.set_interface_components(Vec::new());
        component.set_connections(Vec::new());
        assert!(component.is_dirty());

        clone.revert_to_last_save().unwrap();
        assert_eq!(component.snapshot(), saved);
        assert!(!component.is_dirty());
    }

    #[test]
    fn opening_a_missing_component_leaves_it_in_memory_until_saved() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "test-project").unwrap();
        let name = Utf8Path::new("new_component.hxc");
        let component = project.open_component(name).unwrap();
        let clone = component.clone();
        assert!(component.is_in_memory());
        assert!(component.is_dirty());
        assert_eq!(component.name(), "new_component");
        assert!(
            component
                .name()
                .ptr_eq(&project.shared_string_store().get("new_component"))
        );
        assert_eq!(component.file_path(), project.components_dir().join(name));
        assert_eq!(
            component.source(),
            &ComponentSource::File {
                path: name.as_str().into(),
            }
        );
        assert_eq!(
            component.snapshot(),
            constant::Component::empty(
                component.metadata(),
                component.source().clone(),
                component.gui_metadata(),
            )
        );
        assert!(!project.components_dir().exists());

        component.set_name("Saved component");
        let before = component.snapshot();
        let error = component.revert_to_last_save().unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_component_no_saved_snapshot"
        );
        assert_eq!(component.snapshot(), before);
        assert_eq!(
            Component::open(&project, name).unwrap().name(),
            "new_component"
        );
        component.save().unwrap();

        assert!(!clone.is_in_memory());
        assert!(!clone.is_dirty());
        assert!(component.file_path().is_file());
        assert_eq!(
            project.open_component(name).unwrap().name(),
            "Saved component"
        );
    }

    #[test]
    fn opening_a_deleted_component_does_not_load_its_cached_snapshot() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let name = Utf8Path::new("example.hxc");
        let loaded = project.open_component(name).unwrap();
        assert_eq!(loaded.name(), "Example");
        fs::remove_file(loaded.file_path()).unwrap();

        let draft = project.open_component(name).unwrap();
        assert_eq!(draft.name(), "example");
        assert_eq!(draft.ports(), Vec::<Port>::new());
        assert!(!draft.file_path().exists());
    }

    #[test]
    fn project_opening_rejects_invalid_names_and_entries_with_localized_errors() {
        let directory = TestDirectory::new();
        let project = directory.project();
        fs::create_dir(project.components_dir().join("directory.hxc")).unwrap();
        fs::write(project.components_dir().join("malformed.hxc"), "{").unwrap();
        for name in [
            "../example.hxc",
            "nested/example.hxc",
            "example.hxm",
            "directory.hxc",
            "malformed.hxc",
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
                ConnectionEndpoint::new(component_key!("entry").into(), input.clone()),
                ConnectionEndpoint::new(component_key!("child").into(), port_key!("in").into()),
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
                path: destination.as_str().into(),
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
        assert!(copy.validate(FileValidationMode::Structure).has_errors());
        assert!(copy.validate(FileValidationMode::Save).is_empty());
        ComponentFile::try_from(&copy.snapshot())
            .unwrap()
            .validate_for_write()
            .unwrap();
        copy.save().unwrap();
        assert!(copy.file_path().is_file());
        let reopened = Component::open(&target_project, name).unwrap();
        assert_eq!(reopened.components(), copy.components());
        assert!(
            reopened
                .validate(FileValidationMode::Structure)
                .has_errors()
        );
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

    #[test]
    fn component_fork_save_as_rebinds_subsequent_saves_and_provenance() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let current_name = Utf8Path::new("example.hxc");
        let mut source = project.open_component(current_name).unwrap();
        for (name, key) in [
            ("../copy.hxc", "files_invalid_file_name"),
            ("copy.hxm", "files_invalid_file_name"),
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
        let name = Utf8Path::new("copy.hxc");
        let destination = project.components_dir().join(name);
        let mut fork = source.fork();
        assert_eq!(fork.file_path(), source.file_path());
        assert_eq!(fork.snapshot(), source.snapshot());
        assert!(!destination.exists());
        assert_eq!(fork.source_hash(), source.source_hash());
        assert_eq!(fork.source_interface_hash(), source.source_interface_hash());
        assert_eq!(
            fork.source_required_port_groups(),
            source.source_required_port_groups()
        );
        assert_eq!(fork.name(), "Before fork");
        source.set_name("Source only");
        fork.set_name("Fork only");

        let blocked = Utf8Path::new("blocked.hxc");
        fs::create_dir(project.components_dir().join(blocked)).unwrap();
        assert!(fork.save_as(blocked).is_err());
        assert_eq!(fork.file_path(), source.file_path());
        assert_eq!(fork.source(), source.source());

        fs::write(&destination, COMPONENT).unwrap();
        assert_eq!(project.open_component(name).unwrap().name(), "Example");
        fork.save_as(name).unwrap();
        let saved = project.open_component(name).unwrap();
        assert_eq!(saved.name(), "Fork only");
        assert_eq!(
            saved.source(),
            &ComponentSource::File {
                path: name.as_str().into(),
            }
        );
        assert_eq!(fork.source(), saved.source());
        assert_eq!(fork.file_path(), destination);
        assert_eq!(
            source.file_path(),
            project.components_dir().join(current_name)
        );
        assert_eq!(source.name(), "Source only");
        assert_eq!(fs::read(source.file_path()).unwrap(), bytes);

        fork.set_name("Saved again");
        fork.save().unwrap();
        assert_eq!(fs::read(source.file_path()).unwrap(), bytes);
        source.save_as(current_name).unwrap();
        assert_eq!(
            project.open_component(current_name).unwrap().name(),
            "Source only"
        );
        assert_eq!(project.open_component(name).unwrap().name(), "Saved again");
    }

    #[test]
    fn component_save_as_detaches_existing_clones_only_on_success() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let original_name = Utf8Path::new("example.hxc");
        let copy_name = Utf8Path::new("copy.hxc");
        let original = project.open_component(original_name).unwrap();
        let mut copy = original.clone();
        assert!(!original.is_in_memory());
        assert!(!original.is_dirty());
        let initial_name = original.name();
        original.set_name("Unsaved component rename");
        assert!(copy.is_dirty());
        original.set_name(initial_name);
        assert!(!copy.is_dirty());

        let blocked = Utf8Path::new("blocked.hxc");
        fs::create_dir(project.components_dir().join(blocked)).unwrap();
        original.set_name("Before failed save as");
        assert!(copy.save_as(blocked).is_err());
        assert!(copy.is_dirty());
        assert_eq!(copy.file_path(), original.file_path());
        assert_eq!(copy.source(), original.source());
        copy.set_name("After failed save as");
        assert_eq!(original.name(), "After failed save as");

        original.set_name("Before save as");
        copy.save_as(copy_name).unwrap();
        assert!(original.is_dirty());
        assert!(!copy.is_in_memory());
        assert!(!copy.is_dirty());
        assert_eq!(
            project.open_component(copy_name).unwrap().name(),
            "Before save as"
        );
        let saved_copy = ComponentFile::try_from(&copy.snapshot()).unwrap();
        assert_eq!(copy.source_hash(), saved_copy.file_hash());
        assert_eq!(copy.source_interface_hash(), saved_copy.interface_hash());
        assert_eq!(
            copy.source_required_port_groups(),
            saved_copy.required_port_groups()
        );
        assert_ne!(copy.source_hash(), original.source_hash());
        assert_eq!(
            original.file_path(),
            project.components_dir().join(original_name)
        );
        assert_eq!(
            original.source(),
            &ComponentSource::File {
                path: original_name.as_str().into(),
            }
        );

        copy.set_name("Copy only");
        assert_eq!(original.name(), "Before save as");
        original.set_name("Original only");
        assert_eq!(copy.name(), "Copy only");
        original.save().unwrap();
        let saved_original = ComponentFile::try_from(&original.snapshot()).unwrap();
        assert_eq!(original.source_hash(), saved_original.file_hash());
        assert_eq!(
            original.source_interface_hash(),
            saved_original.interface_hash()
        );
        assert_eq!(
            original.source_required_port_groups(),
            saved_original.required_port_groups()
        );
    }

    #[test]
    fn validation_modes_separate_and_combine_diagnostics_without_editing() {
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
        let snapshot = component.snapshot();
        let bytes = fs::read(component.file_path()).unwrap();

        let structure = component.validate(FileValidationMode::Structure);
        assert!(structure.has_errors());
        assert!(structure.iter().all(|message| {
            message.translate_data().message_key() == "files_component_dimensions_too_small"
        }));
        let expressions = component.validate(FileValidationMode::Expression);
        assert!(expressions.has_errors());
        assert!(expressions.iter().all(|message| {
            message.translate_data().message_key()
                == "expression_engine_evaluation_division_by_zero"
        }));
        let diagnostics = component.validate(FileValidationMode::Full);
        assert!(diagnostics.has_errors());
        let path = Path::new(component.file_path().as_str());
        assert!(
            diagnostics
                .iter()
                .all(|message| message.file_path() == Some(&path))
        );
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
        assert_eq!(component.snapshot(), snapshot);
        assert_eq!(fs::read(component.file_path()).unwrap(), bytes);
    }

    #[test]
    fn file_name_tracks_open_and_save_as() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let mut component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        assert_eq!(component.file_name(), Utf8Path::new("example.hxc"));
        component.save_as(Utf8Path::new("renamed.hxc")).unwrap();
        assert_eq!(component.file_name(), Utf8Path::new("renamed.hxc"));
        assert_eq!(
            component.file_path(),
            project.components_dir().join("renamed.hxc").as_path()
        );
    }

    #[test]
    fn reload_reads_external_disk_changes_and_preserves_state_on_error() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let component = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let clone = component.clone();
        component.set_name("Local unsaved edit");
        assert!(component.is_dirty());

        project.save().unwrap();
        let external_project = Project::open(project.working_directory().to_owned()).unwrap();
        let external = external_project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        external.set_name("External disk update");
        external.save().unwrap();

        let original_hash = component.source_hash();
        let original_interface_hash = component.source_interface_hash();
        component.reload().unwrap();
        let reloaded_file = ComponentFile::try_from(&component.snapshot()).unwrap();
        assert_ne!(reloaded_file.file_hash(), original_hash);
        assert_ne!(reloaded_file.interface_hash(), original_interface_hash);
        assert_eq!(component.source_hash(), reloaded_file.file_hash());
        assert_eq!(clone.source_hash(), reloaded_file.file_hash());
        assert_eq!(
            component.source_interface_hash(),
            reloaded_file.interface_hash()
        );
        assert_eq!(
            clone.source_interface_hash(),
            reloaded_file.interface_hash()
        );
        assert_eq!(
            component.source_required_port_groups(),
            reloaded_file.required_port_groups()
        );
        assert_eq!(
            clone.source_required_port_groups(),
            reloaded_file.required_port_groups()
        );
        assert_eq!(component.name(), "External disk update");
        assert_eq!(clone.name(), "External disk update");
        assert!(!component.is_in_memory());
        assert!(!component.is_dirty());

        let draft = project
            .open_component(Utf8Path::new("unsaved.hxc"))
            .unwrap();
        let draft_hash = draft.source_hash();
        let draft_interface_hash = draft.source_interface_hash();
        draft.set_name("Draft name");
        assert!(draft.reload().is_err());
        assert_eq!(draft.name(), "Draft name");
        assert_eq!(draft.source_hash(), draft_hash);
        assert_eq!(draft.source_interface_hash(), draft_interface_hash);
        assert!(draft.is_in_memory());
        assert!(draft.is_dirty());
    }

    #[test]
    fn component_source_checks_detect_disk_changes_without_editing_instances() {
        let directory = TestDirectory::new();
        let project = directory.project();
        let parent = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let definition = project
            .open_component(Utf8Path::new("unsaved_child.hxc"))
            .unwrap();
        parent.set_components(vec![
            definition
                .instantiate(
                    component_key!("nested").into(),
                    Position::new(0, 0),
                    Rotation::Degrees0,
                )
                .unwrap(),
        ]);
        let before = parent.snapshot();

        let missing = parent.check_component_sources().unwrap_err();
        let message = missing.iter().next().unwrap();
        assert_eq!(message.translate_data().message_key(), "files_io_not_found");
        assert_eq!(
            message.file_path(),
            Some(&Path::new(parent.file_path().as_str()))
        );
        assert_eq!(
            message.object_path().unwrap().object_key().as_str(),
            "nested"
        );

        definition.save().unwrap();
        assert!(parent.check_component_sources().is_ok());

        definition.set_name("Updated child");
        definition.save().unwrap();
        let stale = parent.check_component_sources().unwrap_err();
        let stale_message = stale.iter().next().unwrap();
        assert_eq!(
            stale_message.translate_data().message_key(),
            "design_instance_source_stale"
        );
        assert_eq!(
            stale_message.file_path(),
            Some(&Path::new(parent.file_path().as_str()))
        );
        assert_eq!(parent.snapshot(), before);
    }

    #[test]
    fn expression_validation_evaluates_local_instance_constraints() {
        use hrafnix_datastore::definition::{ConstraintDefinition, NumberDefinition};
        use hrafnix_datastore::editable::ItemEditable;
        use hrafnix_keys::parameter_key;

        let directory = TestDirectory::new();
        let project = directory.project();
        let parent = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        parent.set_parameter_definition(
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
        definition.set_constraint_definition(
            ConstraintObjectDefinition::builder()
                .with(ConstraintDefinition::new(
                    "p_min <= p_max",
                    "Minimum must not exceed maximum.",
                ))
                .finish(),
        );
        let instance = definition
            .instantiate(
                component_key!("nested").into(),
                Position::new(0, 0),
                Rotation::Degrees0,
            )
            .unwrap();
        parent.set_components(vec![instance.clone()]);
        assert!(parent.validate(FileValidationMode::Expression).is_empty());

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
        parent.set_components(vec![updated.into()]);
        let diagnostics = parent.validate(FileValidationMode::Expression);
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
            "nested"
        );
    }

    #[test]
    fn builtin_instance_refresh_rebuilds_nested_builtin_and_checks_errors() {
        use hrafnix_keys::builtin_component_key;

        let directory = TestDirectory::new();
        let project = directory.project();
        let parent = project
            .open_component(Utf8Path::new("example.hxc"))
            .unwrap();
        let template = nested(&parent, component_key!("template").into());
        let stale_port = template.ports()[0].clone();
        let stale_builtin = ComponentInstance::new(
            component_key!("gain").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("signal", "gain", 1).into(),
            },
            template.metadata().clone(),
            Position::new(10, 20),
            Rotation::Degrees90,
            template.gui_metadata().clone(),
            vec![stale_port.clone()],
            template.parameters().clone(),
            template.variables().clone(),
            template.constraints().clone(),
            template.required_port_groups().to_vec(),
        );
        parent.set_components(vec![stale_builtin.clone()]);
        parent.set_ports(vec![stale_port.clone()]);
        parent.set_interface_components(vec![InterfaceComponent::new(
            component_key!("entry").into(),
            stale_port.id().clone(),
            Position::new(0, 0),
            Rotation::Degrees0,
        )]);
        parent.set_connections(Vec::new());
        parent
            .add_connection(
                ConnectionEndpoint::new(component_key!("entry").into(), stale_port.id().clone()),
                ConnectionEndpoint::new(stale_builtin.id().clone(), stale_port.id().clone()),
            )
            .unwrap();
        let old_wires = parent.connections();
        assert!(parent.check_component_sources().is_err());

        let removed = parent.refresh_instance(stale_builtin.id()).unwrap();
        assert_eq!(removed, old_wires);
        assert_eq!(parent.connections(), Vec::new());
        assert!(parent.check_component_sources().is_ok());
        let refreshed = parent.component(stale_builtin.id()).unwrap();
        assert_eq!(refreshed.position(), stale_builtin.position());
        assert_eq!(refreshed.rotation(), stale_builtin.rotation());
    }
}
