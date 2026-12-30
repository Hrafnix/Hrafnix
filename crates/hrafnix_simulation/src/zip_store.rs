//! Single-file `.hxrc` result container (ZIP `Stored` method 0) writer and Zarr v3
//! [`ReadableStorageTraits`] / [`ListableStorageTraits`] reader backed by the [`zip`] crate.
//!
//! Because Zarr v3 chunks are already compressed by the array's codec (e.g. `pcodec` or Gzip),
//! entries are stored uncompressed (`CompressionMethod::Stored`), matching Zarr's `ZipStore`
//! recommendation and avoiding double compression while allowing partial byte-range reads
//! directly from the archive. ZIP64 records are emitted automatically for large archives.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use zarrs::storage::byte_range::{ByteRange, ByteRangeIterator};
use zarrs::storage::{
    ListableStorageTraits, MaybeBytesIterator, ReadableStorageTraits, StorageError, StoreKey,
    StoreKeys, StoreKeysPrefixes, StorePrefix, StorePrefixes,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Maximum number of candidate sibling temporary filenames tried when reserving a ZIP write.
const MAX_TEMP_ZIP_ATTEMPTS: u32 = 10_000;
/// Streaming CRC-32 validation buffer size for partial reads (16 KiB).
const CRC_BUF_LEN: usize = 16 * 1024;

/// Builds a bounded sibling temporary path next to `zip_path` for sequence number `seq`.
///
/// The basename is independent of `zip_path`'s filename so saving archives near the filesystem's
/// filename-length limit never fails with `ENAMETOOLONG`.
fn temp_zip_path_with_seq(zip_path: &Path, seq: u64) -> PathBuf {
    zip_path.with_file_name(format!(".hrafnix.tmp.{}.{seq}", std::process::id()))
}

/// Atomically creates a new sibling temporary file next to `zip_path` using exclusive creation,
/// retrying on filename collisions so pre-existing files or symlinks are never followed or removed.
fn create_temp_zip_file_with_counter(
    zip_path: &Path,
    counter: &AtomicU64,
) -> Result<(PathBuf, File), String> {
    for _ in 0..MAX_TEMP_ZIP_ATTEMPTS {
        let seq = counter.fetch_add(1, Ordering::Relaxed);
        let candidate = temp_zip_path_with_seq(zip_path, seq);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => {
                return Err(format!(
                    "failed to create temporary archive '{}': {err}",
                    candidate.display()
                ));
            }
        }
    }
    Err(format!(
        "failed to reserve a unique temporary archive path next to '{}'",
        zip_path.display()
    ))
}

/// Atomically creates a unique sibling temporary file next to `zip_path`.
fn create_temp_zip_file(zip_path: &Path) -> Result<(PathBuf, File), String> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    create_temp_zip_file_with_counter(zip_path, &COUNTER)
}

/// Checks hard-link support on the results volume before simulation starts.
pub(crate) fn check_archive_publication(staging_dir: &Path) -> io::Result<()> {
    let source = staging_dir.join("archive-probe");
    let destination = staging_dir.join("archive-probe-published");
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&source)?;
    let linked = std::fs::hard_link(&source, &destination);
    let cleanup = std::fs::remove_file(source);
    linked?;
    std::fs::remove_file(destination)?;
    cleanup
}

/// Writes every key from `store` into a standards-compliant `ZIP_STORED` archive at `zip_path`.
///
/// The archive is written to a sibling temporary file and renamed into place only after all
/// entries and the End of Central Directory record have been flushed, preventing truncated
/// `.hxrc` files on error. ZIP64 records are emitted automatically for large archives.
///
/// # Errors
///
/// Returns a human-readable error message if listing, reading, or writing fails, or if an entry
/// name exceeds the 65,535-byte ZIP limit.
pub fn write_store_to_zip<S: ReadableStorageTraits + ListableStorageTraits + ?Sized>(
    store: &S,
    zip_path: &Path,
) -> Result<(), String> {
    write_store_to_zip_unless_interrupted(store, zip_path, true, || false).map(|_| ())
}

/// Atomically replaces `destination` with `source`, preserving `destination` on failure.
///
/// Uses `rename(2)` on Unix and [`std::fs::rename`] on Windows (never deleting `destination`
/// before the rename succeeds). On Windows, if `destination` has the read-only attribute set,
/// clears read-only to allow replacement and restores it if the retry still fails.
///
/// # Errors
///
/// Returns an [`io::Error`] if the file cannot be moved into place.
pub fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    match std::fs::rename(source, destination) {
        Ok(()) => Ok(()),
        #[cfg(windows)]
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
            if let Ok(meta) = std::fs::metadata(destination)
                && meta.permissions().readonly()
            {
                let mut writable = meta.permissions();
                writable.set_readonly(false);
                if std::fs::set_permissions(destination, writable).is_ok() {
                    return match std::fs::rename(source, destination) {
                        Ok(()) => Ok(()),
                        Err(retry_err) => {
                            let mut readonly = meta.permissions();
                            readonly.set_readonly(true);
                            drop(std::fs::set_permissions(destination, readonly));
                            Err(retry_err)
                        }
                    };
                }
            }
            Err(err)
        }
        Err(err) => Err(err),
    }
}

/// Returns `false` if interrupted before publishing the archive.
///
/// First publication uses an atomic hard link. Intentional replacement uses [`replace_file`].
pub(crate) fn write_store_to_zip_unless_interrupted<
    S: ReadableStorageTraits + ListableStorageTraits + ?Sized,
>(
    store: &S,
    zip_path: &Path,
    replace_existing: bool,
    interrupted: impl Fn() -> bool,
) -> Result<bool, String> {
    if interrupted() {
        return Ok(false);
    }
    if let Some(parent) = zip_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("failed to create '{}': {err}", parent.display()))?;
    }

    let mut keys = store
        .list()
        .map_err(|err| format!("failed to list Zarr store keys: {err}"))?;
    keys.sort();

    let (temp_path, file) = create_temp_zip_file(zip_path)?;
    match write_store_to_zip_file(store, keys, file, &interrupted) {
        Ok(true) if !interrupted() => {}
        result => {
            drop(std::fs::remove_file(&temp_path));
            return result.map(|_| false);
        }
    }

    let result = if replace_existing {
        replace_file(&temp_path, zip_path)
    } else {
        std::fs::hard_link(&temp_path, zip_path)
    };
    if let Err(err) = result {
        drop(std::fs::remove_file(&temp_path));
        return Err(format!(
            "failed to publish '{}' at '{}': {err}",
            temp_path.display(),
            zip_path.display()
        ));
    }
    if !replace_existing {
        drop(std::fs::remove_file(&temp_path));
    }
    Ok(true)
}

/// Streams all `keys` from `store` into an already-created ZIP `file`.
fn write_store_to_zip_file<S: ReadableStorageTraits + ?Sized>(
    store: &S,
    keys: StoreKeys,
    file: File,
    interrupted: impl Fn() -> bool,
) -> Result<bool, String> {
    let mut writer = ZipWriter::new(BufWriter::new(file));

    for key in keys {
        if interrupted() {
            return Ok(false);
        }
        let Some(bytes) = store
            .get(&key)
            .map_err(|err| format!("failed to read Zarr key '{}': {err}", key.as_str()))?
        else {
            continue;
        };

        let name = key.as_str().trim_start_matches('/');
        if u16::try_from(name.len()).is_err() {
            return Err(format!("ZIP entry name too long: '{name}'"));
        }
        let size =
            u64::try_from(bytes.len()).map_err(|_| format!("ZIP entry '{name}' size overflow"))?;
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .large_file(size >= u64::from(u32::MAX));
        writer
            .start_file(name, options)
            .and_then(|()| writer.write_all(&bytes).map_err(Into::into))
            .map_err(|err| format!("failed to write ZIP entry '{name}': {err}"))?;
    }

    let mut inner = writer
        .finish()
        .map_err(|err| format!("failed to finalize ZIP archive: {err}"))?;
    inner.flush().map_err(|err| err.to_string())?;
    Ok(true)
}

/// Indexed metadata for one `Stored` entry inside a [`ZipZarrStore`].
#[derive(Debug, Clone, Copy)]
struct ZipEntry {
    /// Entry index inside the backing [`ZipArchive`].
    archive_index: usize,
    /// Dense index into [`ZipZarrStore::validated`].
    validated_index: usize,
    /// Payload size in bytes.
    size: u64,
}

/// Read-only Zarr v3 store backed by a single-file `.hxrc` archive (`ZIP_STORED`, optionally ZIP64).
#[derive(Debug)]
pub struct ZipZarrStore {
    /// Backing ZIP archive guarded for concurrent reads.
    archive: Mutex<ZipArchive<File>>,
    /// Archive entries keyed by Zarr `StoreKey` string (no leading `/`).
    entries: BTreeMap<String, ZipEntry>,
    /// Per-entry flag set once the payload CRC-32 has been verified.
    validated: Box<[AtomicBool]>,
}

impl ZipZarrStore {
    /// Opens an existing `.hxrc` archive and indexes its Central Directory.
    ///
    /// # Errors
    ///
    /// Returns a [`StorageError`] if the file cannot be opened or is not a valid `ZIP_STORED`
    /// archive containing valid Zarr keys.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let file = File::open(path.as_ref()).map_err(StorageError::from)?;
        let mut archive = ZipArchive::new(file)
            .map_err(|err| StorageError::Other(format!("invalid ZIP archive: {err}")))?;

        let mut entries = BTreeMap::new();
        for archive_index in 0..archive.len() {
            let entry = archive.by_index_raw(archive_index).map_err(|err| {
                StorageError::Other(format!("invalid ZIP entry #{archive_index}: {err}"))
            })?;
            if entry.is_dir() {
                continue;
            }
            let method = entry.compression();
            if method != CompressionMethod::Stored {
                return Err(StorageError::Other(format!(
                    "unsupported ZIP compression method {method:?}; expected Stored"
                )));
            }
            if entry.compressed_size() != entry.size() {
                return Err(StorageError::Other(
                    "ZIP stored entry compressed size does not match uncompressed size".to_owned(),
                ));
            }

            let raw_name = entry
                .name()
                .map_err(|err| {
                    StorageError::Other(format!("invalid ZIP entry name #{archive_index}: {err}"))
                })?
                .into_owned();
            let normalized = raw_name.trim_start_matches('/');
            StoreKey::new(normalized).map_err(|err| {
                StorageError::Other(format!(
                    "invalid Zarr key '{raw_name}' in ZIP archive: {err}"
                ))
            })?;

            let validated_index = entries.len();
            let previous = entries.insert(
                normalized.to_owned(),
                ZipEntry {
                    archive_index,
                    validated_index,
                    size: entry.size(),
                },
            );
            if previous.is_some() {
                return Err(StorageError::Other(format!(
                    "duplicate ZIP entry name '{raw_name}'"
                )));
            }
        }

        let validated = (0..entries.len()).map(|_| AtomicBool::new(false)).collect();
        Ok(Self {
            archive: Mutex::new(archive),
            entries,
            validated,
        })
    }

    /// Reads an entire entry in a single pass, letting [`zip::read::ZipFile`] verify CRC-32 on EOF.
    fn read_full_and_validate(&self, key: &str, entry: ZipEntry) -> Result<Vec<u8>, StorageError> {
        let len = usize::try_from(entry.size)
            .map_err(|_| StorageError::Other("ZIP entry exceeds addressable memory".to_owned()))?;
        let mut guard = self
            .archive
            .lock()
            .map_err(|_| StorageError::Other("ZIP store archive mutex poisoned".to_owned()))?;
        let mut zf = guard.by_index(entry.archive_index).map_err(|err| {
            StorageError::Other(format!("failed to open ZIP entry '{key}': {err}"))
        })?;
        let mut bytes = Vec::with_capacity(len);
        zf.read_to_end(&mut bytes).map_err(|err| {
            StorageError::Other(format!("ZIP entry '{key}' failed CRC-32 validation: {err}"))
        })?;
        if let Some(flag) = self.validated.get(entry.validated_index) {
            flag.store(true, Ordering::Release);
        }
        Ok(bytes)
    }

    /// Streams the payload of `entry` in bounded chunks so [`zip::read::ZipFile`] verifies CRC-32
    /// without buffering the entire entry in memory.
    fn validate_entry_crc(&self, key: &str, entry: ZipEntry) -> Result<(), StorageError> {
        let mut guard = self
            .archive
            .lock()
            .map_err(|_| StorageError::Other("ZIP store archive mutex poisoned".to_owned()))?;
        if self
            .validated
            .get(entry.validated_index)
            .is_some_and(|flag| flag.load(Ordering::Acquire))
        {
            return Ok(());
        }
        let mut zf = guard.by_index(entry.archive_index).map_err(|err| {
            StorageError::Other(format!("failed to open ZIP entry '{key}': {err}"))
        })?;
        let mut buf = [0_u8; CRC_BUF_LEN];
        loop {
            let n = zf.read(&mut buf).map_err(|err| {
                StorageError::Other(format!("ZIP entry '{key}' failed CRC-32 validation: {err}"))
            })?;
            if n == 0 {
                break;
            }
        }
        if let Some(flag) = self.validated.get(entry.validated_index) {
            flag.store(true, Ordering::Release);
        }
        Ok(())
    }

    /// Reads the bytes of `byte_range` within `entry` directly from the archive file.
    fn read_entry_range(
        &self,
        entry: ZipEntry,
        byte_range: ByteRange,
    ) -> Result<Vec<u8>, StorageError> {
        let (start, end) = match byte_range {
            ByteRange::FromStart(offset, length) => (
                Some(offset),
                length.map_or(Some(entry.size), |len| offset.checked_add(len)),
            ),
            ByteRange::Suffix(length) => (entry.size.checked_sub(length), Some(entry.size)),
        };
        let (Some(start), Some(end)) = (start, end) else {
            return Err(StorageError::Other(format!(
                "byte range {byte_range:?} out of bounds for ZIP entry of size {}",
                entry.size
            )));
        };
        if start > end || end > entry.size {
            return Err(StorageError::Other(format!(
                "byte range {byte_range:?} out of bounds for ZIP entry of size {}",
                entry.size
            )));
        }
        let len = usize::try_from(end.saturating_sub(start))
            .map_err(|_| StorageError::Other("ZIP entry exceeds addressable memory".to_owned()))?;
        let mut guard = self
            .archive
            .lock()
            .map_err(|_| StorageError::Other("ZIP store archive mutex poisoned".to_owned()))?;
        let mut zf = guard
            .by_index_seek(entry.archive_index)
            .map_err(|err| StorageError::Other(err.to_string()))?;
        zf.seek(SeekFrom::Start(start))
            .map_err(|err| StorageError::Other(err.to_string()))?;
        let mut buf = vec![0_u8; len];
        zf.read_exact(&mut buf)
            .map_err(|err| StorageError::Other(err.to_string()))?;
        Ok(buf)
    }

    /// Iterates entries whose key starts with `prefix`, visiting only the matching key range.
    fn entries_with_prefix<'a>(
        &'a self,
        prefix: &'a str,
    ) -> impl Iterator<Item = (&'a String, &'a ZipEntry)> + 'a {
        self.entries
            .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
            .take_while(move |(k, _)| k.starts_with(prefix))
    }
}

/// Returns whether `byte_range` covers the entire payload of an entry of length `entry_size`.
const fn is_full_entry_range(byte_range: ByteRange, entry_size: u64) -> bool {
    match byte_range {
        ByteRange::FromStart(0, None) => true,
        ByteRange::FromStart(0, Some(len)) | ByteRange::Suffix(len) => len == entry_size,
        ByteRange::FromStart(_, _) => false,
    }
}

impl ReadableStorageTraits for ZipZarrStore {
    fn get_partial_many<'a>(
        &'a self,
        key: &StoreKey,
        byte_ranges: ByteRangeIterator<'a>,
    ) -> Result<MaybeBytesIterator<'a>, StorageError> {
        let Some(&entry) = self.entries.get(key.as_str()) else {
            return Ok(None);
        };
        let ranges: Vec<ByteRange> = byte_ranges.collect();
        let already_validated = self
            .validated
            .get(entry.validated_index)
            .is_some_and(|flag| flag.load(Ordering::Acquire));
        if !already_validated {
            if let [single_range] = ranges.as_slice()
                && is_full_entry_range(*single_range, entry.size)
            {
                let bytes = self.read_full_and_validate(key.as_str(), entry)?;
                return Ok(Some(Box::new(std::iter::once(Ok(bytes.into())))));
            }
            self.validate_entry_crc(key.as_str(), entry)?;
        }
        let extracted = ranges
            .into_iter()
            .map(|range| self.read_entry_range(entry, range))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Box::new(
            extracted.into_iter().map(|bytes| Ok(bytes.into())),
        )))
    }

    fn size_key(&self, key: &StoreKey) -> Result<Option<u64>, StorageError> {
        Ok(self.entries.get(key.as_str()).map(|entry| entry.size))
    }

    fn supports_get_partial(&self) -> bool {
        true
    }
}

impl ListableStorageTraits for ZipZarrStore {
    fn list(&self) -> Result<StoreKeys, StorageError> {
        self.entries
            .keys()
            .map(|k| StoreKey::new(k).map_err(StorageError::from))
            .collect()
    }

    fn list_prefix(&self, prefix: &StorePrefix) -> Result<StoreKeys, StorageError> {
        self.entries_with_prefix(prefix.as_str())
            .map(|(k, _)| StoreKey::new(k).map_err(StorageError::from))
            .collect()
    }

    fn list_dir(&self, prefix: &StorePrefix) -> Result<StoreKeysPrefixes, StorageError> {
        let prefix_str = prefix.as_str();
        let mut keys = Vec::new();
        let mut prefix_set = BTreeSet::new();

        for (key, _) in self.entries_with_prefix(prefix_str) {
            let Some(rest) = key.strip_prefix(prefix_str) else {
                continue;
            };
            if let Some((dir, _)) = rest.split_once('/') {
                prefix_set.insert(format!("{prefix_str}{dir}/"));
            } else {
                keys.push(StoreKey::new(key).map_err(StorageError::from)?);
            }
        }

        let prefixes: StorePrefixes = prefix_set
            .into_iter()
            .map(|p| StorePrefix::new(p).map_err(StorageError::from))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(StoreKeysPrefixes::new(keys, prefixes))
    }

    fn size_prefix(&self, prefix: &StorePrefix) -> Result<u64, StorageError> {
        Ok(self
            .entries_with_prefix(prefix.as_str())
            .fold(0_u64, |acc, (_, entry)| acc.saturating_add(entry.size)))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use zarrs::storage::WritableStorageTraits;
    use zarrs::storage::store::MemoryStore;

    #[test]
    fn round_trips_zarr_keys_and_partial_reads() {
        let store = MemoryStore::new();
        store
            .set(
                &StoreKey::new("zarr.json").unwrap(),
                b"{\"zarr_format\":3}".to_vec().into(),
            )
            .unwrap();
        let payload: Vec<u8> = (0_usize..200_000)
            .map(|i| u8::try_from(i % 251).unwrap())
            .collect();
        let chunk_key = StoreKey::new("components/mass/b/position/c/0").unwrap();
        store.set(&chunk_key, payload.clone().into()).unwrap();

        let zip_path =
            std::env::temp_dir().join(format!("hrafnix_zip_roundtrip_{}.hxrc", std::process::id()));
        write_store_to_zip(&store, &zip_path).unwrap();

        let zip_store = ZipZarrStore::open(&zip_path).unwrap();
        assert_eq!(zip_store.list().unwrap().len(), 2);
        assert_eq!(
            zip_store
                .get(&StoreKey::new("zarr.json").unwrap())
                .unwrap()
                .unwrap()
                .as_ref(),
            b"{\"zarr_format\":3}"
        );
        let slice = zip_store
            .get_partial(&chunk_key, ByteRange::FromStart(150_000, Some(32)))
            .unwrap()
            .unwrap();
        assert_eq!(slice.as_ref(), &payload[150_000..150_032]);

        drop(std::fs::remove_file(&zip_path));
    }

    #[test]
    fn get_rejects_payload_with_bad_crc() {
        let store = MemoryStore::new();
        store
            .set(&StoreKey::new("c/0").unwrap(), b"payload!".to_vec().into())
            .unwrap();
        let zip_path =
            std::env::temp_dir().join(format!("hrafnix_zip_bad_crc_{}.hxrc", std::process::id()));
        write_store_to_zip(&store, &zip_path).unwrap();

        let mut bytes = std::fs::read(&zip_path).unwrap();
        let pos = bytes.windows(8).position(|w| w == b"payload!").unwrap();
        bytes[pos] = b'P';
        std::fs::write(&zip_path, &bytes).unwrap();

        let zip_store = ZipZarrStore::open(&zip_path).unwrap();
        let key = StoreKey::new("c/0").unwrap();
        assert!(
            zip_store
                .get_partial(&key, ByteRange::FromStart(1, Some(2)))
                .is_err()
        );
        assert!(zip_store.get(&key).is_err());

        drop(std::fs::remove_file(&zip_path));
    }

    #[test]
    fn write_store_to_zip_does_not_leave_corrupt_file_on_error() {
        let dir =
            std::env::temp_dir().join(format!("hrafnix_zip_atomic_err_{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("out.hxrc");

        let store = MemoryStore::new();
        let long_name = "a".repeat(70_000);
        store
            .set(&StoreKey::new(&long_name).unwrap(), b"x".to_vec().into())
            .unwrap();

        let err = write_store_to_zip(&store, &zip_path).unwrap_err();
        assert!(err.contains("too long"));
        assert!(!zip_path.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);

        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn interrupted_zip_write_preserves_destination_and_removes_temporary_archive() {
        let dir =
            std::env::temp_dir().join(format!("hrafnix_zip_interrupted_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("out.hxrc");
        std::fs::write(&zip_path, b"existing archive").unwrap();
        let store = MemoryStore::new();
        for key in ["time/c/0", "time/c/1"] {
            store
                .set(&StoreKey::new(key).unwrap(), b"chunk".to_vec().into())
                .unwrap();
        }

        for interrupt_at in [3, 4] {
            let checks = std::cell::Cell::new(0_u32);
            let published = write_store_to_zip_unless_interrupted(&store, &zip_path, true, || {
                checks.set(checks.get().saturating_add(1));
                checks.get() >= interrupt_at
            })
            .unwrap();
            assert!(!published);
            assert_eq!(std::fs::read(&zip_path).unwrap(), b"existing archive");
            assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        }
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn first_zip_publication_preserves_a_destination_created_during_finalization() {
        let dir = std::env::temp_dir().join(format!(
            "hrafnix_zip_publication_collision_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("out.hxrc");
        let store = MemoryStore::new();
        store
            .set(
                &StoreKey::new("time/c/0").unwrap(),
                b"chunk".to_vec().into(),
            )
            .unwrap();

        let checks = std::cell::Cell::new(0_u32);
        let err = write_store_to_zip_unless_interrupted(&store, &zip_path, false, || {
            checks.set(checks.get().saturating_add(1));
            if checks.get() == 3 {
                std::fs::write(&zip_path, b"concurrent result").unwrap();
            }
            false
        })
        .unwrap_err();
        assert!(err.contains("failed to publish"));
        assert_eq!(std::fs::read(&zip_path).unwrap(), b"concurrent result");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn archive_publication_probe_does_not_leave_probe_files_behind() {
        let dir = std::env::temp_dir().join(format!(
            "hrafnix_zip_publication_probe_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        check_archive_publication(&dir).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);

        let destination = dir.join("archive-probe-published");
        std::fs::write(&destination, b"existing file").unwrap();
        assert_eq!(
            check_archive_publication(&dir).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read(&destination).unwrap(), b"existing file");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn create_temp_zip_file_skips_existing_files_and_symlinks() {
        let dir =
            std::env::temp_dir().join(format!("hrafnix_zip_temp_exclusive_{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();

        let zip_path = dir.join("out.hxrc");
        let existing = temp_zip_path_with_seq(&zip_path, 0);
        std::fs::write(&existing, b"keep-existing").unwrap();

        let sentinel = dir.join("sentinel.txt");
        std::fs::write(&sentinel, b"do-not-overwrite").unwrap();
        let collision_1 = temp_zip_path_with_seq(&zip_path, 1);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&sentinel, &collision_1).unwrap();
        #[cfg(not(unix))]
        std::fs::write(&collision_1, b"keep-second").unwrap();

        let counter = AtomicU64::new(0);
        let (created_path, file) = create_temp_zip_file_with_counter(&zip_path, &counter).unwrap();
        drop(file);

        assert_eq!(created_path, temp_zip_path_with_seq(&zip_path, 2));
        assert_eq!(std::fs::read(&existing).unwrap(), b"keep-existing");
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"do-not-overwrite");
        assert!(collision_1.symlink_metadata().is_ok());

        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn temp_zip_path_stays_bounded_for_max_length_destination_name() {
        let long_name = format!("{}.hxrc", "a".repeat(250));
        let zip_path = PathBuf::from("/tmp").join(long_name);
        let temp_path = temp_zip_path_with_seq(&zip_path, 42);
        let temp_name = temp_path.file_name().unwrap().to_str().unwrap();
        assert!(temp_name.len() < 64);
    }

    #[test]
    fn open_rejects_invalid_zarr_key_in_zip() {
        let zip_path = std::env::temp_dir().join(format!(
            "hrafnix_zip_invalid_key_{}.hxrc",
            std::process::id()
        ));
        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            writer.start_file("a///b", options).unwrap();
            writer.write_all(b"data").unwrap();
            writer.finish().unwrap();
        }

        let err = ZipZarrStore::open(&zip_path).unwrap_err();
        assert!(err.to_string().contains("invalid Zarr key"));

        drop(std::fs::remove_file(&zip_path));
    }

    #[test]
    fn zip64_archive_round_trips_more_than_65535_entries() {
        let store = MemoryStore::new();
        for i in 0_u32..70_000 {
            let key = StoreKey::new(format!("c/{i}")).unwrap();
            store.set(&key, Vec::new().into()).unwrap();
        }
        let zip_path = std::env::temp_dir().join(format!(
            "hrafnix_zip_zip64_many_{}.hxrc",
            std::process::id()
        ));
        write_store_to_zip(&store, &zip_path).unwrap();

        let zip_store = ZipZarrStore::open(&zip_path).unwrap();
        assert_eq!(zip_store.list().unwrap().len(), 70_000);
        assert_eq!(
            zip_store
                .get(&StoreKey::new("c/69999").unwrap())
                .unwrap()
                .unwrap()
                .as_ref(),
            b""
        );

        drop(std::fs::remove_file(&zip_path));
    }

    #[test]
    fn write_store_to_zip_matches_independent_python_zipfile_reader() {
        let store = MemoryStore::new();
        store
            .set(
                &StoreKey::new("zarr.json").unwrap(),
                b"{\"zarr_format\":3}".to_vec().into(),
            )
            .unwrap();
        store
            .set(
                &StoreKey::new("components/mass/b/position/c/0").unwrap(),
                b"chunk-payload-bytes".to_vec().into(),
            )
            .unwrap();
        let zip_path =
            std::env::temp_dir().join(format!("hrafnix_zip_interop_{}.hxrc", std::process::id()));
        write_store_to_zip(&store, &zip_path).unwrap();

        let script = r#"
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "r") as zf:
    assert zf.testzip() is None
    assert sorted(zf.namelist()) == ["components/mass/b/position/c/0", "zarr.json"]
    for info in zf.infolist():
        assert info.compress_type == zipfile.ZIP_STORED
    assert zf.read("zarr.json") == b'{"zarr_format":3}'
    assert zf.read("components/mass/b/position/c/0") == b"chunk-payload-bytes"
"#;
        let python = ["python3", "python"].into_iter().find(|cmd| {
            std::process::Command::new(cmd)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success())
        });
        if let Some(py) = python {
            let output = std::process::Command::new(py)
                .arg("-c")
                .arg(script)
                .arg(&zip_path)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "python zipfile validation failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        drop(std::fs::remove_file(&zip_path));
    }
}
