use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_built_in_registry::registry;
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::{
    cache::{CachedFile, FileCache},
    data::{component::ComponentFile, component_instance::ComponentInstance, model::ModelFile},
    formats::{component, model, project},
};
use hrafnix_message::{
    message::{Message, MessageBuilder, MessageCategory, MessageLevel},
    message_collector::MessageCollector,
    path::Path,
};
use hrafnix_validation::file_level_validation::{
    FileValidationMode, validate_component_file, validate_model_file,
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
    /// The project root used to load the files.
    root_path: Utf8PathBuf,
    /// The project-relative path of the root model.
    model_relative_path: Utf8PathBuf,
    /// Unique component snapshots keyed by project-relative path.
    component_files: BTreeMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>>,
}

/// State of a discovered component during dependency traversal.
enum DependencyVisit {
    /// The component is on the current traversal path.
    Active,
    /// All outgoing references have been checked.
    Complete,
}

impl ModelFiles {
    /// Checks structure, component sources, and expressions for all loaded files.
    ///
    /// # Errors
    ///
    /// Returns the combined diagnostics from the model and its loaded components.
    pub fn validate(&self) -> Result<(), MessageCollector> {
        self.validate_with_mode(FileValidationMode::Full)
    }

    /// Runs the selected checks on the model and each loaded component without reading disk.
    ///
    /// Structure and Full also check that built-in sources are registered, compare saved
    /// local instance interfaces with their loaded definitions, and reject dependency cycles.
    /// Each diagnostic carries its source file path separately from its file-local paths.
    ///
    /// # Errors
    ///
    /// Returns model diagnostics first, then component diagnostics in path order, then any cycles.
    pub fn validate_with_mode(&self, mode: FileValidationMode) -> Result<(), MessageCollector> {
        let mut diagnostics = MessageCollector::new();
        let check_sources = matches!(
            mode,
            FileValidationMode::Structure | FileValidationMode::Full
        );
        let model = self.model_file.file();
        let path = Path::new(self.model_relative_path.as_str());
        if let Err(errors) = validate_model_file(model, mode) {
            diagnostics.extend_with_file_path(&path, errors);
        }
        if check_sources {
            self.check_instance_sources(model.components(), &path, &mut diagnostics);
        }

        for (path, file) in &self.component_files {
            let path = Path::new(path.as_str());
            let component = file.file();
            if let Err(errors) = validate_component_file(component, mode) {
                diagnostics.extend_with_file_path(&path, errors);
            }
            if check_sources {
                self.check_instance_sources(component.components(), &path, &mut diagnostics);
            }
        }
        if check_sources {
            self.check_dependency_cycles(&mut diagnostics);
        }

        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }

    /// Reports local instance references back to a component on the current DFS path.
    fn check_dependency_cycles(&self, diagnostics: &mut MessageCollector) {
        let mut visits = BTreeMap::new();
        let mut stack = Vec::new();
        for (path, file) in &self.component_files {
            let Entry::Vacant(entry) = visits.entry(path.as_path()) else {
                continue;
            };
            entry.insert(DependencyVisit::Active);
            stack.push((path.as_path(), file.file().components().iter()));

            while let Some((parent, instances)) = stack.last_mut() {
                let Some(instance) = instances.next() else {
                    visits.insert(*parent, DependencyVisit::Complete);
                    stack.pop();
                    continue;
                };
                let ComponentSource::File { path } = instance.source() else {
                    continue;
                };
                let Some((child, file)) = self
                    .component_files
                    .get_key_value(&component_relative_path(path))
                else {
                    continue;
                };
                match visits.entry(child.as_path()) {
                    Entry::Vacant(entry) => {
                        entry.insert(DependencyVisit::Active);
                        stack.push((child.as_path(), file.file().components().iter()));
                    }
                    Entry::Occupied(entry) if matches!(entry.get(), DependencyVisit::Active) => {
                        diagnostics.push(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::Component,
                                "design_instance_source_cycle",
                            )
                            .with_param("source", path.as_str())
                            .with_file_path(Some(Path::new(parent.as_str())))
                            .with_object_path(Path::new(instance.id().as_str()))
                            .build(),
                        );
                    }
                    Entry::Occupied(_) => {}
                }
            }
        }
    }

    /// Checks each instance's source against loaded local definitions and the built-in registry.
    fn check_instance_sources(
        &self,
        instances: &[ComponentInstance],
        parent_path: &Path,
        diagnostics: &mut MessageCollector,
    ) {
        for instance in instances {
            match instance.source() {
                ComponentSource::File { path } => {
                    if self
                        .component_files
                        .get(&component_relative_path(path))
                        .is_some_and(|file| {
                            file.file().interface_hash() != instance.interface_hash()
                        })
                    {
                        diagnostics.push(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::Component,
                                "design_instance_source_stale",
                            )
                            .with_param("source", path.as_str())
                            .with_file_path(Some(parent_path.clone()))
                            .with_object_path(Path::new(instance.id().as_str()))
                            .build(),
                        );
                    }
                }
                ComponentSource::Builtin { key } => {
                    if registry::get(key).is_none() {
                        diagnostics.push(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::Component,
                                "design_instance_builtin_source_missing",
                            )
                            .with_param("source", key.to_string())
                            .with_file_path(Some(parent_path.clone()))
                            .with_object_path(Path::new(instance.id().as_str()))
                            .build(),
                        );
                    }
                }
                ComponentSource::ExternalFile { .. } => {}
            }
        }
    }

    /// Returns the root model snapshot.
    #[must_use]
    pub const fn model_file(&self) -> &Arc<CachedFile<ModelFile>> {
        &self.model_file
    }

    /// Returns the project root used to load the files.
    #[must_use]
    pub fn root_path(&self) -> &Utf8Path {
        self.root_path.as_path()
    }

    /// Returns the path of the root model relative to the project root.
    #[must_use]
    pub fn model_relative_path(&self) -> &Utf8Path {
        self.model_relative_path.as_path()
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
    /// Repeated references and cycles do not cause repeated loads. Use [`ModelFiles::validate`]
    /// to reject cycles. Built-ins have no file to load.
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
        let model_relative_path = Utf8PathBuf::from(format!("models/{model_file}"));
        let model_file = self
            .file_cache
            .read_model_file(root_path, model_file)
            .map_err(|error| attach_file_path_if_missing(error, &model_relative_path))?;
        let mut component_files = BTreeMap::new();
        let mut pending = VecDeque::new();

        self.load_children(
            root_path,
            &model_relative_path,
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
            root_path: root_path.to_path_buf(),
            model_relative_path,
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
                    let relative_path = component_relative_path(path);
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

/// Builds the key used to store and look up a local component snapshot.
fn component_relative_path(file_name: &Utf8Path) -> Utf8PathBuf {
    Utf8PathBuf::from(format!("components/{file_name}"))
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
