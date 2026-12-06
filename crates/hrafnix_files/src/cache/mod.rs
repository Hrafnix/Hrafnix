//! Shared file snapshots with explicit invalidation.

use crate::common::file::{WriteFailure, ensure_absolute_path, ensure_file_name};
use crate::data::component::ComponentFile;
use crate::data::model::ModelFile;
use crate::data::project::ProjectFile;
use crate::formats::{component, model, project};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_common::paths::{get_components_dir, get_manifest_file, get_models_dir};
use hrafnix_common::project::ProjectPackage;
use hrafnix_common::source::ComponentSource;
use hrafnix_message::message::Message;
use hrafnix_shareable_string::SharedStringStore;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// An immutable file snapshot with a shared currency flag.
///
/// [`FileCache::invalidate_project`], [`FileCache::invalidate_model`],
/// [`FileCache::invalidate_component`], [`FileCache::invalidate_prefix`],
/// [`FileCache::drain`], and [`FileCache::clear`] mark existing handles stale
/// without removing access to their data. The flag does not track filesystem
/// changes automatically.
#[derive(Debug)]
pub struct CachedFile<T> {
    /// Loaded file data.
    file: T,
    /// Whether this snapshot has not been explicitly invalidated.
    current: AtomicBool,
}

impl<T> CachedFile<T> {
    /// Wraps a freshly loaded snapshot.
    const fn new(file: T) -> Self {
        Self {
            file,
            current: AtomicBool::new(true),
        }
    }

    /// Returns the snapshot data, even after invalidation.
    #[must_use]
    pub const fn file(&self) -> &T {
        &self.file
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

/// Removes and marks stale every entry at or under `prefix`.
fn remove_prefixed<T>(files: &mut HashMap<Utf8PathBuf, Arc<CachedFile<T>>>, prefix: &Utf8Path) {
    files.retain(|path, file| {
        let matches = path.starts_with(prefix);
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

impl FileCacheData {
    /// Removes and marks stale every cached format at `path`.
    fn invalidate(&mut self, path: &Utf8Path) {
        if let Some(file) = self.projects.remove(path) {
            file.invalidate();
        }
        if let Some(file) = self.models.remove(path) {
            file.invalidate();
        }
        if let Some(file) = self.components.remove(path) {
            file.invalidate();
        }
    }

    /// Invalidates every format at `path` if the write replaced the file, then
    /// returns the write outcome.
    fn finish_write<E>(
        &mut self,
        path: &Utf8Path,
        result: Result<(), WriteFailure<E>>,
    ) -> Result<(), E> {
        match result {
            Ok(()) => {
                self.invalidate(path);
                Ok(())
            }
            Err(failure) => {
                if failure.replaced {
                    self.invalidate(path);
                }
                Err(failure.error)
            }
        }
    }
}

/// Thread-safe project, model, and component snapshots shared by cloned handles.
///
/// Successful reads and write-through writes are laundered into the cache's
/// [`SharedStringStore`] and cached until [`Self::invalidate_project`],
/// [`Self::invalidate_model`], [`Self::invalidate_component`],
/// [`Self::invalidate_prefix`], [`Self::drain`], or [`Self::clear`]. Failed reads
/// and writes before replacement do not modify cached entries. Every replacement
/// invalidates the destination across all format maps before caching a new snapshot.
/// A write that replaces the file but fails to sync its parent directory invalidates
/// all formats at the destination and still returns the error. Hits do not access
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
/// require a single `file_name` directly under `models/<file_name>` and
/// `components/<file_name>`, respectively (nested paths and `.`/`..` segments are
/// rejected). Supplied `root` paths are used unchanged for disk access and keying
/// without canonicalization, so `..` segments and symlink aliases in `root` can
/// produce distinct entries. Component reads verify package provenance against the
/// cached snapshot and reload if it differs, replacing and invalidating the
/// previous entry.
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
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache.projects.get(&path) {
            return Ok(Arc::clone(file));
        }
        let mut project_file = project::read_project_file(root)?;
        project_file.launder(&self.shared_string_store);
        let file = Arc::new(CachedFile::new(project_file));
        cache.projects.insert(path, Arc::clone(&file));
        Ok(file)
    }

    /// Returns a shared model snapshot for `<root>/models/<file_name>`, reading
    /// from disk on a cache miss.
    ///
    /// Requires a single file name; nested paths and `.`/`..` segments are rejected.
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
        ensure_file_name(file_name)?;
        let path = get_models_dir(root).join(file_name);
        if let Some(file) = self.cache.read().models.get(&path) {
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache.models.get(&path) {
            return Ok(Arc::clone(file));
        }
        let mut model_file = model::read_model_file(root, file_name)?;
        model_file.launder(&self.shared_string_store);
        let file = Arc::new(CachedFile::new(model_file));
        cache.models.insert(path, Arc::clone(&file));
        Ok(file)
    }

    /// Returns a shared component snapshot for `<root>/components/<file_name>`,
    /// reading from disk on a cache miss.
    ///
    /// Requires a single file name; nested paths and `.`/`..` segments are rejected.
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
        ensure_file_name(file_name)?;
        let path = get_components_dir(root).join(file_name);
        if let Some(file) = self
            .cache
            .read()
            .components
            .get(&path)
            .filter(|file| matches_package_information(file.file(), package_information))
        {
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache
            .components
            .get(&path)
            .filter(|file| matches_package_information(file.file(), package_information))
        {
            return Ok(Arc::clone(file));
        }
        let mut component_file =
            component::read_component_file(root, file_name, package_information)?;
        component_file.launder(&self.shared_string_store);
        let file = Arc::new(CachedFile::new(component_file));
        if let Some(previous) = cache.components.insert(path, Arc::clone(&file)) {
            previous.invalidate();
        }
        Ok(file)
    }

    /// Writes a project manifest to `<root>/hrafnix.toml` and caches the written snapshot.
    ///
    /// Requires an absolute `root` path. Marks any previously cached handle at that
    /// path stale across all formats and cache clones. Failures before replacement
    /// leave cached entries unchanged; post-replacement directory-sync failures
    /// invalidate every format at the destination.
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
        cache.finish_write(&path, project::write_project(&project_file, root))?;
        project_file.launder(&self.shared_string_store);
        cache
            .projects
            .insert(path, Arc::new(CachedFile::new(project_file)));
        Ok(())
    }

    /// Writes a model file to `<root>/models/<file_name>` and caches the written snapshot.
    ///
    /// Requires an absolute `root` path and a single `file_name` directly within
    /// `models/`; nested paths and `.`/`..` segments are rejected.
    /// Marks any previously cached handle at that path stale across all formats
    /// and cache clones. Failures before replacement leave cached entries unchanged;
    /// post-replacement directory-sync failures invalidate every format at the destination.
    ///
    /// # Errors
    ///
    /// Returns a localized error if `root` is relative or `file_name` is invalid,
    /// or propagates validation and write errors from [`model::write_model_file`].
    pub fn write_model_file(
        &self,
        mut model_file: ModelFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<(), Vec<Message>> {
        ensure_absolute_path(root).map_err(|error| vec![error])?;
        ensure_file_name(file_name).map_err(|error| vec![error])?;
        let path = get_models_dir(root).join(file_name);
        let mut cache = self.cache.write();
        cache.finish_write(&path, model::write_model(&model_file, root, file_name))?;
        model_file.launder(&self.shared_string_store);
        cache
            .models
            .insert(path, Arc::new(CachedFile::new(model_file)));
        Ok(())
    }

    /// Writes a component file to `<root>/components/<file_name>` and caches the
    /// written snapshot.
    ///
    /// Requires an absolute `root` path, a single `file_name` directly within
    /// `components/` (nested paths and `.`/`..` segments are rejected), and a
    /// file-backed source whose path is `<file_name>`.
    /// Marks any previously cached handle at that path stale across all formats
    /// and cache clones. Failures before replacement leave cached entries unchanged;
    /// post-replacement directory-sync failures invalidate every format at the destination.
    ///
    /// # Errors
    ///
    /// Returns a localized error if `root` is relative, `file_name` is invalid, or
    /// the source does not match the destination, or propagates validation and
    /// write errors from [`component::write_component_file`].
    pub fn write_component_file(
        &self,
        mut component_file: ComponentFile,
        root: &Utf8Path,
        file_name: &Utf8Path,
    ) -> Result<(), Vec<Message>> {
        ensure_absolute_path(root).map_err(|error| vec![error])?;
        ensure_file_name(file_name).map_err(|error| vec![error])?;
        let path = get_components_dir(root).join(file_name);
        let mut cache = self.cache.write();
        cache.finish_write(
            &path,
            component::write_component(&component_file, root, file_name),
        )?;
        component_file.launder(&self.shared_string_store);
        cache
            .components
            .insert(path, Arc::new(CachedFile::new(component_file)));
        Ok(())
    }

    /// Removes every cached file at `<root>/hrafnix.toml`.
    ///
    /// Does nothing if `root` is not absolute. Removes all formats cached at the
    /// resolved path, since a single file can alias across formats with different
    /// roots. Marks previously returned handles stale across all cache clones;
    /// their snapshot data remains readable. Does not access the filesystem or
    /// invalidate files referencing this path.
    pub fn invalidate_project(&self, root: &Utf8Path) {
        if ensure_absolute_path(root).is_err() {
            return;
        }
        self.cache.write().invalidate(&get_manifest_file(root));
    }

    /// Removes every cached file at `<root>/models/<file_name>`.
    ///
    /// Does nothing if `root` is not absolute or `file_name` is not a single file
    /// name. Otherwise behaves like [`Self::invalidate_project`].
    pub fn invalidate_model(&self, root: &Utf8Path, file_name: &Utf8Path) {
        if ensure_absolute_path(root).is_err() || ensure_file_name(file_name).is_err() {
            return;
        }
        self.cache
            .write()
            .invalidate(&get_models_dir(root).join(file_name));
    }

    /// Removes every cached file at `<root>/components/<file_name>`.
    ///
    /// Does nothing if `root` is not absolute or `file_name` is not a single file
    /// name. Otherwise behaves like [`Self::invalidate_project`].
    pub fn invalidate_component(&self, root: &Utf8Path, file_name: &Utf8Path) {
        if ensure_absolute_path(root).is_err() || ensure_file_name(file_name).is_err() {
            return;
        }
        self.cache
            .write()
            .invalidate(&get_components_dir(root).join(file_name));
    }

    /// Removes every cached file at or under `prefix`.
    ///
    /// Uses path-component prefix matching ([`Utf8Path::starts_with`]), so `/a/b`
    /// matches `/a/b` and `/a/b/c` but not `/a/bc`. Does nothing if `prefix` is
    /// not absolute, including an empty path. Marks previously returned handles
    /// stale across all cache clones; their snapshot data remains readable.
    /// Does not access the filesystem or invalidate files outside `prefix` that
    /// reference removed paths.
    pub fn invalidate_prefix(&self, prefix: &Utf8Path) {
        if !prefix.is_absolute() {
            return;
        }
        let mut cache = self.cache.write();
        remove_prefixed(&mut cache.projects, prefix);
        remove_prefixed(&mut cache.models, prefix);
        remove_prefixed(&mut cache.components, prefix);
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
        let previous_project = Arc::new(CachedFile::new(project::read_project_file(root).unwrap()));
        let previous_model = Arc::new(CachedFile::new(
            model::read_model_file(root, Utf8Path::new("minimal.hxm")).unwrap(),
        ));
        let previous_component = Arc::new(CachedFile::new(
            component::read_component_file(root, Utf8Path::new("minimal.hxc"), None).unwrap(),
        ));
        let sibling_project = Arc::new(CachedFile::new(previous_project.file().clone()));
        let sibling_model = Arc::new(CachedFile::new(previous_model.file().clone()));
        let sibling_component = Arc::new(CachedFile::new(previous_component.file().clone()));
        let mut cache = FileCacheData {
            projects: HashMap::from([
                (path.clone(), Arc::clone(&previous_project)),
                (sibling_path.clone(), Arc::clone(&sibling_project)),
            ]),
            models: HashMap::from([
                (path.clone(), Arc::clone(&previous_model)),
                (sibling_path.clone(), Arc::clone(&sibling_model)),
            ]),
            components: HashMap::from([
                (path.clone(), Arc::clone(&previous_component)),
                (sibling_path.clone(), Arc::clone(&sibling_component)),
            ]),
        };
        let before_replacement = Message::error_with_param(
            MessageCategory::File,
            "files_io_permission_denied",
            "path",
            path.as_str(),
        );
        assert_eq!(
            cache.finish_write(&path, Err(WriteFailure::from(before_replacement.clone()))),
            Err(before_replacement)
        );
        assert!(previous_project.is_current());
        assert!(previous_model.is_current());
        assert!(previous_component.is_current());
        assert!(Arc::ptr_eq(
            cache.projects.get(&path).unwrap(),
            &previous_project
        ));
        assert!(Arc::ptr_eq(
            cache.models.get(&path).unwrap(),
            &previous_model
        ));
        assert!(Arc::ptr_eq(
            cache.components.get(&path).unwrap(),
            &previous_component
        ));

        let after_replacement = Message::error_with_param(
            MessageCategory::File,
            "files_io_replaced_sync_failed",
            "path",
            path.as_str(),
        );
        assert_eq!(
            cache.finish_write(
                &path,
                Err(WriteFailure {
                    error: after_replacement.clone(),
                    replaced: true,
                }),
            ),
            Err(after_replacement)
        );
        assert!(!previous_project.is_current());
        assert!(!previous_model.is_current());
        assert!(!previous_component.is_current());
        assert!(!cache.projects.contains_key(&path));
        assert!(!cache.models.contains_key(&path));
        assert!(!cache.components.contains_key(&path));
        assert!(sibling_project.is_current());
        assert!(sibling_model.is_current());
        assert!(sibling_component.is_current());
        assert!(Arc::ptr_eq(
            cache.projects.get(&sibling_path).unwrap(),
            &sibling_project
        ));
        assert!(Arc::ptr_eq(
            cache.models.get(&sibling_path).unwrap(),
            &sibling_model
        ));
        assert!(Arc::ptr_eq(
            cache.components.get(&sibling_path).unwrap(),
            &sibling_component
        ));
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
