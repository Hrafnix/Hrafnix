use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::{
    cache::{CachedFile, FileCache},
    data::{component::ComponentFile, model::ModelFile},
    formats::{component, model},
};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use std::{collections::HashMap, sync::Arc};

/// Snapshots of a model and the local component files it references transitively.
#[derive(Debug)]
pub struct ModelFiles {
    /// The root model snapshot.
    model_file: Arc<CachedFile<ModelFile>>,
    /// Unique component snapshots keyed by project-relative path.
    component_files: HashMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>>,
}

impl ModelFiles {
    /// Returns the root model snapshot.
    #[must_use]
    pub const fn model_file(&self) -> &Arc<CachedFile<ModelFile>> {
        &self.model_file
    }

    /// Returns the loaded component snapshots keyed by project-relative path.
    #[must_use]
    pub const fn component_files(&self) -> &HashMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>> {
        &self.component_files
    }
}

/// Loads model dependencies using shared file snapshots.
#[derive(Debug)]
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
    pub fn load_model(
        &self,
        root_path: &Utf8Path,
        model_file: &Utf8Path,
    ) -> Result<ModelFiles, Message> {
        let model_file = self.file_cache.read_model_file(root_path, model_file)?;
        let mut component_files = HashMap::new();
        let mut pending = Vec::new();
        let mut load_children = |sources: &mut dyn Iterator<Item = &ComponentSource>,
                                 pending: &mut Vec<_>| {
            for source in sources {
                match source {
                    ComponentSource::File { path } => {
                        let relative_path = Utf8PathBuf::from(format!("components/{path}"));
                        if let std::collections::hash_map::Entry::Vacant(entry) =
                            component_files.entry(relative_path)
                        {
                            let file =
                                self.file_cache.read_component_file(root_path, path, None)?;
                            pending.push(Arc::clone(&file));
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
                        .build());
                    }
                    ComponentSource::Builtin { .. } => {}
                }
            }
            Ok(())
        };

        load_children(
            &mut model::child_file_references(model_file.file()).map(|(_, source)| source),
            &mut pending,
        )?;
        while let Some(file) = pending.pop() {
            load_children(
                &mut component::child_file_references(file.file()).map(|(_, source)| source),
                &mut pending,
            )?;
        }

        Ok(ModelFiles {
            model_file,
            component_files,
        })
    }
}
