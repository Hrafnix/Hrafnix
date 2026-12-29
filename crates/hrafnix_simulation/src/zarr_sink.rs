//! Zarr v3 chunked time-series output sink for simulation runs.
//!
//! Writes component port outputs into a hierarchical Zarr v3 store:
//! - `/` — root group with simulation metadata (`display_name`, `start_time`, `stop_time`,
//!   `time_step`, `total_samples`).
//! - `/time` — 1D `float64` array of sample timestamps in seconds.
//! - `/components/<component_path>/<port>/<var>` (or `/components/<component_path>/<port>/<subport>/<var>`
//!   for multiports) — 1D chunked `float64` arrays for each node variable.

use crate::engine::{SimulationConfig, SimulationOutputSink};
use crate::plan::ExecutionPlan;
use crate::zip_store::{check_archive_publication, write_store_to_zip_unless_interrupted};
use hrafnix_domain::port::PortType;
use hrafnix_keys::{ComponentPath, FileNameKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{NodeData, NodeId, SimulationModel, SimulationNode};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use zarrs::array::codec::GzipCodec;
use zarrs::array::codec::array_to_bytes::pcodec::{
    PcodecCodec, PcodecCodecConfiguration, PcodecCodecConfigurationV1, PcodecCompressionLevel,
};
use zarrs::array::{Array, ArrayBuilder, FillValue, data_type};
use zarrs::filesystem::FilesystemStore;
use zarrs::group::GroupBuilder;
use zarrs::storage::store::MemoryStore;
use zarrs::storage::{ReadableWritableListableStorage, StorePrefix};

/// Default number of time samples buffered per Zarr chunk (65,536 `f64`s = 512 KiB uncompressed).
const DEFAULT_CHUNK_SIZE: usize = 65_536;
/// Default lossless `pcodec` compression level (`0..=12`).
const DEFAULT_PCODEC_LEVEL: u8 = 5;
/// Maximum `pcodec` compression level.
const MAX_PCODEC_LEVEL: u8 = 12;
/// Maximum Gzip compression level.
const MAX_GZIP_LEVEL: u32 = 9;
/// Minimum number of buffered values across all series before chunk work is spread over threads.
const PARALLEL_MIN_VALUES: usize = 262_144;
/// Default project subdirectory for simulation result Zarr stores.
pub const RESULTS_DIR: &str = "results";
/// Subdirectory under `results/` for ad-hoc `hrafnix simulate` runs (`results/simulation/`).
pub const SIMULATION_RESULTS_DIR: &str = "simulation";
/// Subdirectory under `results/` for `hrafnix batch` runs (`results/batch/`).
pub const BATCH_RESULTS_DIR: &str = "batch";
/// Subdirectory under `results/` for `hrafnix test` runs (`results/test/`).
pub const TEST_RESULTS_DIR: &str = "test";

/// Category subdirectory under a project's `results/` directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResultsCategory {
    /// Ad-hoc `hrafnix simulate` runs (`results/simulation/`).
    Simulation,
    /// `hrafnix batch` runs (`results/batch/`).
    Batch,
    /// `hrafnix test` runs (`results/test/`).
    Test,
}

impl ResultsCategory {
    /// Returns the subdirectory name under `results/`.
    #[must_use]
    pub const fn dir_name(self) -> &'static str {
        match self {
            Self::Simulation => SIMULATION_RESULTS_DIR,
            Self::Batch => BATCH_RESULTS_DIR,
            Self::Test => TEST_RESULTS_DIR,
        }
    }
}

/// Formats a Unix timestamp (seconds since `1970-01-01T00:00:00Z`) as compact UTC ISO-8601
/// (`YYYYMMDDTHHMMSSZ`), safe for filenames on all operating systems and chronologically sortable.
#[must_use]
#[allow(clippy::arithmetic_side_effects)]
pub fn format_utc_timestamp(unix_seconds: u64) -> String {
    let seconds_per_day: u64 = 86_400;
    let days = unix_seconds / seconds_per_day;
    let rem = unix_seconds % seconds_per_day;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    // Howard Hinnant's civil-from-days algorithm (proleptic Gregorian calendar).
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = u64::try_from(z - era * 146_097).unwrap_or(0);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = i64::try_from(yoe).unwrap_or(0) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
}

/// Builds a timestamped result folder path under `<project_root>/results/simulation/`:
/// `<project_root>/results/simulation/<sanitized_model_name>_<YYYYMMDDTHHMMSSZ>.hxr`.
#[must_use]
pub fn timestamped_results_path_at(
    project_root: impl AsRef<Path>,
    model_name: &FileNameKey,
    unix_seconds: u64,
) -> PathBuf {
    let stem = model_name.as_str();
    let timestamp = format_utc_timestamp(unix_seconds);
    project_root
        .as_ref()
        .join(RESULTS_DIR)
        .join(SIMULATION_RESULTS_DIR)
        .join(format!("{stem}_{timestamp}.hxr"))
}

/// Builds a timestamped result folder path using the current UTC system time:
/// `<project_root>/results/simulation/<model_name>_<YYYYMMDDTHHMMSSZ>.hxr`.
#[must_use]
pub fn timestamped_results_path(
    project_root: impl AsRef<Path>,
    model_name: &FileNameKey,
) -> PathBuf {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    timestamped_results_path_at(project_root, model_name, now_secs)
}

/// Builds a timestamped single-file result container path under `<project_root>/results/simulation/`:
/// `<project_root>/results/simulation/<model_name>_<YYYYMMDDTHHMMSSZ>.hxrc`.
#[must_use]
pub fn timestamped_single_file_results_path_at(
    project_root: impl AsRef<Path>,
    model_name: &FileNameKey,
    unix_seconds: u64,
) -> PathBuf {
    let stem = model_name.as_str();
    let timestamp = format_utc_timestamp(unix_seconds);
    project_root
        .as_ref()
        .join(RESULTS_DIR)
        .join(SIMULATION_RESULTS_DIR)
        .join(format!("{stem}_{timestamp}.hxrc"))
}

/// Builds a timestamped single-file result container path using the current UTC system time:
/// `<project_root>/results/simulation/<model_name>_<YYYYMMDDTHHMMSSZ>.hxrc`.
#[must_use]
pub fn timestamped_single_file_results_path(
    project_root: impl AsRef<Path>,
    model_name: &FileNameKey,
) -> PathBuf {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    timestamped_single_file_results_path_at(project_root, model_name, now_secs)
}

/// Exclusively reserves a timestamped run directory under `<project_root>/results/<category>/`:
/// `<project_root>/results/<category>/<run_name>_<YYYYMMDDTHHMMSSZ>` (appending `_<n>`
/// if a directory with that timestamp already exists).
///
/// # Errors
///
/// Returns a [`MessageCollector`] if the directory cannot be created.
pub fn reserve_timestamped_run_dir(
    project_root: impl AsRef<Path>,
    category: ResultsCategory,
    run_name: &FileNameKey,
) -> Result<PathBuf, MessageCollector> {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let stem = run_name.as_str();
    let timestamp = format_utc_timestamp(now_secs);
    let base_dir = project_root
        .as_ref()
        .join(RESULTS_DIR)
        .join(category.dir_name())
        .join(format!("{stem}_{timestamp}"));
    reserve_unique_path(&base_dir, |path| std::fs::create_dir(path))
}

/// Maximum number of `_<n>` suffixes tried when a timestamped result path already exists.
const MAX_UNIQUE_PATH_ATTEMPTS: u32 = 10_000;

/// Returns `base` with `_<index>` inserted before its extension (`index == 0` returns `base`).
fn suffixed_path(base: &Path, index: u32) -> PathBuf {
    if index == 0 {
        return base.to_path_buf();
    }
    let stem = base
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file_name = match base.extension() {
        Some(ext) => format!("{stem}_{index}.{}", ext.to_string_lossy()),
        None => format!("{stem}_{index}"),
    };
    base.with_file_name(file_name)
}

/// Returns the reservation shared by both result formats for a given stem.
fn archive_reservation_path(result: &Path) -> PathBuf {
    result.with_extension("hxrc-reservation")
}

/// Returns the staging directory, which is not listed as a saved result.
fn archive_staging_path(archive: &Path) -> PathBuf {
    archive.with_extension("hxrc-staging")
}

/// Outcome of checking whether a path's filename is listed in its parent directory.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirEntryLookup {
    /// The entry is currently listed in the parent directory (e.g. NTFS delete-pending).
    Present,
    /// The parent directory is readable and the entry is absent.
    Absent,
    /// The parent directory could not be read (e.g. ACL denies directory access).
    Unreadable,
}

/// Checks whether `path`'s file name is currently listed in its parent directory.
#[cfg(windows)]
fn lookup_directory_entry(path: &Path) -> DirEntryLookup {
    let (Some(parent), Some(file_name)) = (path.parent(), path.file_name()) else {
        return DirEntryLookup::Unreadable;
    };
    let Ok(entries) = std::fs::read_dir(parent) else {
        return DirEntryLookup::Unreadable;
    };
    if entries
        .flatten()
        .any(|entry| entry.file_name() == file_name)
    {
        DirEntryLookup::Present
    } else {
        DirEntryLookup::Absent
    }
}

/// Classifies and retries Windows NTFS delete-pending `PermissionDenied` errors when creating an
/// exclusive reservation file.
///
/// Only maps `PermissionDenied` to `AlreadyExists` when the entry is positively observed in the
/// directory; retries briefly if a racing unlink just completed; preserves the original error
/// when occupancy cannot be established (e.g. genuine ACL failures).
#[cfg(any(windows, test))]
fn reserve_result_name_with_ops(
    mut open_exclusive: impl FnMut() -> io::Result<()>,
    mut check_metadata: impl FnMut() -> io::Result<()>,
    mut lookup_entry: impl FnMut() -> DirEntryLookup,
) -> io::Result<()> {
    const MAX_WINDOWS_DELETE_PENDING_RETRIES: u32 = 8;
    for attempt in 0..MAX_WINDOWS_DELETE_PENDING_RETRIES {
        match open_exclusive() {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                let has_retry = attempt.saturating_add(1) < MAX_WINDOWS_DELETE_PENDING_RETRIES;
                match check_metadata() {
                    Ok(()) => return Err(io::ErrorKind::AlreadyExists.into()),
                    Err(meta_err) if meta_err.kind() == io::ErrorKind::PermissionDenied => {
                        match lookup_entry() {
                            DirEntryLookup::Present => {
                                return Err(io::ErrorKind::AlreadyExists.into());
                            }
                            DirEntryLookup::Absent if has_retry => {
                                std::thread::yield_now();
                            }
                            DirEntryLookup::Absent | DirEntryLookup::Unreadable => {
                                return Err(err);
                            }
                        }
                    }
                    Err(meta_err) if meta_err.kind() == io::ErrorKind::NotFound && has_retry => {
                        std::thread::yield_now();
                    }
                    Err(_) => return Err(err),
                }
            }
            Err(err) => return Err(err),
        }
    }
    Err(io::ErrorKind::PermissionDenied.into())
}

/// Exclusively reserves a result stem until its reservation file is removed.
fn reserve_result_name(reservation: &Path) -> io::Result<()> {
    #[cfg(not(windows))]
    {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(reservation)
            .map(drop)
    }

    #[cfg(windows)]
    {
        reserve_result_name_with_ops(
            || {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(reservation)
                    .map(drop)
            },
            || std::fs::symlink_metadata(reservation).map(drop),
            || lookup_directory_entry(reservation),
        )
    }
}

/// Fails if any entry, including a dangling symlink, already occupies the path.
fn ensure_result_path_available(path: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
        Err(err) => Err(err),
    }
}

/// Reserves a project archive, its staging directory, and the name of its potential fallback.
fn reserve_archive_and_directory(archive: &Path) -> io::Result<()> {
    let fallback = archive.with_extension("hxr");
    ensure_result_path_available(archive)?;
    ensure_result_path_available(&fallback)?;
    let reservation = archive_reservation_path(archive);
    reserve_result_name(&reservation)?;
    if let Err(err) = ensure_result_path_available(archive)
        .and_then(|()| ensure_result_path_available(&fallback))
        .and_then(|()| std::fs::create_dir(archive_staging_path(archive)))
    {
        std::fs::remove_file(reservation)?;
        return Err(err);
    }
    Ok(())
}

/// Creates a directory result without taking the fallback name of an active archive.
fn reserve_result_directory(directory: &Path) -> io::Result<()> {
    ensure_result_path_available(directory)?;
    let reservation = archive_reservation_path(directory);
    reserve_result_name(&reservation)?;
    let result = std::fs::create_dir(directory);
    std::fs::remove_file(reservation)?;
    result
}

/// Resolves `base` to an absolute path, creates its parent directory, and returns the first
/// `base` / `base_<n>` candidate that `reserve` accepts, skipping candidates that fail with
/// [`io::ErrorKind::AlreadyExists`].
fn reserve_unique_path(
    base: &Path,
    reserve: impl Fn(&Path) -> io::Result<()>,
) -> Result<PathBuf, MessageCollector> {
    let base = std::path::absolute(base).map_err(|err| {
        zarr_error(
            "simulation_zarr_store_open",
            &base.display().to_string(),
            &err,
        )
    })?;
    if let Some(parent) = base.parent() {
        std::fs::create_dir_all(parent).map_err(|err| {
            zarr_error(
                "simulation_zarr_store_open",
                &parent.display().to_string(),
                &err,
            )
        })?;
    }
    for index in 0..MAX_UNIQUE_PATH_ATTEMPTS {
        let candidate = suffixed_path(&base, index);
        match reserve(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => {
                return Err(zarr_error(
                    "simulation_zarr_store_open",
                    &candidate.display().to_string(),
                    &err,
                ));
            }
        }
    }
    Err(zarr_error(
        "simulation_zarr_store_open",
        &base.display().to_string(),
        &io::Error::from(io::ErrorKind::AlreadyExists),
    ))
}

/// Compression codec used for Zarr v3 time-series chunks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZarrCompression {
    /// Store uncompressed `float64` chunks.
    None,
    /// Gzip byte-stream compression (`level` clamped to `0..=9`).
    Gzip(u32),
    /// Lossless numerical `pcodec` compression (`level` clamped to `0..=12`),
    /// purpose-built for smooth floating-point time series.
    Pcodec(u8),
}

/// Self-contained snapshot of a simulated model and its transitive project dependencies,
/// stored under the Zarr v3 `/snapshot` group for reproducible run archives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSnapshot {
    /// Project-relative path of the root model file (for example, `"models/spring_mass.hxm"`).
    model_path: String,
    /// Exact UTF-8 contents of `hrafnix.toml`, if present.
    manifest: Option<String>,
    /// Project-relative paths (forward-slash normalized) mapped to exact UTF-8 file contents
    /// (the root `.hxm` model and all transitive `.hxc` component dependencies).
    files: BTreeMap<String, String>,
}

impl ModelSnapshot {
    /// Creates a new model snapshot for the given project-relative `model_path`.
    #[must_use]
    pub fn new(model_path: impl Into<String>) -> Self {
        Self {
            model_path: normalize_rel_path(&model_path.into()),
            manifest: None,
            files: BTreeMap::new(),
        }
    }

    /// Attaches the project manifest (`hrafnix.toml`) contents.
    #[must_use]
    pub fn with_manifest(mut self, manifest: impl Into<String>) -> Self {
        self.manifest = Some(manifest.into());
        self
    }

    /// Inserts a project-relative file and its exact UTF-8 contents into the snapshot.
    pub fn insert_file(&mut self, relative_path: impl AsRef<str>, contents: impl Into<String>) {
        self.files
            .insert(normalize_rel_path(relative_path.as_ref()), contents.into());
    }

    /// Returns the project-relative path of the root model file.
    #[must_use]
    pub fn model_path(&self) -> &str {
        &self.model_path
    }

    /// Returns the captured `hrafnix.toml` manifest contents, if present.
    #[must_use]
    pub fn manifest(&self) -> Option<&str> {
        self.manifest.as_deref()
    }

    /// Returns the captured project files keyed by normalized project-relative path.
    #[must_use]
    pub const fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }
}

/// Normalizes a project-relative path to forward slashes for portable Zarr metadata.
fn normalize_rel_path(path: &str) -> String {
    path.replace('\\', "/")
}

/// Configuration options for [`ZarrOutputSink`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZarrOutputOptions {
    /// Number of time samples per chunk along the `time` axis (must be >= 1).
    chunk_size: usize,
    /// Chunk compression codec.
    compression: ZarrCompression,
    /// Optional set of component signal paths (relative to `/components/`) to record.
    ///
    /// When `None`, every port variable in the model is recorded. `/time` is always recorded.
    recorded_signals: Option<BTreeSet<String>>,
}

impl ZarrOutputOptions {
    /// Creates Zarr output options with default chunk size (`65_536`) and lossless `pcodec`
    /// compression at level `5`, recording all model signals.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            chunk_size: DEFAULT_CHUNK_SIZE,
            compression: ZarrCompression::Pcodec(DEFAULT_PCODEC_LEVEL),
            recorded_signals: None,
        }
    }

    /// Sets the number of time samples per chunk (clamped to at least `1`).
    #[must_use]
    pub const fn with_chunk_size(mut self, chunk_size: usize) -> Self {
        self.chunk_size = if chunk_size == 0 { 1 } else { chunk_size };
        self
    }

    /// Sets the chunk compression codec (clamping codec levels to their valid ranges).
    #[must_use]
    pub fn with_compression(mut self, compression: ZarrCompression) -> Self {
        self.compression = match compression {
            ZarrCompression::None => ZarrCompression::None,
            ZarrCompression::Gzip(level) => ZarrCompression::Gzip(level.min(MAX_GZIP_LEVEL)),
            ZarrCompression::Pcodec(level) => ZarrCompression::Pcodec(level.min(MAX_PCODEC_LEVEL)),
        };
        self
    }

    /// Restricts recorded component signals to `signals` (decoded paths relative to
    /// `/components/`, e.g. `"mass/b/position"`). `/time` is always recorded.
    #[must_use]
    pub fn with_recorded_signals<I, S>(mut self, signals: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.recorded_signals = Some(signals.into_iter().map(Into::into).collect());
        self
    }

    /// Returns the configured chunk size in samples.
    #[must_use]
    pub const fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Returns the configured chunk compression codec.
    #[must_use]
    pub const fn compression(&self) -> ZarrCompression {
        self.compression
    }

    /// Returns the optional signal filter (paths relative to `/components/`).
    #[must_use]
    pub const fn recorded_signals(&self) -> Option<&BTreeSet<String>> {
        self.recorded_signals.as_ref()
    }
}

impl Default for ZarrOutputOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// A single 1D Zarr time-series array with an in-memory chunk write buffer.
struct ChunkedSeries {
    /// Backing Zarr v3 array.
    array: Array<dyn zarrs::storage::ReadableWritableListableStorageTraits>,
    /// In-memory buffer accumulating up to `chunk_size` samples before flushing.
    buffer: Vec<f64>,
    /// Number of full chunks already written.
    flushed_chunks: u64,
}

impl fmt::Debug for ChunkedSeries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChunkedSeries")
            .field("path", &self.array.path().as_str())
            .field("buffered", &self.buffer.len())
            .field("flushed_chunks", &self.flushed_chunks)
            .finish()
    }
}

impl ChunkedSeries {
    /// Creates a new 1D `float64` Zarr array at `path` and persists its initial metadata.
    fn create(
        store: &ReadableWritableListableStorage,
        path: &str,
        initial_len: u64,
        chunk_size: usize,
        compression: ZarrCompression,
        attributes: Map<String, Value>,
    ) -> Result<Self, MessageCollector> {
        let chunk_len = u64::try_from(chunk_size).unwrap_or(1).max(1);
        let mut builder = ArrayBuilder::new(
            vec![initial_len],
            vec![chunk_len],
            data_type::float64(),
            FillValue::from(f64::NAN),
        );
        builder
            .dimension_names(["time"].into())
            .attributes(attributes);
        match compression {
            ZarrCompression::None => {}
            ZarrCompression::Gzip(level) => {
                let codec = GzipCodec::new(level.min(MAX_GZIP_LEVEL))
                    .map_err(|err| zarr_error("simulation_zarr_array_create", path, &err))?;
                builder.bytes_to_bytes_codecs(vec![Arc::new(codec)]);
            }
            ZarrCompression::Pcodec(level) => {
                let pcodec_level = PcodecCompressionLevel::try_from(level.min(MAX_PCODEC_LEVEL))
                    .map_err(|err| zarr_error("simulation_zarr_array_create", path, &err))?;
                let config = PcodecCodecConfiguration::V1(PcodecCodecConfigurationV1 {
                    level: pcodec_level,
                    ..PcodecCodecConfigurationV1::default()
                });
                let codec = PcodecCodec::new_with_configuration(&config)
                    .map_err(|err| zarr_error("simulation_zarr_array_create", path, &err))?;
                builder.array_to_bytes_codec(Arc::new(codec));
            }
        }

        let array = builder
            .build(Arc::clone(store), path)
            .map_err(|err| zarr_error("simulation_zarr_array_create", path, &err))?;
        array
            .store_metadata()
            .map_err(|err| zarr_error("simulation_zarr_metadata_write", path, &err))?;

        Ok(Self {
            array,
            buffer: Vec::with_capacity(chunk_size),
            flushed_chunks: 0,
        })
    }

    /// Appends one sample to the in-memory chunk buffer without flushing.
    fn push_buffered(&mut self, value: f64) {
        self.buffer.push(value);
    }

    /// Writes a full chunk at `self.flushed_chunks` and clears the buffer.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn flush_full_chunk(&mut self) -> Result<(), MessageCollector> {
        self.array
            .store_chunk(&[self.flushed_chunks], &self.buffer)
            .map_err(|err| {
                zarr_error(
                    "simulation_zarr_chunk_write",
                    self.array.path().as_str(),
                    &err,
                )
            })?;
        self.buffer.clear();
        self.flushed_chunks = self.flushed_chunks.saturating_add(1);
        Ok(())
    }

    /// Flushes any trailing partial chunk via a direct `store_chunk` write (padded to
    /// `chunk_size` with `f64::NAN` fill values to avoid read-modify-write), and rewrites
    /// metadata only if `total_samples != initial_len` (for example, on early abort).
    fn finalize(
        &mut self,
        total_samples: u64,
        initial_len: u64,
        chunk_size: usize,
    ) -> Result<(), MessageCollector> {
        let path = self.array.path().as_str().to_owned();
        let shape_changed = total_samples != initial_len;

        if shape_changed {
            self.array
                .set_shape(vec![total_samples])
                .map_err(|err| zarr_error("simulation_zarr_resize", &path, &err))?;
        }

        if !self.buffer.is_empty() {
            self.buffer.resize(chunk_size, f64::NAN);
            self.array
                .store_chunk(&[self.flushed_chunks], &self.buffer)
                .map_err(|err| zarr_error("simulation_zarr_chunk_write", &path, &err))?;
            self.flushed_chunks = self.flushed_chunks.saturating_add(1);
        }
        self.buffer = Vec::new();

        if shape_changed {
            self.array
                .store_metadata()
                .map_err(|err| zarr_error("simulation_zarr_metadata_write", &path, &err))?;
        }
        Ok(())
    }
}

/// Specification for creating a [`ChunkedSeries`] array in parallel during initialization.
struct PendingSeriesSpec {
    /// Target Zarr array path.
    path: String,
    /// Variable attributes stored in `zarr.json`.
    attributes: Map<String, Value>,
}

/// Pending port metadata collected before creating Zarr arrays in parallel.
struct PendingPortRecord {
    /// Backing runtime node identifier.
    node_id: NodeId,
    /// Zarr group path of the port.
    path: String,
    /// Expected total field count returned by [`NodeData::field_count`].
    expected_field_count: usize,
    /// Indices into [`NodeData::append_field_values`] corresponding to `specs`.
    field_indices: Vec<usize>,
    /// Array creation specs for the selected variables on this port.
    specs: Vec<PendingSeriesSpec>,
}

/// Binding between a runtime [`NodeId`] and its recorded Zarr variable arrays under a component
/// port group.
#[derive(Debug)]
struct PortOutputRecord {
    /// Backing runtime node identifier.
    node_id: NodeId,
    /// Zarr group path of the port, used in diagnostics.
    path: String,
    /// Expected total field count returned by [`NodeData::field_count`] for this port.
    expected_field_count: usize,
    /// Pairs of `(field_index, array)` for each recorded variable on this port.
    series: Vec<(usize, ChunkedSeries)>,
}

/// Exclusive reservation of a project archive and its source result directory.
struct ArchiveReservation {
    /// Companion reservation file removed when the sink drops.
    path: PathBuf,
    /// Staging directory written before archiving.
    directory: PathBuf,
    /// Whether a finalized store could not be moved to its fallback path and must be kept in place.
    keep_directory: bool,
    /// Whether this sink has published the reserved archive and may replace it on reuse.
    published: bool,
}

/// Simulation output sink writing chunked Zarr v3 component time-series data.
pub struct ZarrOutputSink {
    /// Underlying Zarr v3 storage backend (filesystem or in-memory).
    store: ReadableWritableListableStorage,
    /// Chunking and compression options.
    options: ZarrOutputOptions,
    /// Optional target `.hxrc` path written when finalizing a single-file archive.
    zip_output_path: Option<PathBuf>,
    /// Reservation of a project archive and its source directory, held until drop.
    zip_reservation: Option<ArchiveReservation>,
    /// Temporary disk staging directory used by [`ZarrOutputSink::single_file`],
    /// always removed on drop.
    staging_dir: Option<PathBuf>,
    /// Optional flag for cooperatively interrupting output.
    interrupt_flag: Option<Arc<AtomicBool>>,
    /// Whether a direct `single_file` sink reserved its destination with a placeholder.
    reserved_placeholder: bool,
    /// Optional empty `.hxr` directory created by `for_project_results` that must be removed on
    /// drop if the sink never writes to the store.
    reserved_dir_path: Option<PathBuf>,
    /// Optional model and dependency snapshot written to `/snapshot`.
    snapshot: Option<ModelSnapshot>,
    /// Time coordinate array `/time`.
    time_series: Option<ChunkedSeries>,
    /// Per-component-port variable arrays.
    port_records: Vec<PortOutputRecord>,
    /// Reusable scratch buffer for extracting scalar fields from a [`NodeData`].
    scratch_values: Vec<f64>,
    /// Root group metadata updated with final `total_samples` on early abort.
    root_attributes: Map<String, Value>,
    /// Pre-declared array length written at initialization time.
    initial_len: u64,
    /// Effective chunk size for the current run, capped at the planned sample count.
    active_chunk_size: usize,
    /// Samples currently buffered in the active chunk across all series.
    buffered_in_chunk: usize,
    /// Total samples recorded (initial sample + completed steps).
    recorded_samples: u64,
    /// Whether `on_initialize` completed successfully so `on_finalize` may commit output.
    initialized: bool,
    /// Whether this sink has written to `store`, so a later run may erase its own stale keys.
    wrote_store: bool,
    /// Store location used in diagnostics.
    location: String,
}

impl fmt::Debug for ZarrOutputSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ZarrOutputSink")
            .field("options", &self.options)
            .field("recorded_samples", &self.recorded_samples)
            .field("port_records", &self.port_records.len())
            .finish_non_exhaustive()
    }
}

impl Drop for ZarrOutputSink {
    fn drop(&mut self) {
        if self.reserved_placeholder
            && let Some(ref zip_path) = self.zip_output_path
        {
            drop(std::fs::remove_file(zip_path));
        }
        if let Some(ref reservation) = self.zip_reservation {
            if !reservation.keep_directory {
                drop(std::fs::remove_dir_all(&reservation.directory));
            }
            drop(std::fs::remove_file(&reservation.path));
        }
        if let Some(ref staging_dir) = self.staging_dir {
            drop(std::fs::remove_dir_all(staging_dir));
        }
        if !self.initialized
            && !self.wrote_store
            && let Some(ref dir_path) = self.reserved_dir_path
        {
            drop(std::fs::remove_dir(dir_path));
        }
    }
}

impl ZarrOutputSink {
    /// Creates a Zarr output sink backed by any [`ReadableWritableListableStorage`].
    #[must_use]
    pub fn new(store: ReadableWritableListableStorage, options: ZarrOutputOptions) -> Self {
        let active_chunk_size = options.chunk_size();
        Self {
            store,
            options,
            zip_output_path: None,
            zip_reservation: None,
            staging_dir: None,
            interrupt_flag: None,
            reserved_placeholder: false,
            reserved_dir_path: None,
            snapshot: None,
            time_series: None,
            port_records: Vec::new(),
            scratch_values: Vec::new(),
            root_attributes: Map::new(),
            initial_len: 0,
            active_chunk_size,
            buffered_in_chunk: 0,
            recorded_samples: 0,
            initialized: false,
            wrote_store: false,
            location: "/".to_owned(),
        }
    }

    /// Creates a disk-backed Zarr output sink that stages chunks in a temporary sibling
    /// directory and writes a single-file `.hxrc` archive at `zip_path` upon finalization.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the staging directory cannot be created or opened.
    pub fn single_file(
        zip_path: impl AsRef<Path>,
        options: ZarrOutputOptions,
    ) -> Result<Self, MessageCollector> {
        static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);
        let zip_path = std::path::absolute(zip_path.as_ref()).map_err(|err| {
            zarr_error(
                "simulation_zarr_store_open",
                &zip_path.as_ref().display().to_string(),
                &err,
            )
        })?;
        if zip_path.file_name().is_none() {
            return Err(zarr_error(
                "simulation_zarr_store_open",
                &zip_path.display().to_string(),
                &"path has no file name",
            ));
        }
        if let Some(parent) = zip_path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                zarr_error(
                    "simulation_zarr_store_open",
                    &parent.display().to_string(),
                    &err,
                )
            })?;
        }
        let seq = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
        let staging_base = zip_path.with_file_name(format!(
            ".hrafnix.stage.{}.{seq}.hxrc-staging",
            std::process::id()
        ));
        let staging_dir = reserve_unique_path(&staging_base, |path| std::fs::create_dir(path))?;
        let mut sink = match Self::filesystem(&staging_dir, options) {
            Ok(sink) => sink,
            Err(err) => {
                drop(std::fs::remove_dir(&staging_dir));
                return Err(err);
            }
        };
        sink.staging_dir = Some(staging_dir);
        sink.location = zip_path.display().to_string();
        sink.zip_output_path = Some(zip_path);
        Ok(sink)
    }

    /// Creates a single-file Zarr output sink at
    /// `<project_root>/results/simulation/<model_name>_<YYYYMMDDTHHMMSSZ>.hxrc`, returning the sink
    /// and the resolved archive path. A numeric `_<n>` suffix is appended when a result with the
    /// same timestamp already exists.
    ///
    /// Writes to a staging directory and streams it into the archive at finalization. The `.hxrc`
    /// appears only after it is complete. If archive publication fails, the finalized store is
    /// moved to a matching `.hxr` path when possible. Hard-link support for atomic publication
    /// without overwrites is checked before simulation starts.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the staging store or archive path cannot be reserved or
    /// the results filesystem does not support hard links.
    pub fn for_project_single_file_results(
        project_root: impl AsRef<Path>,
        model_name: &FileNameKey,
        options: ZarrOutputOptions,
    ) -> Result<(Self, PathBuf), MessageCollector> {
        let base_path = timestamped_single_file_results_path(project_root, model_name);
        Self::for_reserved_single_file(&base_path, options)
    }

    /// Creates a Zarr output sink writing to a directory on the local filesystem.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the filesystem store cannot be opened or created.
    pub fn filesystem(
        root_path: impl AsRef<Path>,
        options: ZarrOutputOptions,
    ) -> Result<Self, MessageCollector> {
        let path_ref = root_path.as_ref();
        let store = FilesystemStore::new(path_ref).map_err(|err| {
            zarr_error(
                "simulation_zarr_store_open",
                &path_ref.display().to_string(),
                &err,
            )
        })?;
        let mut sink = Self::new(Arc::new(store), options);
        sink.location = path_ref.display().to_string();
        Ok(sink)
    }

    /// Creates a Zarr output sink at
    /// `<project_root>/results/simulation/<model_name>_<YYYYMMDDTHHMMSSZ>.hxr`, returning the sink
    /// and the resolved store path. A numeric `_<n>` suffix is appended when a result with the
    /// same timestamp already exists, so earlier results are never reused.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the `results/` directory or Zarr store cannot be created.
    pub fn for_project_results(
        project_root: impl AsRef<Path>,
        model_name: &FileNameKey,
        options: ZarrOutputOptions,
    ) -> Result<(Self, PathBuf), MessageCollector> {
        let base_path = timestamped_results_path(project_root, model_name);
        Self::for_reserved_directory(&base_path, options)
    }

    /// Creates a disk-backed Zarr output sink inside `run_dir` for one named case:
    /// `<run_dir>/<case_name>.hxr` (or `.hxrc` when `single_file` is true).
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if the result directory or archive staging store cannot be reserved.
    pub fn for_run_case(
        run_dir: impl AsRef<Path>,
        case_name: &FileNameKey,
        single_file: bool,
        options: ZarrOutputOptions,
    ) -> Result<(Self, PathBuf), MessageCollector> {
        let stem = case_name.as_str();
        if single_file {
            let base_path = run_dir.as_ref().join(format!("{stem}.hxrc"));
            Self::for_reserved_single_file(&base_path, options)
        } else {
            let base_path = run_dir.as_ref().join(format!("{stem}.hxr"));
            Self::for_reserved_directory(&base_path, options)
        }
    }

    /// Reserves a unique `.hxr` directory from `base_path` and opens a filesystem sink on it.
    fn for_reserved_directory(
        base_path: &Path,
        options: ZarrOutputOptions,
    ) -> Result<(Self, PathBuf), MessageCollector> {
        let output_path = reserve_unique_path(base_path, reserve_result_directory)?;
        let mut sink = match Self::filesystem(&output_path, options) {
            Ok(sink) => sink,
            Err(err) => {
                drop(std::fs::remove_dir(&output_path));
                return Err(err);
            }
        };
        sink.reserved_dir_path = Some(output_path.clone());
        Ok((sink, output_path))
    }

    /// Reserves a unique `.hxrc` archive path and disk-backed staging directory from `base_path`.
    fn for_reserved_single_file(
        base_path: &Path,
        options: ZarrOutputOptions,
    ) -> Result<(Self, PathBuf), MessageCollector> {
        let output_path = reserve_unique_path(base_path, reserve_archive_and_directory)?;
        let directory = archive_staging_path(&output_path);
        let reservation_path = archive_reservation_path(&output_path);
        let mut sink = match Self::filesystem(&directory, options) {
            Ok(sink) => sink,
            Err(err) => {
                drop(std::fs::remove_dir(&directory));
                drop(std::fs::remove_file(&reservation_path));
                return Err(err);
            }
        };
        sink.zip_reservation = Some(ArchiveReservation {
            path: reservation_path,
            directory: directory.clone(),
            keep_directory: false,
            published: false,
        });
        check_archive_publication(&directory).map_err(|err| {
            zarr_error(
                "simulation_zarr_archive_write",
                &output_path.display().to_string(),
                &format_args!("could not create a hard-link probe for archive publication: {err}"),
            )
        })?;

        sink.location = output_path.display().to_string();
        sink.zip_output_path = Some(output_path.clone());
        Ok((sink, output_path))
    }

    /// Attaches a [`ModelSnapshot`] to be written into the Zarr v3 `/snapshot` group on
    /// initialization, making the result store a self-contained reproducible archive.
    #[must_use]
    pub fn with_snapshot(mut self, snapshot: ModelSnapshot) -> Self {
        self.snapshot = Some(snapshot);
        self
    }

    /// Sets or replaces the [`ModelSnapshot`] written into the Zarr v3 `/snapshot` group.
    pub fn set_snapshot(&mut self, snapshot: ModelSnapshot) {
        self.snapshot = Some(snapshot);
    }
    /// Creates an in-memory Zarr output sink, returning both the sink and a handle to its
    /// [`MemoryStore`] for reading results directly.
    #[must_use]
    pub fn in_memory(options: ZarrOutputOptions) -> (Self, Arc<MemoryStore>) {
        let store = Arc::new(MemoryStore::new());
        let storage: ReadableWritableListableStorage = store.clone();
        (Self::new(storage, options), store)
    }

    /// Returns a handle to the underlying Zarr storage backend.
    ///
    /// A project archive sink's source store is normally removed when the sink is dropped.
    #[must_use]
    pub const fn store(&self) -> &ReadableWritableListableStorage {
        &self.store
    }

    /// Stops output when `flag` is set, without publishing an unfinished archive.
    #[must_use]
    pub fn with_interrupt_flag(mut self, flag: Arc<AtomicBool>) -> Self {
        self.interrupt_flag = Some(flag);
        self
    }

    /// Returns whether cancellation has been requested.
    fn is_interrupted(&self) -> bool {
        self.interrupt_flag
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
    }

    /// Builds the diagnostic for a user interruption.
    fn interruption() -> MessageCollector {
        MessageCollector::from(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "simulation_interrupted",
            )
            .build(),
        )
    }

    /// Clears keys left by this sink's previous run, or rejects a store that already holds data
    /// this sink did not write.
    fn prepare_store(&mut self) -> Result<(), MessageCollector> {
        if self.wrote_store {
            self.store
                .erase_prefix(&StorePrefix::root())
                .map_err(|err| zarr_error("simulation_zarr_store_open", &self.location, &err))?;
        } else {
            let keys = self
                .store
                .list()
                .map_err(|err| zarr_error("simulation_zarr_store_open", &self.location, &err))?;
            if !keys.is_empty() {
                let mut collector = MessageCollector::new();
                collector.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "simulation_zarr_store_not_empty",
                    )
                    .with_param("path", self.location.as_str())
                    .build(),
                );
                return Err(collector);
            }
            if let Some(ref mut zip_path) = self.zip_output_path
                && !self.reserved_placeholder
                && self.zip_reservation.is_none()
            {
                let resolved = std::path::absolute(&*zip_path).map_err(|err| {
                    zarr_error(
                        "simulation_zarr_store_open",
                        &zip_path.display().to_string(),
                        &err,
                    )
                })?;
                if let Some(parent) = resolved.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent).map_err(|err| {
                        zarr_error(
                            "simulation_zarr_store_open",
                            &parent.display().to_string(),
                            &err,
                        )
                    })?;
                }
                match std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&resolved)
                {
                    Ok(_) => {
                        *zip_path = resolved;
                        self.location = zip_path.display().to_string();
                        self.reserved_placeholder = true;
                    }
                    Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                        let mut collector = MessageCollector::new();
                        collector.push(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::File,
                                "simulation_zarr_store_not_empty",
                            )
                            .with_param("path", resolved.display().to_string())
                            .build(),
                        );
                        return Err(collector);
                    }
                    Err(err) => {
                        return Err(zarr_error(
                            "simulation_zarr_store_open",
                            &resolved.display().to_string(),
                            &err,
                        ));
                    }
                }
            }
        }
        self.wrote_store = true;
        if let Some(ref mut reservation) = self.zip_reservation {
            reservation.keep_directory = false;
        }
        Ok(())
    }

    /// Records a single time sample across `/time` and all component port arrays, flushing full
    /// chunks in parallel whenever the active chunk buffer fills.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn record_sample(&mut self, time: f64, nodes: &[NodeData]) -> Result<(), MessageCollector> {
        // Validate before buffering anything so a mismatch never leaves series misaligned.
        for record in &self.port_records {
            let Some(node) = nodes.get(record.node_id.index()) else {
                continue;
            };
            let actual = node.field_count();
            let expected = record.expected_field_count;
            if actual != expected {
                let mut collector = MessageCollector::new();
                collector.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "simulation_zarr_signal_width_changed",
                    )
                    .with_param("path", record.path.as_str())
                    .with_param("expected", expected.to_string())
                    .with_param("actual", actual.to_string())
                    .build(),
                );
                return Err(collector);
            }
        }

        if let Some(ref mut time_series) = self.time_series {
            time_series.push_buffered(time);
        }

        for record in &mut self.port_records {
            let Some(node) = nodes.get(record.node_id.index()) else {
                continue;
            };
            self.scratch_values.clear();
            node.append_field_values(&mut self.scratch_values);
            for (field_index, series) in &mut record.series {
                if let Some(&value) = self.scratch_values.get(*field_index) {
                    series.push_buffered(value);
                }
            }
        }

        self.recorded_samples = self.recorded_samples.saturating_add(1);
        self.buffered_in_chunk = self.buffered_in_chunk.saturating_add(1);

        if self.buffered_in_chunk >= self.active_chunk_size {
            self.flush_all_chunks_parallel()?;
            self.buffered_in_chunk = 0;
        }
        Ok(())
    }

    /// Flushes all full series buffers concurrently across available CPU cores.
    fn flush_all_chunks_parallel(&mut self) -> Result<(), MessageCollector> {
        let mut all_series: Vec<&mut ChunkedSeries> = Vec::new();
        if let Some(ref mut ts) = self.time_series {
            all_series.push(ts);
        }
        for record in &mut self.port_records {
            all_series.extend(record.series.iter_mut().map(|(_, series)| series));
        }
        let parallel = should_parallelize(all_series.len(), self.active_chunk_size);
        run_parallel_on_series(&mut all_series, parallel, ChunkedSeries::flush_full_chunk)
    }

    /// Creates a port group and collects its selected variable array specs for parallel
    /// initialization. Skips the port entirely if `encoded_filter` excludes all of its variables.
    #[allow(clippy::too_many_arguments)]
    fn prepare_port_record(
        store: &ReadableWritableListableStorage,
        group_path: &str,
        node_id: NodeId,
        port_type: PortType,
        connected: bool,
        nodes: &[NodeData],
        encoded_filter: Option<&BTreeSet<String>>,
        created_groups: &mut BTreeSet<String>,
        pending_ports: &mut Vec<PendingPortRecord>,
    ) -> Result<(), MessageCollector> {
        let Some(node) = nodes.get(node_id.index()) else {
            return Ok(());
        };

        let field_names = variable_names(node);
        let expected_field_count = field_names.len();
        let mut field_indices = Vec::with_capacity(expected_field_count);
        let mut specs = Vec::with_capacity(expected_field_count);
        for (field_index, field_name) in field_names.iter().enumerate() {
            let array_path = format!("{group_path}/{field_name}");
            if encoded_filter.is_some_and(|filter| !filter.contains(&array_path)) {
                continue;
            }
            let mut attrs = Map::new();
            attrs.insert("variable".to_owned(), json!(field_name));
            attrs.insert("node_kind".to_owned(), json!(node.kind().as_str()));
            field_indices.push(field_index);
            specs.push(PendingSeriesSpec {
                path: array_path,
                attributes: attrs,
            });
        }

        if encoded_filter.is_some() && specs.is_empty() {
            return Ok(());
        }

        ensure_parent_groups(store, group_path, created_groups)?;

        let mut group_attrs = Map::new();
        group_attrs.insert("node_id".to_owned(), json!(node_id.index()));
        group_attrs.insert("node_kind".to_owned(), json!(node.kind().as_str()));
        group_attrs.insert("port_type".to_owned(), json!(port_type.as_str()));
        group_attrs.insert("connected".to_owned(), json!(connected));
        create_group(store, group_path, group_attrs)?;
        created_groups.insert(group_path.to_owned());

        pending_ports.push(PendingPortRecord {
            node_id,
            path: group_path.to_owned(),
            expected_field_count,
            field_indices,
            specs,
        });
        Ok(())
    }
}

impl SimulationOutputSink for ZarrOutputSink {
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn on_initialize(
        &mut self,
        model: &SimulationModel,
        plan: &ExecutionPlan,
        config: &SimulationConfig,
        nodes: &[NodeData],
    ) -> Result<(), MessageCollector> {
        self.initialized = false;
        if self.is_interrupted() {
            return Err(Self::interruption());
        }
        let mut planned_ports: Vec<(String, NodeId, PortType, bool)> = Vec::new();
        for (component_path, bindings) in plan.port_bindings() {
            let comp_group = component_group_path(component_path);

            for single in bindings.single_ports() {
                let port_group = format!(
                    "{comp_group}/{}",
                    encode_zarr_path_segment(single.key().as_str())
                );
                planned_ports.push((
                    port_group,
                    single.node_id(),
                    single.port_type(),
                    single.is_connected(),
                ));
            }

            for multi in bindings.multi_ports() {
                let multi_group = format!(
                    "{comp_group}/{}",
                    encode_zarr_path_segment(multi.key().as_str())
                );
                for (subport_index, &node_id) in multi.node_ids().iter().enumerate() {
                    let subport_group = format!("{multi_group}/{subport_index}");
                    let connected = model
                        .nodes()
                        .get(node_id.index())
                        .is_some_and(SimulationNode::is_shared);
                    planned_ports.push((subport_group, node_id, multi.port_type(), connected));
                }
            }
        }
        validate_port_group_paths(&planned_ports)?;

        self.prepare_store()?;
        let initial_len = u64::try_from(config.num_steps())
            .unwrap_or(0)
            .saturating_add(1);
        self.initial_len = initial_len;
        let effective_chunk_size = usize::try_from(initial_len)
            .map_or(self.options.chunk_size(), |planned| {
                self.options.chunk_size().min(planned)
            })
            .max(1);
        self.active_chunk_size = effective_chunk_size;

        let mut root_attrs = Map::new();
        root_attrs.insert(
            "display_name".to_owned(),
            json!(model.display_name().as_str()),
        );
        root_attrs.insert("start_time".to_owned(), json!(config.start_time()));
        root_attrs.insert("stop_time".to_owned(), json!(config.stop_time()));
        root_attrs.insert("time_step".to_owned(), json!(config.time_step()));
        root_attrs.insert("total_samples".to_owned(), json!(initial_len));
        create_group(&self.store, "/", root_attrs.clone())?;
        self.root_attributes = root_attrs;

        let mut created_groups = BTreeSet::new();
        created_groups.insert("/".to_owned());
        if let Some(ref snapshot) = self.snapshot {
            let mut snapshot_attrs = Map::new();
            snapshot_attrs.insert("model_path".to_owned(), json!(snapshot.model_path()));
            if let Some(manifest) = snapshot.manifest() {
                snapshot_attrs.insert("manifest".to_owned(), json!(manifest));
            }
            let files_map: Map<String, Value> = snapshot
                .files()
                .iter()
                .map(|(path, contents)| (path.clone(), Value::String(contents.clone())))
                .collect();
            snapshot_attrs.insert("files".to_owned(), Value::Object(files_map));
            create_group(&self.store, "/snapshot", snapshot_attrs)?;
            created_groups.insert("/snapshot".to_owned());
        }
        create_group(&self.store, "/components", Map::new())?;
        created_groups.insert("/components".to_owned());

        let encoded_filter: Option<BTreeSet<String>> =
            self.options.recorded_signals().map(|signals| {
                signals
                    .iter()
                    .map(|signal| {
                        let encoded = signal
                            .split('/')
                            .map(encode_zarr_path_segment)
                            .collect::<Vec<_>>()
                            .join("/");
                        format!("/components/{encoded}")
                    })
                    .collect()
            });

        let mut pending_ports: Vec<PendingPortRecord> = Vec::new();
        for (port_group, node_id, port_type, connected) in planned_ports {
            Self::prepare_port_record(
                &self.store,
                &port_group,
                node_id,
                port_type,
                connected,
                nodes,
                encoded_filter.as_ref(),
                &mut created_groups,
                &mut pending_ports,
            )?;
        }

        // Flatten `/time` + all port variable array specs and create their Zarr metadata in parallel.
        let mut time_attrs = Map::new();
        time_attrs.insert("units".to_owned(), json!("s"));
        let mut all_specs = Vec::new();
        all_specs.push(PendingSeriesSpec {
            path: "/time".to_owned(),
            attributes: time_attrs,
        });
        let mut port_plans = Vec::with_capacity(pending_ports.len());
        for pending in pending_ports {
            all_specs.extend(pending.specs);
            port_plans.push((
                pending.node_id,
                pending.path,
                pending.expected_field_count,
                pending.field_indices,
            ));
        }

        let mut created_series = create_series_parallel(
            &self.store,
            all_specs,
            initial_len,
            self.active_chunk_size,
            self.options.compression(),
        )?;

        let mut iter = created_series.drain(..);
        self.time_series = iter.next();
        self.port_records.clear();
        self.port_records.reserve(port_plans.len());
        for (node_id, path, expected_field_count, field_indices) in port_plans {
            let series: Vec<(usize, ChunkedSeries)> =
                field_indices.into_iter().zip(iter.by_ref()).collect();
            self.port_records.push(PortOutputRecord {
                node_id,
                path,
                expected_field_count,
                series,
            });
        }

        self.buffered_in_chunk = 0;
        self.recorded_samples = 0;
        self.record_sample(config.start_time(), nodes)?;
        self.initialized = true;
        Ok(())
    }

    fn on_step(
        &mut self,
        _step: usize,
        time: f64,
        nodes: &[NodeData],
    ) -> Result<(), MessageCollector> {
        if self.is_interrupted() {
            self.initialized = false;
            return Err(Self::interruption());
        }
        self.record_sample(time, nodes)
    }

    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn on_finalize(&mut self, _steps_completed: usize) -> Result<(), MessageCollector> {
        if !self.initialized {
            return Ok(());
        }
        self.initialized = false;
        if self.is_interrupted() {
            return Err(Self::interruption());
        }
        let total_samples = self.recorded_samples;
        let initial_len = self.initial_len;
        let chunk_size = self.active_chunk_size;

        let mut all_series: Vec<&mut ChunkedSeries> = Vec::new();
        if let Some(ref mut ts) = self.time_series {
            all_series.push(ts);
        }
        for record in &mut self.port_records {
            all_series.extend(record.series.iter_mut().map(|(_, series)| series));
        }

        let parallel = should_parallelize(all_series.len(), chunk_size);
        run_parallel_on_series(&mut all_series, parallel, |series| {
            series.finalize(total_samples, initial_len, chunk_size)
        })?;
        self.buffered_in_chunk = 0;

        if total_samples != initial_len {
            self.root_attributes
                .insert("total_samples".to_owned(), json!(total_samples));
            create_group(&self.store, "/", self.root_attributes.clone())?;
        }

        if let Some(ref zip_path) = self.zip_output_path {
            match write_store_to_zip_unless_interrupted(
                self.store.as_ref(),
                zip_path,
                self.zip_reservation
                    .as_ref()
                    .is_none_or(|reservation| reservation.published),
                || self.is_interrupted(),
            ) {
                Ok(true) => {}
                Ok(false) => return Err(Self::interruption()),
                Err(mut err) => {
                    if !self.is_interrupted()
                        && let Some(ref mut reservation) = self.zip_reservation
                    {
                        let fallback = zip_path.with_extension("hxr");
                        match ensure_result_path_available(&fallback)
                            .and_then(|()| std::fs::rename(&reservation.directory, &fallback))
                        {
                            Ok(()) => {
                                err = format!(
                                    "{err}; finalized result saved at '{}'",
                                    fallback.display()
                                );
                            }
                            Err(fallback_err) => {
                                reservation.keep_directory = true;
                                err = format!(
                                    "{err}; could not move finalized result to '{}': {fallback_err}; retained at '{}'",
                                    fallback.display(),
                                    reservation.directory.display()
                                );
                            }
                        }
                    }
                    return Err(zarr_error(
                        "simulation_zarr_archive_write",
                        &zip_path.display().to_string(),
                        &err,
                    ));
                }
            }
            self.reserved_placeholder = false;
            if let Some(ref mut reservation) = self.zip_reservation {
                reservation.published = true;
            }
        }

        Ok(())
    }
}

/// Returns whether flushing `series_count` series of `chunk_size` values is worth spawning threads.
const fn should_parallelize(series_count: usize, chunk_size: usize) -> bool {
    series_count.saturating_mul(chunk_size) >= PARALLEL_MIN_VALUES
}

/// Runs `op` across all `series`, concurrently via `std::thread::scope` when `parallel` is set.
fn run_parallel_on_series<F>(
    series: &mut [&mut ChunkedSeries],
    parallel: bool,
    op: F,
) -> Result<(), MessageCollector>
where
    F: Fn(&mut ChunkedSeries) -> Result<(), MessageCollector> + Sync,
{
    if series.is_empty() {
        return Ok(());
    }
    let worker_count = if parallel {
        std::thread::available_parallelism()
            .map_or(1, std::num::NonZeroUsize::get)
            .min(series.len())
            .max(1)
    } else {
        1
    };
    if worker_count <= 1 {
        let mut errors = MessageCollector::new();
        for item in series.iter_mut() {
            if let Err(err) = op(item) {
                errors.extend(err);
            }
        }
        return if errors.has_errors() {
            Err(errors)
        } else {
            Ok(())
        };
    }

    let base_chunk = series.len().checked_div(worker_count).unwrap_or(1);
    let has_rem = series.len().checked_rem(worker_count).unwrap_or(0) > 0;
    let chunk_size = base_chunk.saturating_add(usize::from(has_rem)).max(1);

    let mut worker_errors: Vec<MessageCollector> = Vec::new();
    let mut panic_payload: Option<Box<dyn std::any::Any + Send>> = None;
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in series.chunks_mut(chunk_size) {
            let op_ref = &op;
            handles.push(scope.spawn(move || {
                let mut local_errors = MessageCollector::new();
                for item in chunk {
                    if let Err(err) = op_ref(item) {
                        local_errors.extend(err);
                    }
                }
                local_errors
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok(local_errors) => worker_errors.push(local_errors),
                Err(payload) => {
                    if panic_payload.is_none() {
                        panic_payload = Some(payload);
                    }
                }
            }
        }
    });
    if let Some(payload) = panic_payload {
        std::panic::resume_unwind(payload);
    }

    let mut errors = MessageCollector::new();
    for local in worker_errors {
        errors.extend(local);
    }
    if errors.has_errors() {
        Err(errors)
    } else {
        Ok(())
    }
}

/// Creates Zarr arrays and writes their initial metadata concurrently across available cores.
fn create_series_parallel(
    store: &ReadableWritableListableStorage,
    specs: Vec<PendingSeriesSpec>,
    initial_len: u64,
    chunk_size: usize,
    compression: ZarrCompression,
) -> Result<Vec<ChunkedSeries>, MessageCollector> {
    if specs.is_empty() {
        return Ok(Vec::new());
    }
    let worker_count = std::thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .min(specs.len())
        .max(1);
    if worker_count <= 1 {
        let mut out = Vec::with_capacity(specs.len());
        let mut errors = MessageCollector::new();
        for spec in specs {
            match ChunkedSeries::create(
                store,
                &spec.path,
                initial_len,
                chunk_size,
                compression,
                spec.attributes,
            ) {
                Ok(series) => out.push(series),
                Err(err) => errors.extend(err),
            }
        }
        return if errors.has_errors() {
            Err(errors)
        } else {
            Ok(out)
        };
    }

    let base_chunk = specs.len().checked_div(worker_count).unwrap_or(1);
    let has_rem = specs.len().checked_rem(worker_count).unwrap_or(0) > 0;
    let slice_size = base_chunk.saturating_add(usize::from(has_rem)).max(1);

    let mut batches: Vec<Vec<PendingSeriesSpec>> = Vec::with_capacity(worker_count);
    let mut iter = specs.into_iter();
    loop {
        let batch: Vec<PendingSeriesSpec> = iter.by_ref().take(slice_size).collect();
        if batch.is_empty() {
            break;
        }
        batches.push(batch);
    }

    let mut created = Vec::new();
    let mut errors = MessageCollector::new();
    let mut panic_payload: Option<Box<dyn std::any::Any + Send>> = None;
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for batch in batches {
            let store_clone = Arc::clone(store);
            handles.push(scope.spawn(move || {
                let mut local_out = Vec::with_capacity(batch.len());
                let mut local_err = MessageCollector::new();
                for spec in batch {
                    match ChunkedSeries::create(
                        &store_clone,
                        &spec.path,
                        initial_len,
                        chunk_size,
                        compression,
                        spec.attributes,
                    ) {
                        Ok(series) => local_out.push(series),
                        Err(err) => local_err.extend(err),
                    }
                }
                (local_out, local_err)
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok((local_out, local_err)) => {
                    created.extend(local_out);
                    errors.extend(local_err);
                }
                Err(payload) => {
                    if panic_payload.is_none() {
                        panic_payload = Some(payload);
                    }
                }
            }
        }
    });
    if let Some(payload) = panic_payload {
        std::panic::resume_unwind(payload);
    }

    if errors.has_errors() {
        Err(errors)
    } else {
        Ok(created)
    }
}

/// Builds the Zarr group path `/components/<seg0>/<seg1>/...` for `component_path`.
/// Returns whether `segment` is a Windows reserved device name (`CON`, `PRN`, `AUX`, `NUL`,
/// `COM1`–`COM9`, `LPT1`–`LPT9`), case-insensitively and ignoring any trailing extension or spaces.
fn is_windows_reserved_name(segment: &str) -> bool {
    let stem = segment.split('.').next().unwrap_or(segment).trim_end();
    matches!(
        stem.to_ascii_lowercase().as_str(),
        "con"
            | "prn"
            | "aux"
            | "nul"
            | "com1"
            | "com2"
            | "com3"
            | "com4"
            | "com5"
            | "com6"
            | "com7"
            | "com8"
            | "com9"
            | "lpt1"
            | "lpt2"
            | "lpt3"
            | "lpt4"
            | "lpt5"
            | "lpt6"
            | "lpt7"
            | "lpt8"
            | "lpt9"
    )
}

/// Reversibly encodes a component or port name into a platform-safe Zarr path segment.
///
/// Windows reserved device names and segments already starting with `_` are prefixed with `_`,
/// avoiding invalid directory names on Windows while remaining injective and lossless via
/// [`decode_zarr_path_segment`].
#[must_use]
pub fn encode_zarr_path_segment(segment: &str) -> String {
    if segment.starts_with('_') || is_windows_reserved_name(segment) {
        format!("_{segment}")
    } else {
        segment.to_owned()
    }
}

/// Decodes a Zarr path segment produced by [`encode_zarr_path_segment`] back to its logical name.
#[must_use]
pub fn decode_zarr_path_segment(segment: &str) -> &str {
    segment.strip_prefix('_').unwrap_or(segment)
}

/// Validates that no planned port group path duplicates or nests inside another port group path,
/// preventing component hierarchies such as `a` (port `out`) + `a/out` (port `value`) from
/// corrupting the Zarr layout.
fn validate_port_group_paths(
    planned: &[(String, NodeId, PortType, bool)],
) -> Result<(), MessageCollector> {
    let mut paths = BTreeSet::new();
    for (group_path, _, _, _) in planned {
        if !paths.insert(group_path.as_str()) {
            return Err(zarr_error(
                "simulation_zarr_group_create",
                group_path,
                &"Zarr port group path collides with another port destination",
            ));
        }
    }
    for group_path in &paths {
        let mut prefix = *group_path;
        while let Some((parent, _)) = prefix.rsplit_once('/') {
            if parent.is_empty() {
                break;
            }
            if paths.contains(parent) {
                return Err(zarr_error(
                    "simulation_zarr_group_create",
                    group_path,
                    &format!("Zarr port group path collides with ancestor port group '{parent}'"),
                ));
            }
            prefix = parent;
        }
    }
    Ok(())
}

/// Builds the Zarr group path `/components/<seg1>/<seg2>/...` for `component_path`,
/// encoding each segment so reserved Windows device names remain safe on filesystem stores.
fn component_group_path(component_path: &ComponentPath) -> String {
    let mut path = String::from("/components/");
    path.push_str(&encode_zarr_path_segment(component_path.root().as_str()));
    for segment in component_path.segments() {
        path.push('/');
        path.push_str(&encode_zarr_path_segment(segment.as_str()));
    }
    path
}

/// Ensures every ancestor Zarr group above `leaf_path` exists in `store`.
fn ensure_parent_groups(
    store: &ReadableWritableListableStorage,
    leaf_path: &str,
    created: &mut BTreeSet<String>,
) -> Result<(), MessageCollector> {
    let mut current = String::new();
    let trimmed = leaf_path.trim_start_matches('/');
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() <= 1 {
        return Ok(());
    }
    if let Some(ancestors) = parts.get(..parts.len().saturating_sub(1)) {
        for part in ancestors {
            current.push('/');
            current.push_str(part);
            if created.insert(current.clone()) {
                create_group(store, &current, Map::new())?;
            }
        }
    }
    Ok(())
}

/// Creates or updates a Zarr v3 group at `path` with `attributes`.
fn create_group(
    store: &ReadableWritableListableStorage,
    path: &str,
    attributes: Map<String, Value>,
) -> Result<(), MessageCollector> {
    let mut builder = GroupBuilder::new();
    builder.attributes(attributes);
    let group = builder
        .build(Arc::clone(store), path)
        .map_err(|err| zarr_error("simulation_zarr_group_create", path, &err))?;
    group
        .store_metadata()
        .map_err(|err| zarr_error("simulation_zarr_metadata_write", path, &err))?;
    Ok(())
}

/// Returns ordered variable names for `node` (`static_field_names` or `v0..vN` for `SignalND`).
fn variable_names(node: &NodeData) -> Vec<String> {
    if let Some(names) = node.static_field_names() {
        names.iter().map(|&name| name.to_owned()).collect()
    } else {
        (0..node.field_count())
            .map(|idx| format!("v{idx}"))
            .collect()
    }
}

/// Wraps a Zarr error in a [`MessageCollector`] diagnostic.
fn zarr_error(key: &'static str, path: &str, err: &dyn fmt::Display) -> MessageCollector {
    let mut collector = MessageCollector::new();
    collector.push(
        MessageBuilder::new(MessageLevel::Error, MessageCategory::File, key)
            .with_param("path", path)
            .with_param("error", err.to_string())
            .build(),
    );
    collector
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{SimulationEngine, SimulationOptions};
    use crate::test_support::evaluated_globals;
    use hrafnix_domain::port::{PortCausality, PowerKind, SignalKind};
    use hrafnix_keys::{ComponentKey, PortKey};
    use hrafnix_simulation_types::{
        CComponent, ComponentPortBindings, NodeKind, PortData, PortHandle, QComponent,
        SignalComponent, SimulationComponent, SimulationContext, SimulationEndpoint,
        SimulationNode,
    };
    use std::collections::BTreeMap;
    use zarrs::array::ArraySubset;
    use zarrs::storage::{ListableStorageTraits, StoreKey, WritableStorageTraits};

    #[derive(Debug)]
    struct RampSource {
        slope: f64,
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for RampSource {
        fn initialize(
            &mut self,
            context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let out = ports.port("out")?;
            self.out_port = Some(out);
            ports.set_signal_scalar(out, context.time() * self.slope)?;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            ports.set_signal_scalar(self.out_port.unwrap(), context.time() * self.slope)?;
            Ok(())
        }
    }

    #[derive(Debug)]
    struct SimpleVolume {
        p1: Option<PortHandle>,
    }

    impl CComponent for SimpleVolume {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let p1 = ports.port("p1")?;
            self.p1 = Some(p1);
            let node = ports.hydraulic_mut(p1)?;
            node.wave_variable = 150_000.0;
            node.char_impedance = 500.0;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let node = ports.hydraulic_mut(self.p1.unwrap())?;
            node.wave_variable = 150_000.0;
            node.char_impedance = 500.0;
            Ok(())
        }
    }

    #[derive(Debug)]
    struct SimpleOrifice {
        p1: Option<PortHandle>,
    }

    impl QComponent for SimpleOrifice {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.p1 = Some(ports.port("p1")?);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let node = ports.hydraulic_mut(self.p1.unwrap())?;
            node.flow = node.wave_variable / (4_500.0 + node.char_impedance);
            node.pressure = node.wave_variable - node.char_impedance * node.flow;
            Ok(())
        }
    }

    fn path(parts: &[&str]) -> ComponentPath {
        let root = ComponentKey::new(parts[0].into()).unwrap();
        let rest = parts[1..]
            .iter()
            .map(|&s| ComponentKey::new(s.into()).unwrap())
            .collect();
        ComponentPath::from_parts(root, rest)
    }

    fn port(name: &str) -> PortKey {
        PortKey::new(name.into()).unwrap()
    }

    #[test]
    fn zarr_sink_writes_chunked_time_and_component_port_arrays_in_memory() {
        let ramp_path = path(&["subsystem", "ramp"]);
        let vol_path = path(&["volume"]);
        let orifice_path = path(&["orifice"]);

        let mut components = BTreeMap::new();
        components.insert(
            ramp_path.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 10.0,
                out_port: None,
            }),
        );
        components.insert(
            vol_path.clone(),
            SimulationComponent::from_c(SimpleVolume { p1: None }),
        );
        components.insert(
            orifice_path.clone(),
            SimulationComponent::from_q(SimpleOrifice { p1: None }),
        );

        let nodes = vec![
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    ramp_path,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
            SimulationNode::new(
                NodeKind::Power(PowerKind::Hydraulic),
                vec![
                    SimulationEndpoint::new(
                        vol_path,
                        port("p1"),
                        None,
                        PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                    ),
                    SimulationEndpoint::new(
                        orifice_path,
                        port("p1"),
                        None,
                        PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                    ),
                ],
            ),
        ];

        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        // 5 steps -> 6 total samples; use chunk_size = 4 to exercise both a full chunk and a
        // trailing partial chunk!
        let mut model = SimulationModel::new(
            "Zarr Demo".into(),
            evaluated_globals("0.0", "0.5", "0.1"),
            components,
            nodes,
            port_bindings,
        );
        let (mut sink, store) =
            ZarrOutputSink::in_memory(ZarrOutputOptions::new().with_chunk_size(4));

        let summary =
            SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
        assert_eq!(summary.steps_completed(), 5);

        let full_subset = ArraySubset::new_with_start_shape(vec![0], vec![6]).unwrap();

        let time_array = Array::open(store.clone(), "/time").unwrap();
        assert_eq!(time_array.shape(), &[6]);
        let times: Vec<f64> = time_array.retrieve_array_subset(&full_subset).unwrap();
        assert_eq!(times.len(), 6);
        assert!((times[5] - 0.5).abs() < 1e-12);

        let ramp_array =
            Array::open(store.clone(), "/components/subsystem/ramp/out/value").unwrap();
        let ramp_values: Vec<f64> = ramp_array.retrieve_array_subset(&full_subset).unwrap();
        assert!((ramp_values[0] - 0.0).abs() < 1e-12);
        assert!((ramp_values[5] - 5.0).abs() < 1e-12);

        let flow_array = Array::open(store.clone(), "/components/orifice/p1/flow").unwrap();
        let flows: Vec<f64> = flow_array.retrieve_array_subset(&full_subset).unwrap();
        assert_eq!(flows[0], 0.0);
        // q = 150_000 / (4_500 + 500) = 30.0
        for &q in &flows[1..] {
            assert!((q - 30.0).abs() < 1e-12);
        }

        let pressure_array = Array::open(store, "/components/volume/p1/pressure").unwrap();
        let pressures: Vec<f64> = pressure_array.retrieve_array_subset(&full_subset).unwrap();
        // p = 150_000 - 500 * 30 = 135_000
        for &p in &pressures[1..] {
            assert!((p - 135_000.0).abs() < 1e-12);
        }
    }

    #[test]
    fn zarr_sink_writes_to_filesystem_store() {
        let ramp_path = path(&["ramp"]);

        let mut components = BTreeMap::new();
        components.insert(
            ramp_path.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 2.0,
                out_port: None,
            }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                ramp_path,
                port("out"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        )];

        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Filesystem Demo".into(),
            evaluated_globals("0.0", "0.3", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let temp_dir =
            std::env::temp_dir().join(format!("hrafnix_zarr_test_{}", std::process::id()));
        drop(std::fs::remove_dir_all(&temp_dir));

        let mut sink = ZarrOutputSink::filesystem(
            &temp_dir,
            ZarrOutputOptions::new()
                .with_chunk_size(2)
                .with_compression(ZarrCompression::None),
        )
        .unwrap();
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();

        let read_store = Arc::new(FilesystemStore::new(&temp_dir).unwrap());
        let values_array = Array::open(read_store, "/components/ramp/out/value").unwrap();
        assert_eq!(values_array.shape(), &[4]);
        let values: Vec<f64> = values_array
            .retrieve_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![4]).unwrap())
            .unwrap();
        assert!((values[3] - 0.6).abs() < 1e-12);

        drop(std::fs::remove_dir_all(&temp_dir));
    }

    #[derive(Debug)]
    struct GrowingVector {
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for GrowingVector {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let out = ports.port("out")?;
            self.out_port = Some(out);
            ports.signal_nd_mut(out)?.extend_from_slice(&[1.0, 2.0]);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            ports.signal_nd_mut(self.out_port.unwrap())?.push(3.0);
            Ok(())
        }
    }

    fn ramp_model(component: &str) -> SimulationModel {
        let ramp_path = path(&[component]);
        let mut components = BTreeMap::new();
        components.insert(
            ramp_path.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 1.0,
                out_port: None,
            }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                ramp_path,
                port("out"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        )];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        SimulationModel::new(
            "Ramp".into(),
            evaluated_globals("0.0", "0.2", "0.1"),
            components,
            nodes,
            port_bindings,
        )
    }

    fn message_keys(collector: &MessageCollector) -> Vec<String> {
        collector
            .iter()
            .map(|msg| msg.translate_data().message_key().as_str().to_owned())
            .collect()
    }

    #[test]
    fn zarr_sink_rejects_signal_nd_width_change() {
        let vec_path = path(&["vector"]);
        let mut components = BTreeMap::new();
        components.insert(
            vec_path.clone(),
            SimulationComponent::from_signal(GrowingVector { out_port: None }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::NDimensional),
            vec![SimulationEndpoint::new(
                vec_path,
                port("out"),
                None,
                PortType::Output(SignalKind::NDimensional),
            )],
        )];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Vector".into(),
            evaluated_globals("0.0", "0.2", "0.1"),
            components,
            nodes,
            port_bindings,
        );
        let (mut sink, _store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());

        let err = SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink)
            .unwrap_err();
        assert!(message_keys(&err).contains(&"simulation_zarr_signal_width_changed".to_owned()));
    }

    #[test]
    fn zarr_sink_rejects_signal_nd_growth_from_empty() {
        #[derive(Debug)]
        struct EmptyThenPopulatedVector {
            out_port: Option<PortHandle>,
        }

        impl SignalComponent for EmptyThenPopulatedVector {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                self.out_port = Some(ports.port("out")?);
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                ports.signal_nd_mut(self.out_port.unwrap())?.push(1.0);
                Ok(())
            }
        }

        let vec_path = path(&["vector"]);
        let mut components = BTreeMap::new();
        components.insert(
            vec_path.clone(),
            SimulationComponent::from_signal(EmptyThenPopulatedVector { out_port: None }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::NDimensional),
            vec![SimulationEndpoint::new(
                vec_path,
                port("out"),
                None,
                PortType::Output(SignalKind::NDimensional),
            )],
        )];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "EmptyVector".into(),
            evaluated_globals("0.0", "0.2", "0.1"),
            components,
            nodes,
            port_bindings,
        );
        let (mut sink, _store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());

        let err = SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink)
            .unwrap_err();
        assert!(message_keys(&err).contains(&"simulation_zarr_signal_width_changed".to_owned()));
    }

    #[test]
    fn reused_zarr_sink_erases_previous_run_keys() {
        let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        SimulationEngine::run(
            &mut ramp_model("old_ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap();
        SimulationEngine::run(
            &mut ramp_model("new_ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap();

        let keys = store.list().unwrap();
        assert!(
            keys.iter()
                .any(|k| k.as_str().starts_with("components/new_ramp/"))
        );
        assert!(
            !keys
                .iter()
                .any(|k| k.as_str().starts_with("components/old_ramp"))
        );
    }

    #[test]
    fn zarr_sink_rejects_preexisting_nonempty_store() {
        let store = Arc::new(MemoryStore::new());
        store
            .set(
                &StoreKey::new("user_file").unwrap(),
                b"keep".to_vec().into(),
            )
            .unwrap();
        let mut sink = ZarrOutputSink::new(store.clone(), ZarrOutputOptions::new());

        let err = SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap_err();
        assert!(message_keys(&err).contains(&"simulation_zarr_store_not_empty".to_owned()));
        assert_eq!(store.list().unwrap().len(), 1);
    }

    #[test]
    fn formats_utc_timestamps_and_builds_flat_results_paths() {
        assert_eq!(format_utc_timestamp(0), "19700101T000000Z");
        // 2024-02-29T23:59:59Z (leap day)
        assert_eq!(format_utc_timestamp(1_709_251_199), "20240229T235959Z");
        // 2026-12-28T17:20:21Z
        assert_eq!(format_utc_timestamp(1_798_478_421), "20261228T172021Z");

        let hydraulic = FileNameKey::new("hydraulic_demo".into()).unwrap();
        let path = timestamped_results_path_at("/proj", &hydraulic, 1_798_478_421);
        assert_eq!(
            path,
            PathBuf::from("/proj/results/simulation/hydraulic_demo_20261228T172021Z.hxr")
        );

        let hyphenated = FileNameKey::new("my-model_v1".into()).unwrap();
        let hyphen_path = timestamped_results_path_at("/proj", &hyphenated, 0);
        assert_eq!(
            hyphen_path,
            PathBuf::from("/proj/results/simulation/my-model_v1_19700101T000000Z.hxr")
        );

        let single = timestamped_single_file_results_path_at("/proj", &hydraulic, 1_798_478_421);
        assert_eq!(
            single,
            PathBuf::from("/proj/results/simulation/hydraulic_demo_20261228T172021Z.hxrc")
        );

        let max_name = FileNameKey::new("a".repeat(64).into()).unwrap();
        let long_path = timestamped_single_file_results_path_at("/proj", &max_name, 1_798_478_421);
        let suffixed = suffixed_path(&long_path, MAX_UNIQUE_PATH_ATTEMPTS - 1);
        assert!(suffixed.file_name().unwrap().len() <= 255);
    }

    #[test]
    fn reserve_unique_path_appends_suffix_when_result_exists() {
        let root = std::env::temp_dir().join(format!("hrafnix_zarr_unique_{}", std::process::id()));
        drop(std::fs::remove_dir_all(&root));
        let demo = FileNameKey::new("demo".into()).unwrap();
        let base = timestamped_results_path_at(&root, &demo, 0);

        let first = reserve_unique_path(&base, |c| std::fs::create_dir(c)).unwrap();
        let second = reserve_unique_path(&base, |c| std::fs::create_dir(c)).unwrap();
        assert_eq!(first, base);
        assert_eq!(
            second,
            root.join(RESULTS_DIR)
                .join(SIMULATION_RESULTS_DIR)
                .join("demo_19700101T000000Z_1.hxr")
        );
        assert!(second.is_dir());

        drop(std::fs::remove_dir_all(&root));
    }

    #[test]
    fn reserve_timestamped_run_dir_creates_batch_and_test_directories() {
        let root =
            std::env::temp_dir().join(format!("hrafnix_zarr_run_dir_{}", std::process::id()));
        drop(std::fs::remove_dir_all(&root));

        let sweep = FileNameKey::new("sweep".into()).unwrap();
        let stiff_suite = FileNameKey::new("stiff_suite".into()).unwrap();
        let batch_first = reserve_timestamped_run_dir(&root, ResultsCategory::Batch, &sweep)
            .expect("first batch run dir");
        let batch_second = reserve_timestamped_run_dir(&root, ResultsCategory::Batch, &sweep)
            .expect("second batch run dir");
        let test_dir = reserve_timestamped_run_dir(&root, ResultsCategory::Test, &stiff_suite)
            .expect("test run dir");

        assert_eq!(
            batch_first.parent(),
            Some(root.join(RESULTS_DIR).join(BATCH_RESULTS_DIR).as_path())
        );
        assert!(
            batch_first
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("sweep_") && !n.contains("_hxb_"))
        );
        assert!(batch_first.is_dir());
        assert!(batch_second.is_dir());
        assert_ne!(batch_first, batch_second);

        assert_eq!(
            test_dir.parent(),
            Some(root.join(RESULTS_DIR).join(TEST_RESULTS_DIR).as_path())
        );
        assert!(
            test_dir
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("stiff_suite_") && !n.contains("_hxt_"))
        );
        assert!(test_dir.is_dir());

        drop(std::fs::remove_dir_all(&root));
    }

    #[test]
    fn for_run_case_writes_hxr_and_hxrc_inside_run_dir() {
        let make_model = || {
            let ramp_path = path(&["ramp"]);
            let mut components = BTreeMap::new();
            components.insert(
                ramp_path.clone(),
                SimulationComponent::from_signal(RampSource {
                    slope: 2.0,
                    out_port: None,
                }),
            );
            let nodes = vec![SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    ramp_path,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            )];
            let port_bindings = ComponentPortBindings::from_nodes(&nodes);
            SimulationModel::new(
                "Batch Case".into(),
                evaluated_globals("0.0", "0.2", "0.1"),
                components,
                nodes,
                port_bindings,
            )
        };

        let root =
            std::env::temp_dir().join(format!("hrafnix_zarr_run_case_{}", std::process::id()));
        drop(std::fs::remove_dir_all(&root));
        let sweep = FileNameKey::new("sweep".into()).unwrap();
        let run_dir = reserve_timestamped_run_dir(&root, ResultsCategory::Batch, &sweep)
            .expect("batch run dir");

        let nominal_case = FileNameKey::new("nominal".into()).unwrap();
        let (mut nominal_sink, nominal_path) =
            ZarrOutputSink::for_run_case(&run_dir, &nominal_case, false, ZarrOutputOptions::new())
                .expect("nominal sink");
        assert_eq!(nominal_path, run_dir.join("nominal.hxr"));
        SimulationEngine::run(
            &mut make_model(),
            &SimulationOptions::default(),
            &mut nominal_sink,
        )
        .unwrap();
        assert!(nominal_path.is_dir());

        let stiff_case = FileNameKey::new("stiff-case_1".into()).unwrap();
        let (mut stiff_sink, stiff_path) =
            ZarrOutputSink::for_run_case(&run_dir, &stiff_case, true, ZarrOutputOptions::new())
                .expect("stiff sink");
        assert_eq!(stiff_path, run_dir.join("stiff-case_1.hxrc"));
        SimulationEngine::run(
            &mut make_model(),
            &SimulationOptions::default(),
            &mut stiff_sink,
        )
        .unwrap();
        assert!(stiff_path.is_file());
        let zip_store = Arc::new(crate::ZipZarrStore::open(&stiff_path).unwrap());
        let values_array =
            Array::open(Arc::clone(&zip_store), "/components/ramp/out/value").unwrap();
        assert_eq!(values_array.shape(), &[3]);

        // Duplicate case names in the same run directory receive a unique suffix.
        let (_dup_sink, dup_path) =
            ZarrOutputSink::for_run_case(&run_dir, &nominal_case, false, ZarrOutputOptions::new())
                .expect("duplicate nominal sink");
        assert_eq!(dup_path, run_dir.join("nominal_1.hxr"));
        assert!(dup_path.is_dir());

        drop(std::fs::remove_dir_all(&root));
    }

    #[test]
    fn zarr_sink_writes_and_reads_single_file_zip_archive() {
        let ramp_path = path(&["ramp"]);

        let mut components = BTreeMap::new();
        components.insert(
            ramp_path.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 2.0,
                out_port: None,
            }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                ramp_path,
                port("out"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        )];

        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Single File Demo".into(),
            evaluated_globals("0.0", "0.3", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let zip_path =
            std::env::temp_dir().join(format!("hrafnix_zarr_single_{}.hxrc", std::process::id()));
        drop(std::fs::remove_file(&zip_path));

        let mut sink =
            ZarrOutputSink::single_file(&zip_path, ZarrOutputOptions::new().with_chunk_size(2))
                .unwrap();
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
        assert!(zip_path.is_file());

        let zip_store = Arc::new(crate::ZipZarrStore::open(&zip_path).unwrap());
        let values_array =
            Array::open(Arc::clone(&zip_store), "/components/ramp/out/value").unwrap();
        assert_eq!(values_array.shape(), &[4]);
        let values: Vec<f64> = values_array
            .retrieve_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![4]).unwrap())
            .unwrap();
        assert!((values[3] - 0.6).abs() < 1e-12);

        drop(std::fs::remove_file(&zip_path));
    }

    #[test]
    fn single_file_sink_skips_zip_write_when_not_initialized() {
        let zip_path =
            std::env::temp_dir().join(format!("hrafnix_zarr_uninit_{}.hxrc", std::process::id()));
        drop(std::fs::remove_file(&zip_path));

        let mut sink = ZarrOutputSink::single_file(&zip_path, ZarrOutputOptions::new()).unwrap();
        sink.on_finalize(0).unwrap();
        assert!(!zip_path.exists());
    }

    #[test]
    fn run_parallel_on_series_propagates_worker_panic() {
        let store: ReadableWritableListableStorage = Arc::new(MemoryStore::new());
        create_group(&store, "/", Map::new()).unwrap();
        let mut s1 =
            ChunkedSeries::create(&store, "/s1", 4, 2, ZarrCompression::None, Map::new()).unwrap();
        let mut s2 =
            ChunkedSeries::create(&store, "/s2", 4, 2, ZarrCompression::None, Map::new()).unwrap();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut refs = [&mut s1, &mut s2];
            drop(run_parallel_on_series(&mut refs, true, |_| {
                panic!("simulated worker panic");
            }));
        }));
        assert!(result.is_err());
    }

    #[test]
    fn project_single_file_results_archive_the_matching_directory() {
        let root = std::env::temp_dir().join(format!(
            "hrafnix_zarr_single_reserve_{}",
            std::process::id()
        ));
        drop(std::fs::remove_dir_all(&root));

        let demo = FileNameKey::new("demo".into()).unwrap();
        let (sink_a, path_a) =
            ZarrOutputSink::for_project_single_file_results(&root, &demo, ZarrOutputOptions::new())
                .unwrap();
        let (mut sink_b, path_b) = ZarrOutputSink::for_project_single_file_results(
            &root,
            &demo,
            ZarrOutputOptions::new().with_chunk_size(2),
        )
        .unwrap();

        let stage_a = archive_staging_path(&path_a);
        let stage_b = archive_staging_path(&path_b);
        assert_ne!(path_a, path_b);
        assert!(stage_a.is_dir());
        assert!(stage_b.is_dir());
        let fallback = path_b.with_extension("hxr");
        assert!(!fallback.exists());
        assert_eq!(
            reserve_result_directory(&fallback).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert!(!path_a.exists());
        assert!(!path_b.exists());
        assert!(archive_reservation_path(&path_a).is_file());
        assert!(archive_reservation_path(&path_b).is_file());

        drop(sink_a);
        assert!(!path_a.exists());
        assert!(!stage_a.exists());
        assert!(!archive_reservation_path(&path_a).exists());

        SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut sink_b,
        )
        .unwrap();
        assert!(stage_b.join("time/c/0").is_file());
        assert!(stage_b.join("time/c/1").is_file());
        assert!(!fallback.exists());
        drop(sink_b);
        assert!(!stage_b.exists());
        assert!(!archive_reservation_path(&path_b).exists());
        assert!(path_b.is_file());
        let zip_store = Arc::new(crate::ZipZarrStore::open(&path_b).unwrap());
        let time_array = Array::open(zip_store, "/time").unwrap();
        let times: Vec<f64> = time_array
            .retrieve_array_subset(&ArraySubset::new_with_shape(vec![3]))
            .unwrap();
        assert_eq!(times, [0.0, 0.1, 0.2]);

        drop(time_array);
        drop(std::fs::remove_dir_all(&root));
    }

    #[test]
    fn project_single_file_results_keep_readable_directory_when_publication_fails() {
        let root = std::env::temp_dir().join(format!(
            "hrafnix_zarr_single_publish_failure_{}",
            std::process::id()
        ));
        let demo = FileNameKey::new("demo".into()).unwrap();
        let (mut sink, archive) =
            ZarrOutputSink::for_project_single_file_results(&root, &demo, ZarrOutputOptions::new())
                .unwrap();
        std::fs::write(&archive, b"existing archive").unwrap();

        let errors = SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap_err();
        assert!(message_keys(&errors).contains(&"simulation_zarr_archive_write".to_owned()));
        assert!(!archive_staging_path(&archive).exists());
        drop(sink);
        assert!(!archive_reservation_path(&archive).exists());
        assert_eq!(std::fs::read(&archive).unwrap(), b"existing archive");

        let store = Arc::new(FilesystemStore::new(archive.with_extension("hxr")).unwrap());
        let time_array = Array::open(store, "/time").unwrap();
        let times: Vec<f64> = time_array
            .retrieve_array_subset(&ArraySubset::new_with_shape(vec![3]))
            .unwrap();
        assert_eq!(times, [0.0, 0.1, 0.2]);
        drop(time_array);
        drop(std::fs::remove_dir_all(&root));
    }

    #[derive(Debug)]
    struct AbortAtStep {
        abort_step: usize,
        steps_seen: usize,
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for AbortAtStep {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let handle = ports.port("out")?;
            ports.set_signal_scalar(handle, 0.0)?;
            self.out_port = Some(handle);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.steps_seen += 1;
            if self.steps_seen == self.abort_step {
                let mut collector = MessageCollector::new();
                collector.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "simulation_component_error",
                    )
                    .build(),
                );
                return Err(collector);
            }
            if let Some(handle) = self.out_port {
                ports.set_signal_scalar(handle, context.time())?;
            }
            Ok(())
        }
    }

    #[test]
    fn zarr_sink_resizes_arrays_and_updates_total_samples_on_early_abort() {
        let comp_path = path(&["aborter"]);
        let mut components = BTreeMap::new();
        components.insert(
            comp_path.clone(),
            SimulationComponent::from_signal(AbortAtStep {
                abort_step: 3,
                steps_seen: 0,
                out_port: None,
            }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                comp_path,
                port("out"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        )];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Early Abort Demo".into(),
            evaluated_globals("0.0", "1.0", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let (mut sink, store) =
            ZarrOutputSink::in_memory(ZarrOutputOptions::new().with_chunk_size(4));
        let err = SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink);
        assert!(err.is_err());

        // Initial sample + 2 completed steps = 3 samples (aborted on step 3 before recording).
        let time_array = Array::open(Arc::clone(&store), "/time").unwrap();
        assert_eq!(time_array.shape(), &[3]);
        let val_array = Array::open(Arc::clone(&store), "/components/aborter/out/value").unwrap();
        assert_eq!(val_array.shape(), &[3]);
        let root_group = zarrs::group::Group::open(store, "/").unwrap();
        assert_eq!(
            root_group.attributes().get("total_samples"),
            Some(&json!(3))
        );
    }

    #[derive(Debug)]
    struct MultiInSink;

    impl SignalComponent for MultiInSink {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let handle = ports.multi_port("in")?;
            let _ = ports.multi_port_len(handle)?;
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }
    }

    #[test]
    fn zarr_sink_records_multiport_and_nested_component_paths() {
        let src0 = path(&["src0"]);
        let src1 = path(&["src1"]);
        let comp_path = path(&["sub", "mux"]);
        let mut components = BTreeMap::new();
        components.insert(
            src0.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 1.0,
                out_port: None,
            }),
        );
        components.insert(
            src1.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 2.0,
                out_port: None,
            }),
        );
        components.insert(
            comp_path.clone(),
            SimulationComponent::from_signal(MultiInSink),
        );
        let nodes = vec![
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![
                    SimulationEndpoint::new(
                        src0,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    ),
                    SimulationEndpoint::new(
                        comp_path.clone(),
                        port("in"),
                        Some(0),
                        PortType::InputMulti(SignalKind::Scalar),
                    ),
                ],
            ),
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![
                    SimulationEndpoint::new(
                        src1,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    ),
                    SimulationEndpoint::new(
                        comp_path,
                        port("in"),
                        Some(1),
                        PortType::InputMulti(SignalKind::Scalar),
                    ),
                ],
            ),
        ];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Multiport Nested".into(),
            evaluated_globals("0.0", "0.2", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();

        let sub0 = Array::open(Arc::clone(&store), "/components/sub/mux/in/0/value").unwrap();
        let sub1 = Array::open(Arc::clone(&store), "/components/sub/mux/in/1/value").unwrap();
        assert_eq!(sub0.shape(), &[3]);
        assert_eq!(sub1.shape(), &[3]);
        let v0: Vec<f64> = sub0
            .retrieve_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![3]).unwrap())
            .unwrap();
        let v1: Vec<f64> = sub1
            .retrieve_array_subset(&ArraySubset::new_with_start_shape(vec![0], vec![3]).unwrap())
            .unwrap();
        assert!((v0[2] - 0.2).abs() < 1e-12);
        assert!((v1[2] - 0.4).abs() < 1e-12);
    }

    #[test]
    fn zarr_sink_reports_single_endpoint_multiport_as_disconnected() {
        let src = path(&["src"]);
        let sink_path = path(&["mux"]);
        let mut components = BTreeMap::new();
        components.insert(
            src.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 1.0,
                out_port: None,
            }),
        );
        components.insert(
            sink_path.clone(),
            SimulationComponent::from_signal(MultiInSink),
        );
        let nodes = vec![
            // Connected subport 0 (shared with src.out)
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![
                    SimulationEndpoint::new(
                        src,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    ),
                    SimulationEndpoint::new(
                        sink_path.clone(),
                        port("in"),
                        Some(0),
                        PortType::InputMulti(SignalKind::Scalar),
                    ),
                ],
            ),
            // Disconnected subport 1 (single-endpoint InputMulti node)
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    sink_path,
                    port("in"),
                    Some(1),
                    PortType::InputMulti(SignalKind::Scalar),
                )],
            ),
        ];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Single-Endpoint Multiport".into(),
            evaluated_globals("0.0", "0.1", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();

        let sub0 = zarrs::group::Group::open(Arc::clone(&store), "/components/mux/in/0").unwrap();
        let sub1 = zarrs::group::Group::open(store, "/components/mux/in/1").unwrap();
        assert_eq!(sub0.attributes().get("connected"), Some(&json!(true)));
        assert_eq!(sub1.attributes().get("connected"), Some(&json!(false)));
    }

    #[test]
    fn on_finalize_consumes_initialized_flag_so_reused_sink_does_not_rewrite_archive() {
        let zip_path = std::env::temp_dir().join(format!(
            "hrafnix_zarr_finalize_once_{}.hxrc",
            std::process::id()
        ));
        drop(std::fs::remove_file(&zip_path));

        let mut sink = ZarrOutputSink::single_file(&zip_path, ZarrOutputOptions::new()).unwrap();
        SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap();
        assert!(zip_path.is_file());

        // Remove the written archive and simulate a failed subsequent run that calls on_finalize
        // without calling on_initialize.
        std::fs::remove_file(&zip_path).unwrap();
        sink.on_finalize(0).unwrap();
        assert!(!zip_path.exists());
    }

    #[test]
    fn encodes_and_decodes_windows_reserved_component_and_port_names() {
        for raw in ["con", "aux", "nul", "prn", "com1", "lpt9", "_con", "mass"] {
            let encoded = encode_zarr_path_segment(raw);
            assert_eq!(decode_zarr_path_segment(&encoded), raw);
        }
        assert_eq!(encode_zarr_path_segment("con"), "_con");
        assert_eq!(encode_zarr_path_segment("aux"), "_aux");
        assert_eq!(encode_zarr_path_segment("com1"), "_com1");
        assert_eq!(encode_zarr_path_segment("_con"), "__con");
        assert_eq!(encode_zarr_path_segment("mass"), "mass");

        let comp_path = path(&["con"]);
        let mut components = BTreeMap::new();
        components.insert(
            comp_path.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 1.0,
                out_port: None,
            }),
        );
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                comp_path,
                port("out"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        )];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Reserved Component".into(),
            evaluated_globals("0.0", "0.1", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
        let arr = Array::open(store, "/components/_con/out/value").unwrap();
        assert_eq!(arr.shape(), &[2]);
    }

    #[test]
    fn zarr_sink_caps_chunk_size_to_planned_sample_count() {
        let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap();

        let time_array = Array::open(Arc::clone(&store), "/time").unwrap();
        assert_eq!(time_array.shape(), &[3]);
        assert_eq!(
            time_array.chunk_shape(&[0]).unwrap().as_slice(),
            &[std::num::NonZeroU64::new(3).unwrap()]
        );
        assert_eq!(sink.time_series.as_ref().unwrap().buffer.capacity(), 0);
    }

    #[test]
    fn zarr_sink_filters_recorded_signals_and_preserves_field_indices() {
        #[derive(Debug)]
        struct Vec3RampSource {
            out_port: Option<PortHandle>,
        }

        impl SignalComponent for Vec3RampSource {
            fn initialize(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let out = ports.port("out")?;
                self.out_port = Some(out);
                let t = context.time();
                ports.set_signal_3d(out, [t, t * 10.0, t * 100.0])?;
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                context: &SimulationContext,
                ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let t = context.time();
                ports.set_signal_3d(self.out_port.unwrap(), [t, t * 10.0, t * 100.0])?;
                Ok(())
            }
        }

        let comp_a = path(&["a"]);
        let comp_b = path(&["con"]);
        let comp_vec = path(&["vec"]);
        let mut components = BTreeMap::new();
        components.insert(
            comp_a.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 2.0,
                out_port: None,
            }),
        );
        components.insert(
            comp_b.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 5.0,
                out_port: None,
            }),
        );
        components.insert(
            comp_vec.clone(),
            SimulationComponent::from_signal(Vec3RampSource { out_port: None }),
        );
        let nodes = vec![
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    comp_a,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    comp_b,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
            SimulationNode::new(
                NodeKind::Signal(SignalKind::ThreeDimensional),
                vec![SimulationEndpoint::new(
                    comp_vec,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::ThreeDimensional),
                )],
            ),
        ];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Filtered".into(),
            evaluated_globals("0.0", "0.2", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let options = ZarrOutputOptions::new()
            .with_chunk_size(2)
            .with_recorded_signals(["con/out/value", "vec/out/v2"]);
        let (mut sink, store) = ZarrOutputSink::in_memory(options);
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();

        assert!(zarrs::group::Group::open(Arc::clone(&store), "/components/a").is_err());
        assert!(Array::open(Arc::clone(&store), "/components/a/out/value").is_err());
        assert!(Array::open(Arc::clone(&store), "/components/vec/out/v0").is_err());
        assert!(Array::open(Arc::clone(&store), "/components/vec/out/v1").is_err());
        let subset = ArraySubset::new_with_shape(vec![3]);
        let time_array = Array::open(Arc::clone(&store), "/time").unwrap();
        let times: Vec<f64> = time_array.retrieve_array_subset(&subset).unwrap();
        assert_eq!(times, vec![0.0, 0.1, 0.2]);
        let val_array = Array::open(Arc::clone(&store), "/components/_con/out/value").unwrap();
        let vals: Vec<f64> = val_array.retrieve_array_subset(&subset).unwrap();
        assert!((vals[2] - 1.0).abs() < 1e-12);
        let v2_array = Array::open(store, "/components/vec/out/v2").unwrap();
        let v2_vals: Vec<f64> = v2_array.retrieve_array_subset(&subset).unwrap();
        assert!((v2_vals[1] - 10.0).abs() < 1e-12);
        assert!((v2_vals[2] - 20.0).abs() < 1e-12);
    }

    #[test]
    fn zarr_sink_round_trips_all_compression_modes_with_partial_chunks() {
        for (compression, expected_codecs) in [
            (ZarrCompression::None, vec!["bytes"]),
            (ZarrCompression::Gzip(3), vec!["bytes", "gzip"]),
            (ZarrCompression::Pcodec(5), vec!["numcodecs.pcodec"]),
        ] {
            let options = ZarrOutputOptions::new()
                .with_chunk_size(2)
                .with_compression(compression);
            let (mut sink, store) = ZarrOutputSink::in_memory(options);
            SimulationEngine::run(
                &mut ramp_model("ramp"),
                &SimulationOptions::default(),
                &mut sink,
            )
            .unwrap();

            let subset = ArraySubset::new_with_shape(vec![3]);
            let time_array = Array::open(Arc::clone(&store), "/time").unwrap();
            let times: Vec<f64> = time_array.retrieve_array_subset(&subset).unwrap();
            assert_eq!(times, vec![0.0, 0.1, 0.2]);
            let val_array = Array::open(store, "/components/ramp/out/value").unwrap();
            let metadata = serde_json::to_value(val_array.metadata()).unwrap();
            let codec_names: Vec<&str> = metadata["codecs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|codec| codec["name"].as_str().unwrap())
                .collect();
            assert_eq!(codec_names, expected_codecs);
            let vals: Vec<f64> = val_array.retrieve_array_subset(&subset).unwrap();
            assert_eq!(vals.len(), 3);
            assert!((vals[2] - 0.2).abs() < 1e-12);
        }
    }

    #[test]
    fn zarr_sink_rejects_colliding_component_and_port_paths_before_writing() {
        let comp_a = path(&["a"]);
        let comp_a_out = path(&["a", "out"]);
        let mut components = BTreeMap::new();
        components.insert(
            comp_a.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 1.0,
                out_port: None,
            }),
        );
        components.insert(
            comp_a_out.clone(),
            SimulationComponent::from_signal(RampSource {
                slope: 2.0,
                out_port: None,
            }),
        );
        let nodes = vec![
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    comp_a,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    comp_a_out,
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
        ];
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let mut model = SimulationModel::new(
            "Colliding Paths".into(),
            evaluated_globals("0.0", "0.1", "0.1"),
            components,
            nodes,
            port_bindings,
        );

        let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        let err = SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink)
            .unwrap_err();
        assert!(message_keys(&err).contains(&"simulation_zarr_group_create".to_owned()));
        assert_eq!(store.list().unwrap().len(), 0);
    }

    #[test]
    fn single_file_sink_rejects_existing_archive_but_allows_reuse() {
        let zip_path = std::env::temp_dir().join(format!(
            "hrafnix_zarr_single_no_overwrite_{}.hxrc",
            std::process::id()
        ));
        drop(std::fs::remove_file(&zip_path));
        std::fs::write(&zip_path, b"existing-archive").unwrap();

        let mut fresh_sink =
            ZarrOutputSink::single_file(&zip_path, ZarrOutputOptions::new()).unwrap();
        let err = SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut fresh_sink,
        )
        .unwrap_err();
        assert!(message_keys(&err).contains(&"simulation_zarr_store_not_empty".to_owned()));
        assert_eq!(std::fs::read(&zip_path).unwrap(), b"existing-archive");

        // Remove the pre-existing file; a sink that owns its destination may overwrite on reuse.
        std::fs::remove_file(&zip_path).unwrap();
        let mut owned_sink =
            ZarrOutputSink::single_file(&zip_path, ZarrOutputOptions::new()).unwrap();
        SimulationEngine::run(
            &mut ramp_model("first"),
            &SimulationOptions::default(),
            &mut owned_sink,
        )
        .unwrap();
        SimulationEngine::run(
            &mut ramp_model("second"),
            &SimulationOptions::default(),
            &mut owned_sink,
        )
        .unwrap();

        let zip_store = crate::ZipZarrStore::open(&zip_path).unwrap();
        let keys = zip_store.list().unwrap();
        assert!(
            keys.iter()
                .any(|k| k.as_str().starts_with("components/second/"))
        );
        assert!(
            !keys
                .iter()
                .any(|k| k.as_str().starts_with("components/first/"))
        );

        drop(std::fs::remove_file(&zip_path));
    }

    #[test]
    fn concurrent_project_result_reservations_assign_unique_paths() {
        let project_root = std::env::temp_dir().join(format!(
            "hrafnix_zarr_concurrent_reserve_{}",
            std::process::id()
        ));
        drop(std::fs::remove_dir_all(&project_root));
        let model_name = FileNameKey::new("spring_mass".into()).unwrap();
        let barrier = Arc::new(std::sync::Barrier::new(8));

        let reserved: Vec<(ZarrOutputSink, PathBuf)> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|idx| {
                    let root = &project_root;
                    let name = &model_name;
                    let barrier = Arc::clone(&barrier);
                    scope.spawn(move || {
                        barrier.wait();
                        if idx % 2 == 0 {
                            ZarrOutputSink::for_project_results(
                                root,
                                name,
                                ZarrOutputOptions::new(),
                            )
                            .unwrap()
                        } else {
                            ZarrOutputSink::for_project_single_file_results(
                                root,
                                name,
                                ZarrOutputOptions::new(),
                            )
                            .unwrap()
                        }
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect()
        });

        let unique: BTreeSet<_> = reserved
            .iter()
            .map(|(_, path)| archive_reservation_path(path))
            .collect();
        assert_eq!(unique.len(), reserved.len());
        drop(reserved);
        drop(std::fs::remove_dir_all(&project_root));
    }

    #[test]
    fn windows_reservation_retry_classifies_delete_pending_and_preserves_acl_errors() {
        // Metadata confirms entry exists -> AlreadyExists.
        let err = reserve_result_name_with_ops(
            || Err(io::ErrorKind::PermissionDenied.into()),
            || Ok(()),
            || DirEntryLookup::Unreadable,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

        // Metadata denied but parent directory lists the entry (delete-pending) -> AlreadyExists.
        let err = reserve_result_name_with_ops(
            || Err(io::ErrorKind::PermissionDenied.into()),
            || Err(io::ErrorKind::PermissionDenied.into()),
            || DirEntryLookup::Present,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

        // Metadata denied and entry disappears before read_dir -> retries and succeeds.
        let mut opens = 0_u32;
        reserve_result_name_with_ops(
            || {
                opens += 1;
                if opens == 1 {
                    Err(io::ErrorKind::PermissionDenied.into())
                } else {
                    Ok(())
                }
            },
            || Err(io::ErrorKind::PermissionDenied.into()),
            || DirEntryLookup::Absent,
        )
        .unwrap();
        assert_eq!(opens, 2);

        // Metadata returns NotFound after delete-pending finishes -> retries and succeeds.
        let mut opens = 0_u32;
        reserve_result_name_with_ops(
            || {
                opens += 1;
                if opens == 1 {
                    Err(io::ErrorKind::PermissionDenied.into())
                } else {
                    Ok(())
                }
            },
            || Err(io::ErrorKind::NotFound.into()),
            || DirEntryLookup::Unreadable,
        )
        .unwrap();
        assert_eq!(opens, 2);

        // Unreadable parent directory (ACL denies access) -> preserves PermissionDenied immediately.
        let mut opens = 0_u32;
        let err = reserve_result_name_with_ops(
            || {
                opens += 1;
                Err(io::ErrorKind::PermissionDenied.into())
            },
            || Err(io::ErrorKind::PermissionDenied.into()),
            || DirEntryLookup::Unreadable,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(opens, 1);

        // Persistent PermissionDenied with absent entry (read-only parent dir) -> PermissionDenied.
        let err = reserve_result_name_with_ops(
            || Err(io::ErrorKind::PermissionDenied.into()),
            || Err(io::ErrorKind::NotFound.into()),
            || DirEntryLookup::Absent,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn single_file_sink_rejects_caller_populated_staging_store() {
        let zip_path = std::env::temp_dir().join(format!(
            "hrafnix_zarr_single_prepopulated_{}.hxrc",
            std::process::id()
        ));
        drop(std::fs::remove_file(&zip_path));

        let mut sink = ZarrOutputSink::single_file(&zip_path, ZarrOutputOptions::new()).unwrap();
        sink.store()
            .set(
                &StoreKey::new("caller_key").unwrap(),
                b"data".to_vec().into(),
            )
            .unwrap();
        let err = SimulationEngine::run(
            &mut ramp_model("ramp"),
            &SimulationOptions::default(),
            &mut sink,
        )
        .unwrap_err();
        assert!(message_keys(&err).contains(&"simulation_zarr_store_not_empty".to_owned()));
        assert!(!zip_path.exists());
    }

    #[cfg(windows)]
    #[test]
    fn windows_delete_pending_reservation_reports_already_exists_until_handle_closes() {
        use std::os::windows::fs::OpenOptionsExt;

        let root = std::env::temp_dir().join(format!(
            "hrafnix_zarr_win_delete_pending_{}",
            std::process::id()
        ));
        drop(std::fs::remove_dir_all(&root));
        std::fs::create_dir_all(&root).unwrap();
        let reservation = root.join("demo.hxrc-reservation");

        // Hold an open handle with FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE (0x7),
        // then open and drop a second handle with DELETE access (0x0001_0000) and
        // FILE_FLAG_DELETE_ON_CLOSE (0x0400_0000) so NTFS keeps the entry in classic
        // delete-pending state until `held` drops (`std::fs::remove_file` uses POSIX unlink
        // semantics on modern Windows, which removes the directory entry immediately).
        let held = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0x7)
            .open(&reservation)
            .unwrap();
        let mark_delete = std::fs::OpenOptions::new()
            .access_mode(0x0001_0000)
            .share_mode(0x7)
            .custom_flags(0x0400_0000)
            .open(&reservation)
            .unwrap();
        drop(mark_delete);

        let err = reserve_result_name(&reservation).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

        drop(held);
        reserve_result_name(&reservation).unwrap();
        drop(std::fs::remove_dir_all(&root));
    }

    #[test]
    fn zarr_sink_writes_model_snapshot_group() {
        let mut model = SimulationModel::new(
            "Snapshot Demo".into(),
            evaluated_globals("0.0", "0.2", "0.1"),
            BTreeMap::new(),
            Vec::new(),
            BTreeMap::new(),
        );

        let mut snapshot = ModelSnapshot::new("models\\demo.hxm")
            .with_manifest("file-version = \"1\"\n[package]\nname = \"demo\"\n");
        snapshot.insert_file("models\\demo.hxm", "{\"file-version\":\"1\"}");
        snapshot.insert_file("components\\valve.hxc", "{\"component\":true}");

        let (sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
        let mut sink = sink.with_snapshot(snapshot);
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();

        let group = zarrs::group::Group::open(store, "/snapshot").unwrap();
        let attrs = group.attributes();
        assert_eq!(
            attrs.get("model_path").and_then(Value::as_str),
            Some("models/demo.hxm")
        );
        assert!(
            attrs
                .get("manifest")
                .and_then(Value::as_str)
                .unwrap()
                .contains("name = \"demo\"")
        );
        let files = attrs.get("files").and_then(Value::as_object).unwrap();
        assert_eq!(
            files.get("models/demo.hxm").and_then(Value::as_str),
            Some("{\"file-version\":\"1\"}")
        );
        assert_eq!(
            files.get("components/valve.hxc").and_then(Value::as_str),
            Some("{\"component\":true}")
        );
    }
}
