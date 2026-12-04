//! Model authoring with explicit snapshots, validation, and atomic persistence.

use crate::{
    canvas::Canvas,
    document,
    project::Project,
    types::{Metadata, Translations},
};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::{
    definition::{GlobalObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition},
    editable::GlobalObjectEditable,
    frozen::GlobalObjectFrozen,
};
use hrafnix_files::{
    builder::ModelBuilder,
    data::model::ModelFile,
    formats::model::{read_model_file, validate_model_file, write_model_file},
};
use hrafnix_message::message::Message;

/// An owned editable model associated with a project and a fixed destination.
///
/// Fields may temporarily contain semantic errors. [`Self::validate`] reports
/// them, and [`Self::save`] refuses to write until they have been repaired.
#[derive(Debug)]
pub struct Model {
    /// Shared project context, retained while this document is open.
    project: Project,
    /// Absolute destination for this document.
    path: Utf8PathBuf,
    /// Last successfully loaded or saved content hash; absent for new documents.
    saved_hash: Option<[u8; 32]>,
    /// Descriptive metadata.
    pub metadata: Metadata,
    /// Ordered drawing contents.
    pub canvas: Canvas,
    /// Frozen global expressions with their embedded definitions.
    pub global_settings: GlobalObjectFrozen,
    /// Source language and translations.
    pub translations: Translations,
    /// Ordered parameter schema.
    pub parameter_definition: ParameterObjectDefinition,
    /// Ordered variable schema.
    pub variable_definition: VariableObjectDefinition,
}

impl Model {
    /// Creates an empty in-memory model without touching its destination.
    pub(crate) fn create(project: Project, path: &Utf8Path) -> Result<Self, Message> {
        let path = document::resolve_path(&project, path)?;
        document::ensure_new_path(&path)?;
        Ok(Self {
            project,
            path,
            saved_hash: None,
            metadata: Metadata::default(),
            canvas: Canvas::default(),
            global_settings: GlobalObjectFrozen::new(GlobalObjectDefinition::builder().finish()),
            translations: Translations::default(),
            parameter_definition: ParameterObjectDefinition::builder().finish(),
            variable_definition: VariableObjectDefinition::builder().finish(),
        })
    }

    /// Opens a model, preserving invalid semantic state for repair.
    pub(crate) fn open(project: Project, path: &Utf8Path) -> Result<(Self, Vec<Message>), Message> {
        let path = document::resolve_path(&project, path)?;
        let (mut snapshot, messages) = read_model_file(&path)?;
        snapshot.launder(project.shared_string_store());
        Ok((
            Self {
                project,
                path,
                saved_hash: Some(snapshot.file_hash()),
                metadata: snapshot.metadata().into(),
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
                global_settings: snapshot.global_settings().clone(),
                translations: snapshot.translations().into(),
                parameter_definition: snapshot.parameter_definition().clone(),
                variable_definition: snapshot.variable_definition().clone(),
            },
            messages,
        ))
    }

    /// Returns the absolute document path.
    #[must_use]
    pub fn path(&self) -> &Utf8Path {
        &self.path
    }

    /// Returns the shared project context.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// Builds an independent file snapshot with a freshly computed hash.
    #[must_use]
    pub fn snapshot(&self) -> ModelFile {
        let mut snapshot = ModelBuilder {
            metadata: (&self.metadata).into(),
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
            global_settings: self.global_settings.clone(),
            components: self
                .canvas
                .components
                .iter()
                .map(crate::component_instance::ComponentInstance::snapshot)
                .collect(),
            connections: self.canvas.connections.iter().map(Into::into).collect(),
            translations: (&self.translations).into(),
            parameter_definition: self.parameter_definition.clone(),
            variable_definition: self.variable_definition.clone(),
        }
        .build();
        snapshot.launder(self.project.shared_string_store());
        snapshot
    }

    /// Returns whether the persisted snapshot differs from the last successful load/save.
    ///
    /// New documents are always modified, even when empty. Reverting an edit
    /// clears this state. Invalid loaded documents may be unmodified but unsavable.
    #[must_use]
    pub fn is_modified(&self) -> bool {
        self.saved_hash != Some(self.snapshot().file_hash())
    }

    /// Checks the current semantic and canvas state without writing.
    ///
    /// # Errors
    ///
    /// Returns all current duplicate ID, endpoint, and foreground overlap errors.
    pub fn validate(&self) -> Result<(), Vec<Message>> {
        validate_model_file(&self.snapshot())
    }

    /// Returns an independent editable copy of the global settings.
    #[must_use]
    pub fn edit_global_settings(&self) -> GlobalObjectEditable {
        self.global_settings.thaw()
    }

    /// Merges edited expressions back while preserving the current global schema.
    pub fn merge_global_settings(&mut self, edited: &GlobalObjectEditable) {
        self.global_settings.merge_from(&edited.freeze());
    }

    /// Validates and atomically saves the current snapshot, creating parent directories.
    ///
    /// The project manifest is saved separately via [`Project::save`]. Source
    /// references remain unresolved. Existing destinations are replaced.
    ///
    /// # Errors
    ///
    /// Returns validation or I/O diagnostics. A failed save never clears the
    /// modified state; validation failures leave the destination untouched.
    pub fn save(&mut self) -> Result<(), Vec<Message>> {
        let snapshot = self.snapshot();
        validate_model_file(&snapshot)?;
        document::ensure_parent(&self.path)?;
        let hash = snapshot.file_hash();
        write_model_file(snapshot, &self.path)?;
        self.saved_hash = Some(hash);
        Ok(())
    }
}
