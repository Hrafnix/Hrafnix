use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::{
    cache::{CachedFile, FileCache},
    data::{component::ComponentFile, model::ModelFile},
    formats::{component, model, project},
};
use hrafnix_message::{
    message::{Message, MessageBuilder, MessageCategory, MessageLevel},
    path::Path,
};
use std::{
    collections::{BTreeMap, VecDeque, btree_map::Entry},
    sync::Arc,
};

/// Snapshots of a model and the local component files it references transitively.
#[derive(Debug)]
pub struct ModelFiles {
    /// The root model snapshot.
    model_file: Arc<CachedFile<ModelFile>>,
    /// Unique component snapshots keyed by project-relative path.
    component_files: BTreeMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>>,
}

impl ModelFiles {
    /// Returns the root model snapshot.
    #[must_use]
    pub const fn model_file(&self) -> &Arc<CachedFile<ModelFile>> {
        &self.model_file
    }

    /// Returns the loaded component snapshots keyed by project-relative path.
    #[must_use]
    pub const fn component_files(&self) -> &BTreeMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>> {
        &self.component_files
    }
}

/// Loads model dependencies using shared file snapshots.
#[derive(Debug, Clone)]
pub struct ModelFileLoader {
    /// The underlying cache handles file reads and string interning.
    file_cache: FileCache,
}

impl ModelFileLoader {
    /// Creates a loader using the supplied file cache.
    #[must_use]
    pub const fn new(file_cache: FileCache) -> Self {
        Self { file_cache }
    }

    /// Loads a model and each local component file it references, directly or indirectly.
    ///
    /// Repeated references and cycles do not cause repeated loads. Built-ins
    /// have no file to load.
    ///
    /// # Errors
    ///
    /// Returns a file read error or an unresolved external component error.
    /// Dependency lookup errors are attributed to a file, not to an instance.
    pub fn load_model(
        &self,
        root_path: &Utf8Path,
        model_file: &Utf8Path,
    ) -> Result<ModelFiles, Message> {
        project::validate_root_path(root_path)?;
        model::validate_file_name(model_file)?;
        let model_path = Utf8PathBuf::from(format!("models/{model_file}"));
        let model_file = self
            .file_cache
            .read_model_file(root_path, model_file)
            .map_err(|error| attach_file_path_if_missing(error, &model_path))?;
        let mut component_files = BTreeMap::new();
        let mut pending = VecDeque::new();

        self.load_children(
            root_path,
            &model_path,
            model::child_file_references(model_file.file()).map(|(_, source)| source),
            &mut component_files,
            &mut pending,
        )?;
        while let Some((parent_path, file)) = pending.pop_front() {
            self.load_children(
                root_path,
                &parent_path,
                component::child_file_references(file.file()).map(|(_, source)| source),
                &mut component_files,
                &mut pending,
            )?;
        }

        Ok(ModelFiles {
            model_file,
            component_files,
        })
    }

    /// Loads and queues direct file dependencies not yet visited.
    fn load_children<'a>(
        &self,
        root_path: &Utf8Path,
        parent_path: &Utf8Path,
        references: impl Iterator<Item = &'a ComponentSource>,
        component_files: &mut BTreeMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>>,
        pending: &mut VecDeque<(Utf8PathBuf, Arc<CachedFile<ComponentFile>>)>,
    ) -> Result<(), Message> {
        for source in references {
            match source {
                ComponentSource::File { path } => {
                    component::validate_file_name(path)
                        .map_err(|error| attach_file_path_if_missing(error, parent_path))?;
                    let relative_path = Utf8PathBuf::from(format!("components/{path}"));
                    if let Entry::Vacant(entry) = component_files.entry(relative_path.clone()) {
                        let file = self
                            .file_cache
                            .read_component_file(root_path, path, None)
                            .map_err(|error| attach_file_path_if_missing(error, &relative_path))?;
                        pending.push_back((relative_path, Arc::clone(&file)));
                        entry.insert(file);
                    }
                }
                ComponentSource::ExternalFile { package, path } => {
                    return Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Component,
                        "design_instance_external_source_unresolved",
                    )
                    .with_param(
                        "source",
                        format!("{}@{}: {path}", package.name().as_str(), package.version()),
                    )
                    .with_file_path(Some(Path::new(parent_path.as_str())))
                    .build());
                }
                ComponentSource::Builtin { .. } => {}
            }
        }
        Ok(())
    }
}

/// Attaches `file_path` to a diagnostic when the reader did not already set one.
fn attach_file_path_if_missing(error: Message, file_path: &Utf8Path) -> Message {
    if error.file_path().is_some() {
        error
    } else {
        error
            .into_builder()
            .with_file_path(Some(Path::new(file_path.as_str())))
            .build()
    }
}
