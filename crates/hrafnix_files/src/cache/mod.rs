//! Shared file snapshots with explicit invalidation.

use crate::data::component::ComponentFile;
use crate::data::model::ModelFile;
use crate::data::project::ProjectFile;
use crate::formats::{component, model, project};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_common::project::ProjectPackage;
use hrafnix_common::source::ComponentSource;
use hrafnix_message::message::Message;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// An immutable file snapshot with a shared currency flag.
///
/// [`FileCache::invalidate`], [`FileCache::invalidate_prefix`],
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

/// Thread-safe project, model, and component snapshots shared by cloned handles.
///
/// Successful reads are cached until [`Self::invalidate`],
/// [`Self::invalidate_prefix`], [`Self::drain`], or [`Self::clear`]; failed
/// reads are not cached. Hits do not access the filesystem. Invalidate paths
/// after saving, deleting, or externally changing files.
///
/// Entries are not automatically evicted. Retained handles keep snapshots alive.
///
/// Reads do not run semantic or canvas validation. Call [`ModelFile::validate`]
/// or [`ComponentFile::validate`] explicitly on [`CachedFile::file`].
///
/// Reads require absolute paths, as enforced by the underlying file readers.
/// Supplied paths are used unchanged for reading and keying. Paths are not
/// canonicalized; `..` segments and symlink aliases can produce distinct entries.
/// Component reads verify package provenance against the cached snapshot and
/// reload if it differs, replacing and invalidating the previous entry.
///
/// Cache misses and invalidation are serialized so in-flight loads cannot
/// restore invalidated entries. The write lock is held during disk I/O and
/// parsing, blocking other reads, including hits on unrelated paths.
#[derive(Debug, Clone, Default)]
pub struct FileCache {
    /// Shared snapshots.
    cache: Arc<RwLock<FileCacheData>>,
}

impl FileCache {
    /// Creates an empty file cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a shared project snapshot, reading from disk on a cache miss.
    ///
    /// # Errors
    ///
    /// Propagates read errors from [`project::read_project_file`].
    pub fn read_project_file(
        &self,
        path: &Utf8Path,
    ) -> Result<Arc<CachedFile<ProjectFile>>, Message> {
        if let Some(file) = self.cache.read().projects.get(path) {
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache.projects.get(path) {
            return Ok(Arc::clone(file));
        }
        let file = Arc::new(CachedFile::new(project::read_project_file(path)?));
        cache.projects.insert(path.to_owned(), Arc::clone(&file));
        Ok(file)
    }

    /// Returns a shared model snapshot, reading from disk on a cache miss.
    ///
    /// # Errors
    ///
    /// Propagates read errors from [`model::read_model_file`].
    pub fn read_model_file(&self, path: &Utf8Path) -> Result<Arc<CachedFile<ModelFile>>, Message> {
        if let Some(file) = self.cache.read().models.get(path) {
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache.models.get(path) {
            return Ok(Arc::clone(file));
        }
        let file = Arc::new(CachedFile::new(model::read_model_file(path)?));
        cache.models.insert(path.to_owned(), Arc::clone(&file));
        Ok(file)
    }

    /// Returns a shared component snapshot, reading from disk on a cache miss.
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
        path: &Utf8Path,
        package_information: Option<&ProjectPackage>,
    ) -> Result<Arc<CachedFile<ComponentFile>>, Message> {
        if let Some(file) = self
            .cache
            .read()
            .components
            .get(path)
            .filter(|file| matches_package_information(file.file(), package_information))
        {
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache
            .components
            .get(path)
            .filter(|file| matches_package_information(file.file(), package_information))
        {
            return Ok(Arc::clone(file));
        }
        let file = Arc::new(CachedFile::new(component::read_component_file(
            path,
            package_information.cloned(),
        )?));
        if let Some(previous) = cache.components.insert(path.to_owned(), Arc::clone(&file)) {
            previous.invalidate();
        }
        Ok(file)
    }

    /// Removes every cached file at `path`.
    ///
    /// Marks previously returned handles stale across all cache clones;
    /// their snapshot data remains readable.
    /// Does not access the filesystem or invalidate files referencing this path.
    pub fn invalidate(&self, path: &Utf8Path) {
        let mut cache = self.cache.write();
        if let Some(file) = cache.projects.remove(path) {
            file.invalidate();
        }
        if let Some(file) = cache.models.remove(path) {
            file.invalidate();
        }
        if let Some(file) = cache.components.remove(path) {
            file.invalidate();
        }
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
    use std::fs;

    struct TempDir(Utf8PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    #[test]
    fn drain_retains_capacity_and_clear_releases_capacity() {
        let directory = std::env::temp_dir().join(format!(
            "hrafnix-file-cache-capacity-test-{}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&directory));
        fs::create_dir_all(&directory).unwrap();
        let directory = TempDir(Utf8PathBuf::try_from(directory).unwrap());
        let project_path = directory.0.join("hrafnix.toml");
        fs::write(
            &project_path,
            "file-version = \"1\"\n[package]\nname = \"example\"\nversion = \"1.2.3\"\n",
        )
        .unwrap();
        let fixture_dir = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let model_path = fixture_dir.join("minimal.hxm");
        let component_path = fixture_dir.join("minimal.hxc");

        let cache = FileCache::new();
        let first_project = cache.read_project_file(&project_path).unwrap();
        let first_model = cache.read_model_file(&model_path).unwrap();
        let first_component = cache.read_component_file(&component_path, None).unwrap();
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

        let second_project = cache.read_project_file(&project_path).unwrap();
        let second_model = cache.read_model_file(&model_path).unwrap();
        let second_component = cache.read_component_file(&component_path, None).unwrap();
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
