//! Shared file snapshots with explicit invalidation.

use crate::data::component::ComponentFile;
use crate::data::model::ModelFile;
use crate::data::project::ProjectFile;
use crate::formats::{component, model, project};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_common::project::ProjectPackage;
use hrafnix_message::message::Message;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// An immutable file snapshot with a shared currency flag.
///
/// [`FileCache::invalidate`] and [`FileCache::clear`] mark existing handles
/// stale without removing access to their data. The flag does not track
/// filesystem changes automatically.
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
        self.current.load(Ordering::Relaxed)
    }

    /// Permanently marks this snapshot stale.
    fn invalidate(&self) {
        self.current.store(false, Ordering::Relaxed);
    }
}

/// Loaded files indexed by their read inputs.
#[derive(Debug, Default)]
struct FileCacheData {
    /// Project manifests indexed by path.
    projects: HashMap<Utf8PathBuf, Arc<CachedFile<ProjectFile>>>,
    /// Models indexed by path.
    models: HashMap<Utf8PathBuf, Arc<CachedFile<ModelFile>>>,
    /// Components indexed by path, then package provenance.
    components:
        HashMap<Utf8PathBuf, HashMap<Option<ProjectPackage>, Arc<CachedFile<ComponentFile>>>>,
}

/// Thread-safe project, model, and component snapshots shared by cloned handles.
///
/// Successful reads are cached until [`Self::invalidate`] or [`Self::clear`];
/// failed reads are not cached. Hits do not access the filesystem. Invalidate
/// paths after saving, deleting, or externally changing files.
///
/// Entries are not automatically evicted. Retained handles keep snapshots alive.
///
/// Reads do not run semantic or canvas validation. Call [`ModelFile::validate`]
/// or [`ComponentFile::validate`] explicitly on [`CachedFile::file`].
///
/// Reads require absolute paths, as enforced by the underlying file readers.
/// Supplied paths are used unchanged for reading and keying. Paths are not
/// canonicalized; `..` segments and symlink aliases can produce distinct entries.
/// Component keys include package provenance, which affects the loaded source
/// and hashes.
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
    /// Keys include package provenance.
    ///
    /// # Errors
    ///
    /// Propagates read errors from [`component::read_component_file`].
    pub fn read_component_file(
        &self,
        path: &Utf8Path,
        package_information: Option<ProjectPackage>,
    ) -> Result<Arc<CachedFile<ComponentFile>>, Message> {
        if let Some(file) = self
            .cache
            .read()
            .components
            .get(path)
            .and_then(|packages| packages.get(&package_information))
        {
            return Ok(Arc::clone(file));
        }

        let mut cache = self.cache.write();
        if let Some(file) = cache
            .components
            .get(path)
            .and_then(|packages| packages.get(&package_information))
        {
            return Ok(Arc::clone(file));
        }
        let file = Arc::new(CachedFile::new(component::read_component_file(
            path,
            package_information.clone(),
        )?));
        cache
            .components
            .entry(path.to_owned())
            .or_default()
            .insert(package_information, Arc::clone(&file));
        Ok(file)
    }

    /// Removes every cached file at `path`, including all component package variants.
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
        if let Some(packages) = cache.components.remove(path) {
            for file in packages.into_values() {
                file.invalidate();
            }
        }
    }

    /// Removes all cached files across cloned handles.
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
        for file in cache.components.values().flat_map(HashMap::values) {
            file.invalidate();
        }
        *cache = FileCacheData::default();
    }
}
