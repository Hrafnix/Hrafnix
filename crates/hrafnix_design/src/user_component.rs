//! User component authoring and persistence.

use crate::{
    canvas::Canvas,
    component_instance::ComponentInstance,
    document,
    project::Project,
    types::{ComponentSource, GuiMetadata, InterfaceComponent, Metadata, Port, Translations},
};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
use hrafnix_files::{
    builder::ComponentBuilder,
    data::component::ComponentFile,
    formats::component::{read_component_file, validate_component_file, write_component_file},
};
use hrafnix_message::message::Message;

/// An owned editable local component with an external interface and internal canvas.
///
/// External-package files can be read through `hrafnix_files`; this editor
/// authors local files and does not resolve or refresh nested sources.
#[derive(Debug)]
pub struct UserComponent {
    /// Shared project context retained by this document.
    project: Project,
    /// Absolute local source and destination.
    path: Utf8PathBuf,
    /// Last successfully loaded or saved content hash.
    saved_hash: Option<[u8; 32]>,
    /// Descriptive metadata.
    pub metadata: Metadata,
    /// External icon bounds, rotation, and path.
    pub gui_metadata: GuiMetadata,
    /// Exposed external ports.
    pub ports: Vec<Port>,
    /// Ordered internal drawing contents.
    pub canvas: Canvas,
    /// Internal connection points for exposed ports.
    pub interface_components: Vec<InterfaceComponent>,
    /// Source language and translations.
    pub translations: Translations,
    /// Ordered parameter schema.
    pub parameter_definition: ParameterObjectDefinition,
    /// Ordered variable schema.
    pub variable_definition: VariableObjectDefinition,
}

impl UserComponent {
    /// Creates an empty local component without touching its destination.
    pub(crate) fn create(project: Project, path: &Utf8Path) -> Result<Self, Message> {
        let path = document::resolve_path(&project, path)?;
        document::ensure_new_path(&path)?;
        Ok(Self {
            project,
            path,
            saved_hash: None,
            metadata: Metadata::default(),
            gui_metadata: GuiMetadata::default(),
            ports: Vec::new(),
            canvas: Canvas::default(),
            interface_components: Vec::new(),
            translations: Translations::default(),
            parameter_definition: ParameterObjectDefinition::builder().finish(),
            variable_definition: VariableObjectDefinition::builder().finish(),
        })
    }

    /// Opens a local component, retaining semantic errors for repair.
    pub(crate) fn open(project: Project, path: &Utf8Path) -> Result<(Self, Vec<Message>), Message> {
        let path = document::resolve_path(&project, path)?;
        let (mut snapshot, messages) = read_component_file(&path, None)?;
        snapshot.launder(project.shared_string_store());
        Ok((
            Self {
                project,
                path,
                saved_hash: Some(snapshot.file_hash()),
                metadata: snapshot.metadata().into(),
                gui_metadata: snapshot.gui_metadata().into(),
                ports: snapshot.ports().iter().map(Into::into).collect(),
                canvas: Canvas {
                    foreground_decorations: snapshot
                        .foreground_decorations()
                        .iter()
                        .map(Into::into)
                        .collect(),
                    background_decorations: snapshot
                        .background_decorations()
                        .iter()
                        .map(Into::into)
                        .collect(),
                    components: snapshot.components().iter().map(Into::into).collect(),
                    connections: snapshot.connections().iter().map(Into::into).collect(),
                },
                interface_components: snapshot
                    .interface_components()
                    .iter()
                    .map(Into::into)
                    .collect(),
                translations: snapshot.translations().into(),
                parameter_definition: snapshot.parameter_definition().clone(),
                variable_definition: snapshot.variable_definition().clone(),
            },
            messages,
        ))
    }

    /// Returns the absolute component path.
    #[must_use]
    pub fn path(&self) -> &Utf8Path {
        &self.path
    }

    /// Returns the shared project context.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// Builds an immutable snapshot with fresh file and external interface hashes.
    #[must_use]
    pub fn snapshot(&self) -> ComponentFile {
        let mut snapshot = ComponentBuilder {
            metadata: (&self.metadata).into(),
            source: ComponentSource::File {
                path: self.path.clone(),
            },
            gui_metadata: (&self.gui_metadata).into(),
            ports: self
                .ports
                .iter()
                .map(|port| port.snapshot(self.gui_metadata.dimensions))
                .collect(),
            foreground_decorations: self
                .canvas
                .foreground_decorations
                .iter()
                .map(Into::into)
                .collect(),
            background_decorations: self
                .canvas
                .background_decorations
                .iter()
                .map(Into::into)
                .collect(),
            components: self
                .canvas
                .components
                .iter()
                .map(ComponentInstance::snapshot)
                .collect(),
            interface_components: self.interface_components.iter().map(Into::into).collect(),
            connections: self.canvas.connections.iter().map(Into::into).collect(),
            translations: (&self.translations).into(),
            parameter_definition: self.parameter_definition.clone(),
            variable_definition: self.variable_definition.clone(),
        }
        .build();
        snapshot.launder(self.project.shared_string_store());
        snapshot
    }

    /// Returns whether persisted content differs from the last successful load/save.
    #[must_use]
    pub fn is_modified(&self) -> bool {
        self.saved_hash != Some(self.snapshot().file_hash())
    }

    /// Checks the current semantic and canvas state without writing.
    ///
    /// # Errors
    ///
    /// Returns all duplicate ID, interface port, endpoint, and foreground overlap errors.
    pub fn validate(&self) -> Result<(), Vec<Message>> {
        validate_component_file(&self.snapshot())
    }

    /// Validates and atomically saves, creating parent directories when needed.
    ///
    /// Saves the component only, not the project manifest. Existing destinations
    /// are replaced; nested source references remain unresolved.
    ///
    /// # Errors
    ///
    /// Returns validation or I/O diagnostics without clearing modified state.
    /// Validation failures leave the destination untouched.
    pub fn save(&mut self) -> Result<(), Vec<Message>> {
        let snapshot = self.snapshot();
        validate_component_file(&snapshot)?;
        document::ensure_parent(&self.path)?;
        let hash = snapshot.file_hash();
        write_component_file(snapshot, &self.path)?;
        self.saved_hash = Some(hash);
        Ok(())
    }
}
