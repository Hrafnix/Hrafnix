//! Shared file snapshots with explicit invalidation.

use crate::common::file::{
    COMPONENT_EXTENSION, MODEL_EXTENSION, ensure_absolute_path, ensure_file_name,
};
pub use crate::common::file::{FileVersion, FileWriteMode, WriteFailure};
use crate::data::component::ComponentFile;
use crate::data::model::ModelFile;
use crate::data::project::ProjectFile;
use crate::formats::{component, model, project};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_common::paths::{get_components_dir, get_manifest_file, get_models_dir};
use hrafnix_domain::project::ProjectPackage;
use hrafnix_domain::source::ComponentSource;
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// An immutable file snapshot with a shared currency flag.
///
/// [`FileCache::invalidate_project`], [`FileCache::invalidate_model`],
/// [`FileCache::invalidate_component`], [`FileCache::invalidate_models`],
/// [`FileCache::invalidate_components`], [`FileCache::invalidate_root`],
/// [`FileCache::drain`], and [`FileCache::clear`] mark existing handles stale
/// without removing access to their data. The flag does not track filesystem
/// changes automatically.
#[derive(Debug)]
pub struct CachedFile<T> {
    /// Loaded file data.
    file: T,
    /// Version of the exact bytes read or written for this snapshot.
    version: FileVersion,
    /// Whether this snapshot has not been explicitly invalidated.
    current: AtomicBool,
}

impl<T> CachedFile<T> {
    /// Wraps a freshly loaded snapshot.
    const fn new(file: T, version: FileVersion) -> Self {
        Self {
            file,
            version,
            current: AtomicBool::new(true),
        }
    }

    /// Returns the snapshot data, even after invalidation.
    #[must_use]
    pub const fn file(&self) -> &T {
        &self.file
    }

    /// Returns the version associated with this snapshot, even after invalidation.
    #[must_use]
    pub const fn version(&self) -> FileVersion {
        self.version
    }

    /// Returns whether this snapshot has not been explicitly invalidated.
    ///
    /// This is unrelated to semantic file validation.
    #[must_use]
    pub fn is_current(&self) -> bool {
        self.current.load(Ordering::Acquire)
    }

    /// Permanently marks this snapshot stale.
    fn invalidate(&self) {
        self.current.store(false, Ordering::Release);
    }
}

/// Returns whether a cached component snapshot matches the requested package provenance.
fn matches_package_information(
    file: &ComponentFile,
    package_information: Option<&ProjectPackage>,
) -> bool {
    match (file.source(), package_information) {
        (ComponentSource::File { .. }, None) => true,
        (ComponentSource::ExternalFile { package, .. }, Some(expected)) => package == expected,
        _ => false,
    }
}

/// Removes and marks stale every entry directly within `directory`.
///
/// Nested directories, such as dependency packages below a project root, are untouched.
fn remove_in_directory<T>(
    files: &mut HashMap<Utf8PathBuf, Arc<CachedFile<T>>>,
    directory: &Utf8Path,
) {
    files.retain(|path, file| {
        let matches = path.parent() == Some(directory);
        if matches {
            file.invalidate();
        }
        !matches
    });
}

/// Loaded files indexed by path.
#[derive(Debug, Default)]
struct FileCacheData {
    /// Project manifests indexed by path.
    projects: HashMap<Utf8PathBuf, Arc<CachedFile<ProjectFile>>>,
    /// Models indexed by path.
    models: HashMap<Utf8PathBuf, Arc<CachedFile<ModelFile>>>,
    /// Components indexed by path.
    components: HashMap<Utf8PathBuf, Arc<CachedFile<ComponentFile>>>,
}

/// Removes and marks stale the entry at `path`, if any.
///
/// Each format keys a disjoint set of paths (`hrafnix.toml`, `.hxm`, `.hxc`),
/// so only the map for the file's own format needs updating.
fn remove_entry<T>(files: &mut HashMap<Utf8PathBuf, Arc<CachedFile<T>>>, path: &Utf8Path) {
    if let Some(file) = files.remove(path) {
        file.invalidate();
    }
}

/// Invalidates the entry at `path` if the write replaced the file, then returns
/// the write outcome.
fn finish_write<T, E>(
    files: &mut HashMap<Utf8PathBuf, Arc<CachedFile<T>>>,
    path: &Utf8Path,
    result: Result<FileVersion, WriteFailure<E>>,
) -> Result<FileVersion, WriteFailure<E>> {
    if result.is_ok() || matches!(&result, Err(failure) if failure.published_version.is_some()) {
        remove_entry(files, path);
    }
    result
}

/// Thread-safe project, model, and component snapshots shared by cloned handles.
///
/// Successful reads and write-through writes are laundered into the cache's
/// [`SharedStringStore`] and cached until [`Self::invalidate_project`],
/// [`Self::invalidate_model`], [`Self::invalidate_component`],
/// [`Self::invalidate_models`], [`Self::invalidate_components`],
/// [`Self::invalidate_root`], [`Self::drain`], or [`Self::clear`]. Failed reads
/// and writes before replacement do not modify cached entries. Every replacement
/// invalidates the destination's previous snapshot before caching a new one.
/// A write that replaces the file but fails to sync its parent directory invalidates
/// the destination's snapshot and still returns the error. Hits do not access
/// the filesystem.
/// Invalidate paths after deleting or externally changing files, or after writing
/// outside the cache.
///
/// Entries are not automatically evicted. Retained handles keep snapshots alive.
///
/// Reads do not run semantic or canvas validation. Call [`ModelFile::validate`]
/// or [`ComponentFile::validate`] explicitly on [`CachedFile::file`].
///
/// Reads and writes require an absolute `root` path; models and components also
/// require a `snake_case` `file_name` ending in `.hxm` or `.hxc` directly under
/// `<root>/models/<file_name>` and `<root>/components/<file_name>`, respectively
/// (see [`crate::formats`]). Supplied `root` paths are used unchanged for disk
/// access and keying without canonicalization, so `..` segments and symlink
/// aliases in `root` can produce distinct entries. Component reads verify
/// package provenance against the cached snapshot and reload if it differs,
/// replacing and invalidating the previous entry.
///
/// Cache misses, writes, and invalidation are serialized so in-flight operations
/// cannot restore invalidated entries. The write lock is held during disk I/O and
/// parsing/serialization, blocking other reads, including hits on unrelated paths.
#[derive(Debug, Clone)]
pub struct FileCache {
    /// Shared snapshots.
    cache: Arc<RwLock<FileCacheData>>,
    /// Shared string store used to intern cached snapshots on updates.
    shared_string_store: SharedStringStore,
}

impl FileCache {
    /// Creates an empty file cache that interns cached snapshots into `shared_string_store`.
    #[must_use]
    pub fn new(shared_string_store: SharedStringStore) -> Self {
        Self {
            cache: Arc::new(RwLock::new(FileCacheData::default())),
            shared_string_store,
        }
    }

    /// Returns a shared project snapshot for `<root>/hrafnix.toml`, reading from
    /// disk on a cache miss.
    ///
    /// # Errors
    ///
    /// Propagates read errors from [`project::read_project_file`].
    pub fn read_project_file(
        &self,
        root: &Utf8Path,
    ) -> Result<Arc<CachedFile<ProjectFile>>, Message> {
        ensure_absolute_path(root)?;
        let path = get_manifest_file(root);
        if let Some(file) = self.cache.read().projects.get(&path) {
            debug_assert!(
                file.is_current(),
                "stale snapshots must not remain in the cache"
            );
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache.projects.get(&path) {
            debug_assert!(
                file.is_current(),
                "stale snapshots must not remain in the cache"
            );
            return Ok(Arc::clone(file));
        }
        let (mut project_file, version) = project::read_versioned_project(root)?;
        project_file.launder(&self.shared_string_store);
        let file = Arc::new(CachedFile::new(project_file, version));
        cache.projects.insert(path, Arc::clone(&file));
        Ok(file)
    }

    /// Returns a shared model snapshot for `<root>/models/<file_name>`, reading
    /// from disk on a cache miss.
    ///
    /// Requires a `snake_case` `.hxm` file name directly within `models/`.
    ///
    /// # Errors
    ///
    /// Propagates read errors from [`model::read_model_file`].
    pub fn read_model_file(
        &self,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<Arc<CachedFile<ModelFile>>, Message> {
        ensure_absolute_path(root)?;
        ensure_file_name(file_name, MODEL_EXTENSION)?;
        let path = get_models_dir(root).join(file_name);
        if let Some(file) = self.cache.read().models.get(&path) {
            debug_assert!(
                file.is_current(),
                "stale snapshots must not remain in the cache"
            );
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache.models.get(&path) {
            debug_assert!(
                file.is_current(),
                "stale snapshots must not remain in the cache"
            );
            return Ok(Arc::clone(file));
        }
        let (mut model_file, version) = model::read_versioned_model(root, file_name)?;
        model_file.launder(&self.shared_string_store);
        let file = Arc::new(CachedFile::new(model_file, version));
        cache.models.insert(path, Arc::clone(&file));
        Ok(file)
    }

    /// Returns a shared component snapshot for `<root>/components/<file_name>`,
    /// reading from disk on a cache miss.
    ///
    /// Requires a `snake_case` `.hxc` file name directly within `components/`.
    ///
    /// If the path is cached with different package provenance, reloads from disk
    /// and marks the replaced handle stale. Each path is expected to have a single
    /// provenance; alternating provenances for one path reload on every switch.
    ///
    /// # Errors
    ///
    /// Propagates read errors from [`component::read_component_file`].
    pub fn read_component_file(
        &self,
        root: &Utf8Path,
        file_name: &Utf8Path,
        package_information: Option<&ProjectPackage>,
    ) -> Result<Arc<CachedFile<ComponentFile>>, Message> {
        ensure_absolute_path(root)?;
        ensure_file_name(file_name, COMPONENT_EXTENSION)?;
        let path = get_components_dir(root).join(file_name);
        if let Some(file) = self
            .cache
            .read()
            .components
            .get(&path)
            .filter(|file| matches_package_information(file.file(), package_information))
        {
            debug_assert!(
                file.is_current(),
                "stale snapshots must not remain in the cache"
            );
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache
            .components
            .get(&path)
            .filter(|file| matches_package_information(file.file(), package_information))
        {
            debug_assert!(
                file.is_current(),
                "stale snapshots must not remain in the cache"
            );
            return Ok(Arc::clone(file));
        }
        let (mut component_file, version) =
            component::read_versioned_component(root, file_name, package_information)?;
        debug_assert!(matches_package_information(
            &component_file,
            package_information
        ));
        component_file.launder(&self.shared_string_store);
        let file = Arc::new(CachedFile::new(component_file, version));
        if let Some(previous) = cache.components.insert(path, Arc::clone(&file)) {
            previous.invalidate();
        }
        Ok(file)
    }

    /// Writes a project manifest to `<root>/hrafnix.toml` and caches the written snapshot.
    ///
    /// Requires an absolute `root` path. Marks any previously cached handle at that
    /// path stale across cache clones. Failures before replacement leave cached
    /// entries unchanged; post-replacement directory-sync failures invalidate the
    /// destination's snapshot.
    ///
    /// # Errors
    ///
    /// Returns a localized error if `root` is relative, or propagates write errors
    /// from [`project::write_project_file`].
    pub fn write_project_file(
        &self,
        mut project_file: ProjectFile,
        root: &Utf8Path,
    ) -> Result<(), Message> {
        ensure_absolute_path(root)?;
        let path = get_manifest_file(root);
        let mut cache = self.cache.write();
        let version = finish_write(
            &mut cache.projects,
            &path,
            project::write_project(&project_file, root),
        )
        .map_err(|failure| *failure.error)?;
        project_file.launder(&self.shared_string_store);
        cache
            .projects
            .insert(path, Arc::new(CachedFile::new(project_file, version)));
        Ok(())
    }

    /// Writes a model file to `<root>/models/<file_name>` and caches the written snapshot.
    ///
    /// Requires an absolute `root` path and a `snake_case` `.hxm` `file_name`
    /// directly within `models/`.
    /// Marks any previously cached handle at that path stale across cache clones.
    /// Failures before replacement leave cached entries unchanged; post-replacement
    /// directory-sync failures invalidate the destination's snapshot.
    ///
    /// # Errors
    ///
    /// Returns a localized error if `root` is relative or `file_name` is invalid,
    /// or propagates validation and write errors from [`model::write_model_file`].
    pub fn write_model_file(
        &self,
        model_file: ModelFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<(), MessageCollector> {
        self.write_model_file_mode(model_file, root, file_name, FileWriteMode::Replace)
            .map(|_| ())
            .map_err(|failure| failure.error)
    }

    /// Atomically creates and caches a model without overwriting an existing path.
    ///
    /// # Errors
    ///
    /// Returns filename, validation, or I/O errors, including an existing destination.
    pub fn create_model_file(
        &self,
        model_file: ModelFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<(), MessageCollector> {
        self.write_model_file_mode(model_file, root, file_name, FileWriteMode::Create)
            .map(|_| ())
            .map_err(|failure| failure.error)
    }

    /// Writes and updates the cache with the chosen destination policy.
    ///
    /// The version check uses disk, not the cache, and is serialized with
    /// publication by all library writers in this process. External writers can
    /// still modify the destination between the check and the atomic replacement.
    ///
    /// # Errors
    ///
    /// Returns validation, conflict, or I/O diagnostics. A failure after
    /// publication includes the published version and invalidates the cache entry.
    pub fn write_model_file_mode(
        &self,
        mut model_file: ModelFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
        mode: FileWriteMode,
    ) -> Result<FileVersion, WriteFailure<MessageCollector>> {
        ensure_absolute_path(root).map_err(MessageCollector::from)?;
        ensure_file_name(file_name, MODEL_EXTENSION).map_err(MessageCollector::from)?;
        let path = get_models_dir(root).join(file_name);
        let mut cache = self.cache.write();
        let version = finish_write(
            &mut cache.models,
            &path,
            model::write_model(&model_file, root, file_name, mode),
        )?;
        model_file.launder(&self.shared_string_store);
        cache
            .models
            .insert(path, Arc::new(CachedFile::new(model_file, version)));
        Ok(version)
    }

    /// Writes a component file to `<root>/components/<file_name>` and caches the
    /// written snapshot.
    ///
    /// Requires an absolute `root` path, a `snake_case` `.hxc` `file_name` directly
    /// within `components/`, and a local [`ComponentSource::File`] whose path is
    /// `<file_name>`; external package components cannot be written.
    /// Marks any previously cached handle at that path stale across cache clones.
    /// Failures before replacement leave cached entries unchanged; post-replacement
    /// directory-sync failures invalidate the destination's snapshot.
    ///
    /// # Errors
    ///
    /// Returns a localized error if `root` is relative, `file_name` is invalid, or
    /// the source does not match the destination, or propagates validation and
    /// write errors from [`component::write_component_file`].
    pub fn write_component_file(
        &self,
        component_file: ComponentFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<(), MessageCollector> {
        self.write_component_file_mode(component_file, root, file_name, FileWriteMode::Replace)
            .map(|_| ())
            .map_err(|failure| failure.error)
    }

    /// Atomically creates and caches a component without overwriting an existing path.
    ///
    /// # Errors
    ///
    /// Returns filename, validation, source-provenance, or I/O errors, including an existing destination.
    pub fn create_component_file(
        &self,
        component_file: ComponentFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<(), MessageCollector> {
        self.write_component_file_mode(component_file, root, file_name, FileWriteMode::Create)
            .map(|_| ())
            .map_err(|failure| failure.error)
    }

    /// Writes and updates the cache with the chosen destination policy.
    ///
    /// See [`Self::write_model_file_mode`] for version checks and publication behavior.
    ///
    /// # Errors
    ///
    /// Returns validation, conflict, or I/O diagnostics, including source mismatch.
    pub fn write_component_file_mode(
        &self,
        mut component_file: ComponentFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
        mode: FileWriteMode,
    ) -> Result<FileVersion, WriteFailure<MessageCollector>> {
        ensure_absolute_path(root).map_err(MessageCollector::from)?;
        ensure_file_name(file_name, COMPONENT_EXTENSION).map_err(MessageCollector::from)?;
        let path = get_components_dir(root).join(file_name);
        let mut cache = self.cache.write();
        let version = finish_write(
            &mut cache.components,
            &path,
            component::write_component(&component_file, root, file_name, mode),
        )?;
        component_file.launder(&self.shared_string_store);
        cache
            .components
            .insert(path, Arc::new(CachedFile::new(component_file, version)));
        Ok(version)
    }

    /// Removes the cached project manifest at `<root>/hrafnix.toml`.
    ///
    /// Does nothing if `root` is not absolute; debug builds panic instead to
    /// surface caller bugs. Marks previously returned handles
    /// stale across all cache clones;
    /// their snapshot data remains readable. Does not access the filesystem or
    /// invalidate files referencing this path.
    pub fn invalidate_project(&self, root: &Utf8Path) {
        let valid = ensure_absolute_path(root).is_ok();
        debug_assert!(valid, "invalid project cache root '{root}'");
        if !valid {
            return;
        }
        remove_entry(&mut self.cache.write().projects, &get_manifest_file(root));
    }

    /// Removes the cached model at `<root>/models/<file_name>`.
    ///
    /// Does nothing if `root` is not absolute or `file_name` is not a valid model
    /// file name; debug builds panic instead to surface caller bugs. Otherwise
    /// behaves like [`Self::invalidate_project`].
    pub fn invalidate_model(&self, root: &Utf8Path, file_name: &Utf8Path) {
        let valid = ensure_absolute_path(root).is_ok()
            && ensure_file_name(file_name, MODEL_EXTENSION).is_ok();
        debug_assert!(valid, "invalid model cache key '{root}', '{file_name}'");
        if !valid {
            return;
        }
        remove_entry(
            &mut self.cache.write().models,
            &get_models_dir(root).join(file_name),
        );
    }

    /// Removes the cached component at `<root>/components/<file_name>`.
    ///
    /// Does nothing if `root` is not absolute or `file_name` is not a valid
    /// component file name; debug builds panic instead to surface caller bugs.
    /// Otherwise behaves like [`Self::invalidate_project`].
    pub fn invalidate_component(&self, root: &Utf8Path, file_name: &Utf8Path) {
        let valid = ensure_absolute_path(root).is_ok()
            && ensure_file_name(file_name, COMPONENT_EXTENSION).is_ok();
        debug_assert!(valid, "invalid component cache key '{root}', '{file_name}'");
        if !valid {
            return;
        }
        remove_entry(
            &mut self.cache.write().components,
            &get_components_dir(root).join(file_name),
        );
    }

    /// Removes every cached model at `<root>/models/<file_name>`.
    ///
    /// Does nothing if `root` is not absolute; debug builds panic instead to
    /// surface caller bugs. Roots are matched exactly as supplied, so nested
    /// roots (such as dependency packages) are untouched. Otherwise behaves like
    /// [`Self::invalidate_project`].
    pub fn invalidate_models(&self, root: &Utf8Path) {
        let valid = ensure_absolute_path(root).is_ok();
        debug_assert!(valid, "invalid model cache root '{root}'");
        if !valid {
            return;
        }
        remove_in_directory(&mut self.cache.write().models, &get_models_dir(root));
    }

    /// Removes every cached component at `<root>/components/<file_name>`, for all
    /// package provenances.
    ///
    /// Does nothing if `root` is not absolute; debug builds panic instead to
    /// surface caller bugs. Roots are matched exactly as supplied, so nested
    /// roots (such as dependency packages) are untouched. Otherwise behaves like
    /// [`Self::invalidate_project`].
    pub fn invalidate_components(&self, root: &Utf8Path) {
        let valid = ensure_absolute_path(root).is_ok();
        debug_assert!(valid, "invalid component cache root '{root}'");
        if !valid {
            return;
        }
        remove_in_directory(
            &mut self.cache.write().components,
            &get_components_dir(root),
        );
    }

    /// Removes the cached project manifest, models, and components for `root`.
    ///
    /// Equivalent to [`Self::invalidate_project`], [`Self::invalidate_models`], and
    /// [`Self::invalidate_components`] applied atomically. Does nothing if `root`
    /// is not absolute; debug builds panic instead to surface caller bugs. Nested
    /// roots (such as dependency packages) are untouched.
    pub fn invalidate_root(&self, root: &Utf8Path) {
        let valid = ensure_absolute_path(root).is_ok();
        debug_assert!(valid, "invalid cache root '{root}'");
        if !valid {
            return;
        }
        let mut cache = self.cache.write();
        remove_entry(&mut cache.projects, &get_manifest_file(root));
        remove_in_directory(&mut cache.models, &get_models_dir(root));
        remove_in_directory(&mut cache.components, &get_components_dir(root));
    }

    /// Removes all cached files across cloned handles while retaining allocated capacity.
    ///
    /// Marks all previously returned handles stale; their data remains readable.
    pub fn drain(&self) {
        let mut cache = self.cache.write();
        for (_, file) in cache.projects.drain() {
            file.invalidate();
        }
        for (_, file) in cache.models.drain() {
            file.invalidate();
        }
        for (_, file) in cache.components.drain() {
            file.invalidate();
        }
    }

    /// Removes all cached files across cloned handles and releases allocated capacity.
    ///
    /// Marks all previously returned handles stale; their data remains readable.
    pub fn clear(&self) {
        let mut cache = self.cache.write();
        for file in cache.projects.values() {
            file.invalidate();
        }
        for file in cache.models.values() {
            file.invalidate();
        }
        for file in cache.components.values() {
            file.invalidate();
        }
        *cache = FileCacheData::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_message::message::MessageCategory;
    use std::fs;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn write_errors_invalidate_only_after_replacement() {
        let directory = test_directory();
        let root = &directory.0;
        let path = get_manifest_file(root);
        let sibling_path = root.join("other/hrafnix.toml");
        let (file, version) = project::read_versioned_project(root).unwrap();
        let previous = Arc::new(CachedFile::new(file, version));
        let sibling = Arc::new(CachedFile::new(previous.file().clone(), version));
        let mut projects = HashMap::from([
            (path.clone(), Arc::clone(&previous)),
            (sibling_path.clone(), Arc::clone(&sibling)),
        ]);
        let before_replacement = Message::error_with_param(
            MessageCategory::File,
            "files_io_permission_denied",
            "path",
            path.as_str(),
        );
        assert_eq!(
            finish_write(
                &mut projects,
                &path,
                Err(WriteFailure::<Message>::from(before_replacement.clone())),
            ),
            Err(WriteFailure::from(before_replacement))
        );
        assert!(previous.is_current());
        assert!(Arc::ptr_eq(projects.get(&path).unwrap(), &previous));

        let after_replacement = Message::error_with_param(
            MessageCategory::File,
            "files_io_replaced_sync_failed",
            "path",
            path.as_str(),
        );
        assert_eq!(
            finish_write(
                &mut projects,
                &path,
                Err(WriteFailure {
                    error: after_replacement.clone(),
                    published_version: Some(version),
                }),
            ),
            Err(WriteFailure {
                error: after_replacement,
                published_version: Some(version),
            })
        );
        assert!(!previous.is_current());
        assert!(!projects.contains_key(&path));
        assert!(sibling.is_current());
        assert!(Arc::ptr_eq(projects.get(&sibling_path).unwrap(), &sibling));
    }

    struct TempDir(Utf8PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    fn test_directory() -> TempDir {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let directory = loop {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "hrafnix-file-cache-test-{}-{id}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => break TempDir(Utf8PathBuf::try_from(path).unwrap()),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("Failed to create test directory: {error}"),
            }
        };
        let root = &directory.0;
        fs::write(
            get_manifest_file(root),
            "file-version = \"1\"\n[package]\nname = \"example\"\nversion = \"1.2.3\"\n",
        )
        .unwrap();
        let fixture_dir = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        fs::create_dir_all(get_models_dir(root)).unwrap();
        fs::create_dir_all(get_components_dir(root)).unwrap();
        fs::copy(
            fixture_dir.join("minimal.hxm"),
            get_models_dir(root).join("minimal.hxm"),
        )
        .unwrap();
        fs::copy(
            fixture_dir.join("minimal.hxc"),
            get_components_dir(root).join("minimal.hxc"),
        )
        .unwrap();
        directory
    }

    #[test]
    fn drain_retains_capacity_and_clear_releases_capacity() {
        let directory = test_directory();
        let root = &directory.0;
        let model_name = Utf8Path::new("minimal.hxm");
        let component_name = Utf8Path::new("minimal.hxc");

        let cache = FileCache::new(SharedStringStore::new());
        let first_project = cache.read_project_file(root).unwrap();
        let first_model = cache.read_model_file(root, model_name).unwrap();
        let first_component = cache
            .read_component_file(root, component_name, None)
            .unwrap();
        cache.drain();
        assert!(!first_project.is_current());
        assert!(!first_model.is_current());
        assert!(!first_component.is_current());
        {
            let data = cache.cache.read();
            assert!(data.projects.is_empty());
            assert!(data.models.is_empty());
            assert!(data.components.is_empty());
            assert!(data.projects.capacity() > 0);
            assert!(data.models.capacity() > 0);
            assert!(data.components.capacity() > 0);
        }

        let second_project = cache.read_project_file(root).unwrap();
        let second_model = cache.read_model_file(root, model_name).unwrap();
        let second_component = cache
            .read_component_file(root, component_name, None)
            .unwrap();
        cache.clear();
        assert!(!second_project.is_current());
        assert!(!second_model.is_current());
        assert!(!second_component.is_current());
        {
            let data = cache.cache.read();
            assert!(data.projects.is_empty());
            assert!(data.models.is_empty());
            assert!(data.components.is_empty());
            assert_eq!(data.projects.capacity(), 0);
            assert_eq!(data.models.capacity(), 0);
            assert_eq!(data.components.capacity(), 0);
        }
    }
}
