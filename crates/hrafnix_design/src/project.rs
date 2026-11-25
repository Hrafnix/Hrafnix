use crate::built_in_component::BuiltInComponent;
use crate::component_instance::ComponentInstance;
use crate::component_source::ResolvedComponent;
use crate::file_cache::FileCache;
use crate::model::Model;
use crate::types::{ComponentSource, GuiMetadata, Metadata, PackageReference, Position};
use crate::user_component::UserComponent;
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_common::paths::{
    get_components_dir, get_data_dir, get_dependencies_dir, get_manifest_file, get_models_dir,
};
use hrafnix_common::project::{PackageVersion, ProjectPackage};
use hrafnix_files::data::project::ProjectFile;
use hrafnix_files::formats::project::{read_project_file, write_project_file};
use hrafnix_keys::{ComponentKey, ProjectKey};
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore, SharedStringTranslationMap};
use hrafnix_translation::generate_translation_map;
use parking_lot::{Mutex, RwLock};
use rustc_hash::FxHashMap;
use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::sync::Arc;

/// Anchors a project root to the current directory without requiring it to exist.
fn resolve_working_directory(path: Utf8PathBuf) -> Result<Utf8PathBuf, Message> {
    std::path::absolute(path)
        .and_then(|path| Utf8PathBuf::try_from(path).map_err(std::io::Error::other))
        .map_err(|error| {
            Message::error_with_param(
                MessageCategory::Project,
                "project_working_directory_resolve_failed",
                "error",
                error.to_string(),
            )
        })
}

/// Creates the project root and any missing parent directories.
fn ensure_working_directory(path: &Utf8Path) -> Result<(), Message> {
    std::fs::create_dir_all(path).map_err(|error| {
        Message::error_with_param(
            MessageCategory::Project,
            "project_create_working_directory_failed",
            "error",
            error.to_string(),
        )
    })
}

/// Shared interior-mutable project state used by open design objects.
#[derive(Debug, Clone)]
pub struct ProjectData {
    /// Absolute root working directory of the project.
    working_directory: Arc<Utf8PathBuf>,
    /// Shared interned string store for the project.
    shared_string_store: SharedStringStore,
    /// Shared translation catalog for the project.
    translation_map: SharedStringTranslationMap,
    /// Shared project name and version.
    metadata: Arc<RwLock<ProjectPackage>>,
    /// Serializes manifest writes across cloned handles.
    save_lock: Arc<Mutex<()>>,
    /// Unresolved dependencies preserved from the project manifest.
    dependencies: Arc<BTreeMap<ProjectKey, PackageVersion>>,
    /// Shared cache of loaded model and component file snapshots.
    file_cache: FileCache,
    /// Immutable built-in descriptors keyed by exact name and version.
    built_in_components: Arc<RwLock<BuiltInComponents>>,
    /// Explicit roots for relative paths in exact package versions.
    package_roots: Arc<RwLock<FxHashMap<PackageReference, Utf8PathBuf>>>,
}

/// Exact-version built-in descriptors shared by an open project.
type BuiltInComponents = FxHashMap<(ShareableString, u32), Arc<BuiltInComponent>>;

impl ProjectData {
    /// Returns the project's root working directory.
    #[must_use]
    pub(crate) fn working_directory(&self) -> &Utf8Path {
        self.working_directory.as_path()
    }

    /// Returns the path to `<project>/.hrafnix/dependencies`.
    #[must_use]
    pub(crate) fn dependencies_dir(&self) -> Utf8PathBuf {
        get_dependencies_dir(self.working_directory())
    }

    /// Returns the path to `<project>/data`.
    #[must_use]
    pub(crate) fn data_dir(&self) -> Utf8PathBuf {
        get_data_dir(self.working_directory())
    }

    /// Returns the path to `<project>/components`.
    #[must_use]
    pub(crate) fn components_dir(&self) -> Utf8PathBuf {
        get_components_dir(self.working_directory())
    }

    /// Returns the path to `<project>/models`.
    #[must_use]
    pub(crate) fn models_dir(&self) -> Utf8PathBuf {
        get_models_dir(self.working_directory())
    }

    /// Returns the path to `<project>/hrafnix.toml`.
    #[must_use]
    pub(crate) fn manifest_path(&self) -> Utf8PathBuf {
        get_manifest_file(self.working_directory())
    }

    /// Resolves a model path inside `<project>/models` when relative.
    #[must_use]
    pub(crate) fn resolve_model_path(&self, path: &Utf8Path) -> Utf8PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.models_dir().join(path)
        }
    }

    /// Resolves a user component path inside `<project>/components` when relative.
    #[must_use]
    pub(crate) fn resolve_component_path(&self, path: &Utf8Path) -> Utf8PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.components_dir().join(path)
        }
    }

    /// Resolves a source using registered provenance and the containing file's directory.
    ///
    /// `reload` bypasses cached file snapshots; no project or registry lock is held during I/O.
    pub(crate) fn resolve_component_source(
        &self,
        source: &ComponentSource,
        containing_file: &Utf8Path,
        reload: bool,
    ) -> Result<ResolvedComponent, Message> {
        let mut source = source.clone();
        source.launder(self.shared_string_store());
        match &source {
            ComponentSource::Builtin { name, version } => {
                let component = self
                    .built_in_components
                    .read()
                    .get(&(name.clone(), *version))
                    .cloned()
                    .ok_or_else(|| {
                        Message::new_with_params(
                            MessageLevel::Error,
                            MessageCategory::Component,
                            "design_builtin_not_found".into(),
                            HashMap::from([
                                ("name".into(), name.clone()),
                                ("version".into(), version.to_string().into()),
                            ]),
                            None,
                        )
                    })?;
                Ok(ResolvedComponent::from_builtin(source, component))
            }
            ComponentSource::File { package, path } => {
                let resolved_path = if path.is_absolute() {
                    path.clone()
                } else if let Some(package) = package {
                    let root =
                        self.package_roots
                            .read()
                            .get(package)
                            .cloned()
                            .ok_or_else(|| {
                                let version = package.version();
                                Message::new_with_params(
                                    MessageLevel::Error,
                                    MessageCategory::Component,
                                    "design_package_not_registered".into(),
                                    HashMap::from([
                                        (
                                            "name".into(),
                                            package.name().as_shareable_string().clone(),
                                        ),
                                        (
                                            "version".into(),
                                            format!(
                                                "{}.{}.{}",
                                                version.major(),
                                                version.minor(),
                                                version.patch()
                                            )
                                            .into(),
                                        ),
                                    ]),
                                    None,
                                )
                            })?;
                    root.join(path)
                } else {
                    let parent = containing_file.parent().ok_or_else(|| {
                        Message::error_with_param(
                            MessageCategory::File,
                            "files_io_invalid_input",
                            "path",
                            containing_file.as_str(),
                        )
                    })?;
                    parent.join(path)
                };
                let package = package.clone();
                let file = if reload {
                    self.file_cache.reload_component(&resolved_path, package)?
                } else {
                    self.file_cache.load_component(&resolved_path, package)?
                };
                Ok(ResolvedComponent::from_file(source, file))
            }
        }
    }

    /// Returns the shared interned string store.
    #[must_use]
    pub(crate) const fn shared_string_store(&self) -> &SharedStringStore {
        &self.shared_string_store
    }

    /// Returns the shared translation catalog.
    #[must_use]
    pub(crate) const fn translation_map(&self) -> &SharedStringTranslationMap {
        &self.translation_map
    }

    /// Returns the project name.
    #[must_use]
    pub(crate) fn name(&self) -> ShareableString {
        self.metadata.read().name().as_shareable_string().clone()
    }

    /// Sets the project name.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the name is not a valid project key or
    /// matches a dependency, leaving the metadata unchanged.
    pub(crate) fn set_name<S: Into<ShareableString>>(&self, name: S) -> Result<(), Message> {
        let mut name = ProjectKey::new(name.into())?;
        if self.dependencies.contains_key(&name) {
            return Err(Message::error_with_param(
                MessageCategory::Project,
                "project_self_dependency",
                "key",
                name.as_str(),
            ));
        }
        name.launder(self.shared_string_store());
        self.metadata.write().set_name(name);
        Ok(())
    }

    /// Returns the project version.
    #[must_use]
    pub(crate) fn version(&self) -> ShareableString {
        let version = self.metadata.read().version();
        self.shared_string_store().launder(version.to_string())
    }

    /// Sets the project version.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the version is not an exact `major.minor.patch`
    /// version, leaving the metadata unchanged.
    pub(crate) fn set_version<S: AsRef<str>>(&self, version: S) -> Result<(), Message> {
        let parsed_version = version.as_ref().parse::<PackageVersion>()?;
        self.metadata.write().set_version(parsed_version);
        Ok(())
    }

    /// Returns the shared file cache.
    #[must_use]
    pub(crate) const fn file_cache(&self) -> &FileCache {
        &self.file_cache
    }
}

/// Top-level handle for an open Hrafnix project and its shared resources.
///
/// Project directory layout:
/// - `<root>/.hrafnix/dependencies` — project dependencies
/// - `<root>/data` — miscellaneous project data files
/// - `<root>/components` — user component `.hxc` files
/// - `<root>/models` — simulation model `.hxm` files
/// - `<root>/hrafnix.toml` — project manifest
#[derive(Debug, Clone)]
pub struct Project {
    /// Shared project state.
    data: ProjectData,
}

impl Project {
    /// Opens a project using package metadata and dependencies from
    /// `<working_directory>/hrafnix.toml`.
    ///
    /// Relative roots are resolved to an absolute path before reading the manifest.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the root cannot be resolved, the manifest
    /// cannot be read, or the manifest contains invalid project data.
    pub fn open(working_directory: Utf8PathBuf) -> Result<Self, Message> {
        let working_directory = resolve_working_directory(working_directory)?;
        let mut project_file = read_project_file(&get_manifest_file(&working_directory))?;
        let shared_string_store = SharedStringStore::new();
        project_file.launder(&shared_string_store);
        let file_cache = FileCache::new(shared_string_store.clone());
        let data = ProjectData {
            working_directory: Arc::new(working_directory),
            translation_map: generate_translation_map(&shared_string_store),
            shared_string_store,
            metadata: Arc::new(RwLock::new(project_file.package().clone())),
            save_lock: Arc::new(Mutex::new(())),
            dependencies: Arc::new(project_file.dependencies().clone()),
            file_cache,
            built_in_components: Arc::new(RwLock::new(FxHashMap::default())),
            package_roots: Arc::new(RwLock::new(FxHashMap::default())),
        };
        Ok(Self { data })
    }

    /// Creates an in-memory project with the given package name and version `0.1.0`.
    ///
    /// Creates the working directory if it is missing, but does not create
    /// project subdirectories or write files. Call [`Self::save`] to write the
    /// project manifest. Relative roots are resolved to an absolute path first.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the package name is not a valid project key,
    /// the working directory cannot be resolved or created, is not a directory, a
    /// project manifest already exists, or the manifest path cannot be checked.
    pub fn create<S: Into<ShareableString>>(
        working_directory: Utf8PathBuf,
        package_name: S,
    ) -> Result<Self, Message> {
        let working_directory = resolve_working_directory(working_directory)?;
        let mut name = ProjectKey::new(package_name.into())?;
        ensure_working_directory(&working_directory)?;

        let manifest_path = get_manifest_file(&working_directory);
        match std::fs::symlink_metadata(&manifest_path) {
            Ok(_) => {
                return Err(Message::error_with_param(
                    MessageCategory::Project,
                    "project_create_manifest_exists",
                    "path",
                    manifest_path.as_str(),
                ));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                return Err(Message::new_with_params(
                    MessageLevel::Error,
                    MessageCategory::Project,
                    "project_create_manifest_check_failed".into(),
                    HashMap::from([
                        ("path".into(), manifest_path.as_str().into()),
                        ("error".into(), error.to_string().into()),
                    ]),
                    None,
                ));
            }
        }

        let shared_string_store = SharedStringStore::new();
        name.launder(&shared_string_store);
        let metadata = ProjectPackage::new(name, PackageVersion::new());
        let file_cache = FileCache::new(shared_string_store.clone());
        let data = ProjectData {
            working_directory: Arc::new(working_directory),
            translation_map: generate_translation_map(&shared_string_store),
            shared_string_store,
            metadata: Arc::new(RwLock::new(metadata)),
            save_lock: Arc::new(Mutex::new(())),
            dependencies: Arc::new(BTreeMap::new()),
            file_cache,
            built_in_components: Arc::new(RwLock::new(FxHashMap::default())),
            package_roots: Arc::new(RwLock::new(FxHashMap::default())),
        };
        Ok(Self { data })
    }

    /// Atomically writes the project's package metadata and dependencies to
    /// `<working_directory>/hrafnix.toml`.
    ///
    /// Creates the working directory if missing, replaces any existing manifest,
    /// and serializes writes across cloned handles.
    ///
    /// # Errors
    ///
    /// Returns a localized error if directory creation, serialization, or atomic
    /// file replacement fails.
    pub fn save(&self) -> Result<(), Message> {
        let _save_guard = self.data.save_lock.lock();
        ensure_working_directory(self.working_directory())?;
        let project_file = self.to_project_file();
        write_project_file(project_file, &self.data.manifest_path())
    }

    /// Returns an immutable snapshot of the project metadata and dependencies.
    #[must_use]
    pub fn to_project_file(&self) -> ProjectFile {
        let metadata = self.data.metadata.read();
        ProjectFile::new(metadata.clone(), (*self.data.dependencies).clone())
    }

    /// Reloads metadata from the manifest, updating all cloned project handles.
    ///
    /// Keeps the string store, file cache, and open design objects intact. If reading
    /// or parsing fails, existing metadata is unchanged. Dependencies remain those
    /// loaded when the project was opened.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the manifest cannot be read or parsed.
    pub fn reload(&self) -> Result<(), Message> {
        let _save_guard = self.data.save_lock.lock();
        let mut file = read_project_file(&self.manifest_path())?;
        if self.data.dependencies.contains_key(file.package().name()) {
            return Err(Message::error_with_param(
                MessageCategory::Project,
                "project_self_dependency",
                "key",
                file.package().name().as_str(),
            ));
        }
        file.launder(self.shared_string_store());
        *self.data.metadata.write() = file.package().clone();
        Ok(())
    }

    /// Returns the project's absolute root working directory.
    #[must_use]
    pub fn working_directory(&self) -> &Utf8Path {
        self.data.working_directory()
    }

    /// Returns the path to `<project>/.hrafnix/dependencies` holding dependencies.
    #[must_use]
    pub fn dependencies_dir(&self) -> Utf8PathBuf {
        self.data.dependencies_dir()
    }

    /// Returns the path to `<project>/data` holding miscellaneous data files.
    #[must_use]
    pub fn data_dir(&self) -> Utf8PathBuf {
        self.data.data_dir()
    }

    /// Returns the path to `<project>/components` holding `.hxc` files.
    #[must_use]
    pub fn components_dir(&self) -> Utf8PathBuf {
        self.data.components_dir()
    }

    /// Returns the path to `<project>/models` holding `.hxm` files.
    #[must_use]
    pub fn models_dir(&self) -> Utf8PathBuf {
        self.data.models_dir()
    }

    /// Returns the path to `<project>/hrafnix.toml` holding project data.
    #[must_use]
    pub fn manifest_path(&self) -> Utf8PathBuf {
        self.data.manifest_path()
    }

    /// Returns the shared interned string store for this project.
    #[must_use]
    pub const fn shared_string_store(&self) -> &SharedStringStore {
        self.data.shared_string_store()
    }

    /// Returns the name of the project.
    #[must_use]
    pub fn name(&self) -> ShareableString {
        self.data.name()
    }

    /// Returns the shared translation catalog for this project.
    #[must_use]
    pub const fn translation_map(&self) -> &SharedStringTranslationMap {
        self.data.translation_map()
    }

    /// Sets the name of the project.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the name is not a valid project key or
    /// matches a dependency, leaving the metadata unchanged.
    pub fn set_name<S: Into<ShareableString>>(&self, name: S) -> Result<(), Message> {
        self.data.set_name(name)
    }

    /// Returns the shared cache of loaded model and component file snapshots.
    #[must_use]
    pub const fn file_cache(&self) -> &FileCache {
        self.data.file_cache()
    }

    /// Registers or replaces a built-in descriptor for its exact name and version.
    ///
    /// Returns the previous descriptor, if any. Existing resolved snapshots remain
    /// immutable; subsequent resolution sees the replacement. Strings are interned
    /// in this project's store, and registration is shared by cloned project handles.
    #[must_use]
    pub fn register_built_in(
        &self,
        mut component: BuiltInComponent,
    ) -> Option<Arc<BuiltInComponent>> {
        component.launder(self.shared_string_store());
        self.data.built_in_components.write().insert(
            (component.name().clone(), component.version()),
            Arc::new(component),
        )
    }

    /// Registers or replaces the root for an exact package version.
    ///
    /// Relative roots use the project directory. Relative packaged source paths
    /// use this root directly, without an implicit `components` subdirectory.
    /// Returns the previous root, if any. Registration does not perform file I/O
    /// or alter the project manifest and is shared by cloned project handles.
    pub fn register_package_root(
        &self,
        mut package: PackageReference,
        path: impl AsRef<Utf8Path>,
    ) -> Option<Utf8PathBuf> {
        package.launder(self.shared_string_store());
        let path = path.as_ref();
        let root = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.working_directory().join(path)
        };
        self.data.package_roots.write().insert(package, root)
    }

    /// Resolves a component source, using a cached file snapshot when available.
    ///
    /// Loose relative paths use `containing_file`'s directory. Packaged relative
    /// paths require an explicitly registered package root. Absolute paths are
    /// used unchanged, retaining any package provenance. Built-in names and
    /// versions must match a registered descriptor exactly. Resolution is shallow.
    ///
    /// # Errors
    ///
    /// Returns a localized error for unregistered sources, invalid containing
    /// paths, or file I/O and parsing failures.
    pub fn resolve_component_source(
        &self,
        source: &ComponentSource,
        containing_file: &Utf8Path,
    ) -> Result<ResolvedComponent, Message> {
        self.data
            .resolve_component_source(source, containing_file, false)
    }

    /// Resolves a source after rereading its file and replacing its cached snapshot.
    ///
    /// Built-ins use the currently registered exact version without file I/O.
    /// Existing resolved snapshots and instances are not changed.
    ///
    /// # Errors
    ///
    /// Returns the same localized errors as [`Self::resolve_component_source`].
    pub fn reload_component_source(
        &self,
        source: &ComponentSource,
        containing_file: &Utf8Path,
    ) -> Result<ResolvedComponent, Message> {
        self.data
            .resolve_component_source(source, containing_file, true)
    }

    /// Creates a new in-memory editable [`Model`] backed by `<project>/models/<path>` (or an absolute path).
    ///
    /// Call [`Model::save`] to write the new model file to disk.
    #[must_use]
    pub fn create_model(&self, path: impl AsRef<Utf8Path>, metadata: Metadata) -> Model {
        Model::create(self.data.clone(), path.as_ref(), metadata)
    }

    /// Opens an editable [`Model`] from `<project>/models/<path>` (or an absolute path).
    ///
    /// # Errors
    ///
    /// Returns a localized error if the model file cannot be read or parsed.
    pub fn open_model(&self, path: impl AsRef<Utf8Path>) -> Result<Model, Message> {
        Model::open(self.data.clone(), path.as_ref())
    }

    /// Creates a new in-memory editable [`UserComponent`] backed by `<project>/components/<path>` (or an absolute path).
    ///
    /// Call [`UserComponent::save`] to write the new component file to disk.
    #[must_use]
    pub fn create_user_component(
        &self,
        path: impl AsRef<Utf8Path>,
        metadata: Metadata,
        gui_metadata: GuiMetadata,
    ) -> UserComponent {
        UserComponent::create(self.data.clone(), path.as_ref(), metadata, gui_metadata)
    }

    /// Opens an editable [`UserComponent`] from `<project>/components/<path>` (or an absolute path).
    ///
    /// # Errors
    ///
    /// Returns a localized error if the component file cannot be read or parsed.
    pub fn open_user_component(
        &self,
        path: impl AsRef<Utf8Path>,
        package: Option<&PackageReference>,
    ) -> Result<UserComponent, Message> {
        UserComponent::open(self.data.clone(), path.as_ref(), package)
    }

    /// Instantiates a [`BuiltInComponent`] into a [`ComponentInstance`] using this project's string store.
    ///
    /// Does not register the descriptor. Use [`Self::register_built_in`] to make
    /// its exact name and version available for later source resolution.
    #[must_use]
    pub fn instantiate_built_in(
        &self,
        component: &BuiltInComponent,
        id: ComponentKey,
        position: Position,
    ) -> ComponentInstance {
        component.instantiate(self.shared_string_store(), id, position)
    }

    /// Returns a clone of the shared internal project state for diagnostic inspection.
    #[cfg(feature = "diagnostics")]
    #[must_use]
    pub fn data(&self) -> ProjectData {
        self.data.clone()
    }

    /// Returns the version of the project.
    #[must_use]
    pub fn version(&self) -> ShareableString {
        self.data.version()
    }

    /// Sets the version of the project.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the version is not an exact `major.minor.patch`
    /// version, leaving the metadata unchanged.
    pub fn set_version<S: AsRef<str>>(&self, version: S) -> Result<(), Message> {
        self.data.set_version(version)
    }
}

#[cfg(test)]
mod tests {
    use super::{Project, ProjectData};
    use crate::file_cache::FileCache;
    use camino::Utf8PathBuf;
    use hrafnix_common::project::{PackageVersion, ProjectPackage};
    use hrafnix_files::formats::project::read_project_file;
    use hrafnix_keys::ProjectKey;
    use hrafnix_message::message::MessageCategory;
    use hrafnix_shareable_string::SharedStringStore;
    use hrafnix_translation::generate_translation_map;
    use parking_lot::{Mutex, RwLock};
    use rustc_hash::FxHashMap;
    use std::collections::BTreeMap;
    use std::fs;
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};

    /// Project manifest whose metadata differs from the default package version.
    const MANIFEST: &str =
        "file-version = \"1\"\n[package]\nname = \"@scope/real-project\"\nversion = \"9.8.7\"\n";

    /// Isolated directory for project lifecycle tests.
    struct TestDirectory {
        /// Directory owned by this fixture.
        path: Utf8PathBuf,
    }

    impl TestDirectory {
        /// Creates a uniquely named temporary directory.
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = Utf8PathBuf::try_from(std::env::temp_dir())
                .unwrap()
                .join(format!(
                    "hrafnix-design-open-{}-{}",
                    std::process::id(),
                    NEXT_ID.fetch_add(1, Ordering::Relaxed)
                ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.path));
        }
    }

    #[test]
    fn opening_reads_manifest_metadata_and_shares_the_string_store() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        fs::write(&path, MANIFEST).unwrap();
        let project = Project::open(directory.path.clone()).unwrap();

        assert_eq!(project.working_directory(), directory.path.as_path());
        assert_eq!(project.manifest_path(), path);
        assert_eq!(project.name(), "@scope/real-project");
        assert_eq!(project.version(), "9.8.7");
        assert!(
            project
                .name()
                .ptr_eq(&project.shared_string_store().get("@scope/real-project"))
        );
        assert!(
            project
                .translation_map()
                .get_fallback_language()
                .ptr_eq(&project.shared_string_store().get("en"))
        );
        assert!(
            project
                .translation_map()
                .get_translation("project_key_empty", "en", None)
                .is_some()
        );
        let error = project.set_version("invalid").unwrap_err();
        assert_eq!(
            error
                .translated_message(project.translation_map(), "en")
                .unwrap(),
            "Invalid package version: 'invalid'. Use major.minor.patch with integers from 0 to 65535 and no leading zeros"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), MANIFEST);
    }

    #[test]
    fn opening_propagates_missing_manifest_errors() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        let expected = read_project_file(&path).unwrap_err();
        assert_eq!(Project::open(directory.path.clone()).unwrap_err(), expected);
        assert!(!path.exists());
    }

    #[test]
    fn opening_propagates_invalid_manifest_errors() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        for contents in [
            "[package".to_owned(),
            MANIFEST.replace("file-version = \"1\"", "file-version = \"2\""),
            MANIFEST.replace("@scope/real-project", "Invalid"),
            MANIFEST.replace("9.8.7", "01.2.3"),
            format!("{MANIFEST}\n[dependencies]\nsensors = \"1.2\"\n"),
        ] {
            fs::write(&path, &contents).unwrap();
            let expected = read_project_file(&path).unwrap_err();
            assert_eq!(Project::open(directory.path.clone()).unwrap_err(), expected);
            assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        }
    }

    #[test]
    fn relative_roots_remain_stable_after_changing_directory() {
        const CHILD_ENV: &str = "HRAFNIX_RELATIVE_ROOT_TEST_CHILD";
        if std::env::var_os(CHILD_ENV).is_none() {
            let directory = TestDirectory::new();
            let output = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "project::tests::relative_roots_remain_stable_after_changing_directory",
                    "--nocapture",
                ])
                .env(CHILD_ENV, "1")
                .current_dir(&directory.path)
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                output.status.success(),
                "child test failed:\n{stdout}\n{stderr}"
            );
            assert!(
                stdout.contains("1 passed"),
                "child test did not execute:\n{stdout}\n{stderr}"
            );
            return;
        }

        // Change the process directory only in a child, isolating parallel tests.
        let initial_directory = Utf8PathBuf::try_from(std::env::current_dir().unwrap()).unwrap();
        let created = Project::create("created".into(), "created").unwrap();
        fs::create_dir("opened").unwrap();
        fs::write("opened/hrafnix.toml", MANIFEST).unwrap();
        let opened = Project::open("opened".into()).unwrap();
        assert_eq!(
            created.working_directory(),
            initial_directory.join("created")
        );
        assert_eq!(opened.working_directory(), initial_directory.join("opened"));

        let other_directory = initial_directory.join("other");
        for name in ["created", "opened"] {
            fs::create_dir_all(other_directory.join(name)).unwrap();
            fs::write(other_directory.join(name).join("hrafnix.toml"), MANIFEST).unwrap();
        }
        std::env::set_current_dir(&other_directory).unwrap();
        for project in [created, opened] {
            project.set_version("2.3.4").unwrap();
            project.save().unwrap();
            assert_eq!(
                read_project_file(&project.manifest_path())
                    .unwrap()
                    .package()
                    .version(),
                PackageVersion::from_parts(2, 3, 4)
            );
        }
        for name in ["created", "opened"] {
            assert_eq!(
                fs::read_to_string(other_directory.join(name).join("hrafnix.toml")).unwrap(),
                MANIFEST
            );
        }
    }

    #[test]
    fn invalid_roots_return_localized_resolution_errors() {
        for result in [
            Project::open(Utf8PathBuf::new()),
            Project::create(Utf8PathBuf::new(), "example"),
        ] {
            let error = result.unwrap_err();
            assert_eq!(error.category(), MessageCategory::Project);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "project_working_directory_resolve_failed"
            );
            assert_ne!(
                error.translate_data().message_params()["error"].as_str(),
                ""
            );
        }
    }

    #[test]
    fn invalid_package_names_do_not_create_directories() {
        let directory = TestDirectory::new();
        let parent = directory.path.join("missing");
        let root = parent.join("nested");

        for name in ["", "Invalid", "@scope/", "con"] {
            let expected = ProjectKey::new(name.into()).unwrap_err();
            assert_eq!(Project::create(root.clone(), name).unwrap_err(), expected);
            assert!(!parent.exists());
        }
    }

    #[test]
    fn saving_preserves_dependencies_and_shared_metadata_updates() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        fs::write(
            &path,
            format!(
                "{MANIFEST}\n[dependencies]\nsensors = \"1.2.3\"\n\"@scope/tools\" = \"65535.0.1\"\n"
            ),
        )
        .unwrap();
        let original = read_project_file(&path).unwrap();
        let project = Project::open(directory.path.clone()).unwrap();
        let shared = project.clone();
        assert!(Arc::ptr_eq(
            &project.data.dependencies,
            &shared.data.dependencies
        ));
        for name in project.data.dependencies.keys() {
            assert!(
                name.as_shareable_string()
                    .ptr_eq(&project.shared_string_store().get(name.as_str()))
            );
        }

        project.save().unwrap();
        assert_eq!(read_project_file(&path).unwrap(), original);

        shared.set_name("@scope/renamed").unwrap();
        shared.set_version("2.3.4").unwrap();
        project.save().unwrap();
        let saved = read_project_file(&path).unwrap();
        assert_eq!(saved.package().name().as_str(), "@scope/renamed");
        assert_eq!(
            saved.package().version(),
            PackageVersion::from_parts(2, 3, 4)
        );
        assert_eq!(saved.dependencies(), original.dependencies());
    }

    #[test]
    fn saving_replaces_a_manifest_written_by_another_handle() {
        let directory = TestDirectory::new();
        let first = Project::create(directory.path.clone(), "first-project").unwrap();
        let second = Project::create(directory.path.clone(), "second-project").unwrap();
        let path = first.manifest_path();

        first.save().unwrap();
        second.save().unwrap();
        assert_eq!(
            read_project_file(&path).unwrap().package().name().as_str(),
            "second-project"
        );
        first.save().unwrap();
        assert_eq!(
            read_project_file(&path).unwrap().package().name().as_str(),
            "first-project"
        );
    }

    #[test]
    fn saving_replaces_an_existing_manifest() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "example").unwrap();
        let path = project.manifest_path();
        fs::write(&path, "another manifest").unwrap();

        project.save().unwrap();
        assert_eq!(
            read_project_file(&path).unwrap().package().name().as_str(),
            "example"
        );
    }

    #[test]
    fn cloned_handles_save_shared_metadata() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "example").unwrap();
        let shared = project.clone();
        let path = project.manifest_path();

        project.save().unwrap();
        shared.set_version("2.3.4").unwrap();
        shared.save().unwrap();

        assert_eq!(
            read_project_file(&path).unwrap().package().version(),
            PackageVersion::from_parts(2, 3, 4)
        );
    }

    #[cfg(unix)]
    #[test]
    fn saving_replaces_a_dangling_symlink_without_writing_its_target() {
        use std::os::unix::fs::symlink;

        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "example").unwrap();
        let path = project.manifest_path();
        let target = directory.path.join("missing-target");
        symlink(&target, &path).unwrap();

        project.save().unwrap();
        assert!(
            !fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            read_project_file(&path).unwrap().package().name().as_str(),
            "example"
        );
        assert!(!target.exists());
    }

    #[test]
    fn saving_recreates_missing_working_directories() {
        let directory = TestDirectory::new();
        let parent = directory.path.join("missing");
        let root = parent.join("nested");
        let mut project = Project::create(root.clone(), "example").unwrap();

        for version in ["0.1.0", "2.3.4"] {
            fs::remove_dir(&root).unwrap();
            fs::remove_dir(&parent).unwrap();

            project.set_version(version).unwrap();
            project.save().unwrap();
            let reopened = Project::open(root.clone()).unwrap();
            assert_eq!(reopened.name(), "example");
            assert_eq!(reopened.version(), version);
            fs::remove_file(reopened.manifest_path()).unwrap();
            project = reopened;
        }
    }

    #[test]
    fn saving_reports_working_directory_creation_errors() {
        let directory = TestDirectory::new();
        let root = directory.path.join("project");
        let project = Project::create(root.clone(), "example").unwrap();
        fs::remove_dir(&root).unwrap();
        fs::write(&root, "existing data").unwrap();

        let error = project.save().unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "project_create_working_directory_failed"
        );
        assert_eq!(fs::read_to_string(&root).unwrap(), "existing data");
        assert!(project.data.save_lock.try_lock().is_some());
    }

    #[test]
    fn concurrent_saves_preserve_the_latest_shared_metadata() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "example").unwrap();
        let start = Barrier::new(4);
        std::thread::scope(|scope| {
            for worker in 0..4 {
                let project = project.clone();
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    for revision in 0..16 {
                        project
                            .set_version(format!("0.{worker}.{revision}"))
                            .unwrap();
                        project.save().unwrap();
                    }
                });
            }
        });
        let saved = read_project_file(&project.manifest_path()).unwrap();
        assert_eq!(
            saved.package().version().to_string(),
            project.version().as_str()
        );
    }

    #[test]
    fn failed_saves_release_the_shared_locks() {
        let directory = TestDirectory::new();
        let project = Project::create(directory.path.clone(), "example").unwrap();
        let path = project.manifest_path();
        fs::create_dir(&path).unwrap();
        assert!(project.save().is_err());
        assert!(project.data.save_lock.try_lock().is_some());
        assert!(project.data.metadata.try_write().is_some());

        fs::remove_dir(&path).unwrap();
        let shared = project.clone();
        shared.set_version("2.3.4").unwrap();
        shared.save().unwrap();
        assert_eq!(project.version(), "2.3.4");
        assert_eq!(
            read_project_file(&path).unwrap().package().version(),
            PackageVersion::from_parts(2, 3, 4)
        );
    }

    #[test]
    fn renaming_to_a_dependency_leaves_metadata_unchanged() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        fs::write(
            &path,
            format!("{MANIFEST}\n[dependencies]\n\"@scope/sensors\" = \"1.2.3\"\n"),
        )
        .unwrap();
        let original = read_project_file(&path).unwrap();
        let project = Project::open(directory.path.clone()).unwrap();
        let string_count = project.shared_string_store().len();
        let error = project.set_name("@scope/sensors").unwrap_err();
        assert_eq!(error.category(), MessageCategory::Project);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "project_self_dependency"
        );
        assert_eq!(
            error.translate_data().message_params()["key"],
            "@scope/sensors"
        );
        assert_eq!(project.name(), original.package().name().as_str());
        assert_eq!(project.shared_string_store().len(), string_count);
        project.save().unwrap();
        assert_eq!(read_project_file(&path).unwrap(), original);
    }

    #[test]
    fn creating_in_existing_or_missing_directories_saves_and_reopens() {
        let directory = TestDirectory::new();
        for working_directory in [
            directory.path.clone(),
            directory.path.join("missing").join("nested"),
        ] {
            let project = Project::create(working_directory.clone(), "example").unwrap();
            assert!(working_directory.is_dir());
            assert!(!project.manifest_path().exists());
            assert!(!project.dependencies_dir().exists());
            assert!(!project.data_dir().exists());
            assert!(!project.components_dir().exists());
            assert!(!project.models_dir().exists());
            assert_eq!(project.name(), "example");
            assert_eq!(project.version(), "0.1.0");
            assert!(
                project
                    .translation_map()
                    .get_translation("project_key_empty", "en", None)
                    .is_some()
            );
            let error = project.set_version("invalid").unwrap_err();
            assert_eq!(
                error
                    .translated_message(project.translation_map(), "en")
                    .unwrap(),
                "Invalid package version: 'invalid'. Use major.minor.patch with integers from 0 to 65535 and no leading zeros"
            );

            project.save().unwrap();
            let saved = read_project_file(&project.manifest_path()).unwrap();
            assert!(saved.dependencies().is_empty());
            let reopened = Project::open(working_directory).unwrap();
            assert_eq!(reopened.name(), project.name());
            assert_eq!(reopened.version(), project.version());
        }
    }

    #[test]
    fn creating_rejects_files_in_the_working_directory_path() {
        let directory = TestDirectory::new();
        let file = directory.path.join("not-a-directory");
        fs::write(&file, "existing data").unwrap();
        for working_directory in [file.clone(), file.join("nested")] {
            let error = Project::create(working_directory, "example").unwrap_err();
            assert_eq!(error.category(), MessageCategory::Project);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "project_create_working_directory_failed"
            );
            assert_ne!(
                error.translate_data().message_params()["error"].as_str(),
                ""
            );
            assert_eq!(fs::read_to_string(&file).unwrap(), "existing data");
        }
    }

    #[test]
    fn creating_rejects_existing_manifests_without_changing_them() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        fs::write(&path, MANIFEST).unwrap();
        let error = Project::create(directory.path.clone(), "example").unwrap_err();
        assert_eq!(error.category(), MessageCategory::Project);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "project_create_manifest_exists"
        );
        assert_eq!(
            error.translate_data().message_params()["path"],
            path.as_str()
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), MANIFEST);
    }

    #[cfg(unix)]
    #[test]
    fn creating_rejects_dangling_manifest_symlinks_without_changing_them() {
        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        let target = directory.path.join("missing-target");
        std::os::unix::fs::symlink(&target, &path).unwrap();

        let error = Project::create(directory.path.clone(), "example").unwrap_err();
        assert_eq!(error.category(), MessageCategory::Project);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "project_create_manifest_exists"
        );
        assert!(
            fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_link(&path).unwrap(), target);
        assert!(!target.exists());
    }

    #[cfg(unix)]
    #[test]
    fn creating_propagates_manifest_check_io_errors() {
        use std::os::unix::fs::PermissionsExt;

        let directory = TestDirectory::new();
        let path = directory.path.join("hrafnix.toml");
        fs::set_permissions(&directory.path, fs::Permissions::from_mode(0o000)).unwrap();
        let metadata_error = fs::symlink_metadata(&path);
        let result = Project::create(directory.path.clone(), "example");
        fs::set_permissions(&directory.path, fs::Permissions::from_mode(0o700)).unwrap();

        // Skip the assertion if the environment (e.g. root) bypasses directory mode 000.
        if metadata_error.is_err_and(|error| error.kind() != std::io::ErrorKind::NotFound) {
            let error = result.unwrap_err();
            assert_eq!(error.category(), MessageCategory::Project);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "project_create_manifest_check_failed"
            );
            assert_eq!(
                error.translate_data().message_params()["path"],
                path.as_str()
            );
            assert_ne!(
                error.translate_data().message_params()["error"].as_str(),
                ""
            );
        }
    }

    /// Creates project state without requiring files on disk.
    fn project_data() -> ProjectData {
        let store = SharedStringStore::new();
        ProjectData {
            file_cache: FileCache::new(store.clone()),
            built_in_components: Arc::new(RwLock::new(FxHashMap::default())),
            package_roots: Arc::new(RwLock::new(FxHashMap::default())),
            working_directory: Arc::new(
                Utf8PathBuf::try_from(std::env::temp_dir())
                    .unwrap()
                    .join("hrafnix-design-test"),
            ),
            metadata: Arc::new(RwLock::new(ProjectPackage::new(
                ProjectKey::new(store.launder("example")).unwrap(),
                PackageVersion::new(),
            ))),
            save_lock: Arc::new(Mutex::new(())),
            translation_map: generate_translation_map(&store),
            shared_string_store: store,
            dependencies: Arc::new(BTreeMap::new()),
        }
    }

    #[test]
    fn metadata_getters_return_strings() {
        let project = project_data();
        assert_eq!(project.name(), "example");
        assert_eq!(project.version(), "0.1.0");
    }

    #[test]
    fn metadata_updates_are_shared_and_strings_are_interned() {
        let project = project_data();
        let shared = project.clone();
        project.set_name("@scope/sensors").unwrap();
        assert_eq!(shared.name(), "@scope/sensors");
        assert_eq!(shared.version(), "0.1.0");
        assert!(
            shared
                .name()
                .ptr_eq(&project.shared_string_store().get("@scope/sensors"))
        );

        shared.set_version("65535.2.3").unwrap();
        assert_eq!(project.version(), "65535.2.3");
        assert_eq!(project.name(), "@scope/sensors");
        assert_eq!(
            project.metadata.read().version(),
            PackageVersion::from_parts(u16::MAX, 2, 3)
        );
        assert!(
            project
                .version()
                .ptr_eq(&shared.shared_string_store().get("65535.2.3"))
        );
    }

    #[test]
    fn invalid_names_leave_metadata_unchanged() {
        let project = project_data();
        let original = project.metadata.read().clone();
        let original_string_count = project.shared_string_store().len();
        for name in ["", "Example", "@scope/", "con", "a/b"] {
            let error = project.set_name(name).unwrap_err();
            assert_eq!(error, ProjectKey::new(name.into()).unwrap_err());
            assert_eq!(*project.metadata.read(), original);
            assert_eq!(project.shared_string_store().len(), original_string_count);
        }
    }

    #[test]
    fn invalid_versions_leave_metadata_unchanged() {
        let project = project_data();
        let original = project.metadata.read().clone();
        let original_string_count = project.shared_string_store().len();
        for version in ["", "1.2", "01.2.3", "65536.2.3", "1.2.3-alpha"] {
            let error = project.set_version(version).unwrap_err();
            assert_eq!(error.category(), MessageCategory::Project);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "project_version_invalid_format"
            );
            assert_eq!(error.translate_data().message_params()["version"], version);
            assert_eq!(*project.metadata.read(), original);
            assert_eq!(project.shared_string_store().len(), original_string_count);
        }
    }
}
