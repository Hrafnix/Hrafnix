//! Shared project path resolution and discovery helpers for CLI subcommands.

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_common::paths::{get_batch_dir, get_models_dir, get_tests_dir};
use hrafnix_message::{
    message::{Message, MessageBuilder, MessageCategory, MessageLevel},
    message_collector::MessageCollector,
};
use std::env;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

/// Resolves an optional user-supplied project path to an absolute UTF-8 path.
///
/// Defaults to the current working directory when `path` is `None`.
///
/// # Errors
///
/// Returns a localized error if the current working directory cannot be
/// determined or if the resolved path is not valid UTF-8.
pub fn resolve_project_root(path: Option<&Path>) -> Result<Utf8PathBuf, Message> {
    let absolute = match path {
        Some(path) if path.is_absolute() => path.to_path_buf(),
        Some(path) => env::current_dir()
            .map_err(|_| current_dir_error())?
            .join(path),
        None => env::current_dir().map_err(|_| current_dir_error())?,
    };
    Utf8PathBuf::from_path_buf(absolute).map_err(|non_utf8| invalid_utf8_path_error(&non_utf8))
}

/// Discovers `.hxm` model files directly under `<root>/models`, sorted by path.
///
/// A missing `models/` directory is treated as having no models. Directory or entry
/// I/O errors and non-UTF-8 `.hxm` paths are recorded in `diagnostics`.
pub fn discover_model_files(
    root: &Utf8Path,
    diagnostics: &mut MessageCollector,
) -> Vec<Utf8PathBuf> {
    let models_dir = get_models_dir(root);
    let entries = match fs::read_dir(&models_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            diagnostics.push(io_error(models_dir.as_str(), &error));
            return Vec::new();
        }
    };

    let mut files = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                diagnostics.push(io_error(models_dir.as_str(), &error));
                continue;
            }
        };
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "hxm") {
            continue;
        }
        match fs::metadata(&path) {
            Ok(metadata) if !metadata.is_file() => continue,
            Ok(_) => {}
            Err(error) => {
                diagnostics.push(io_error(&path.to_string_lossy(), &error));
                continue;
            }
        }
        match Utf8PathBuf::from_path_buf(path) {
            Ok(utf8_path) => files.push(utf8_path),
            Err(non_utf8) => diagnostics.push(invalid_utf8_path_error(&non_utf8)),
        }
    }

    files.sort();
    files
}

/// Discovers `.toml` files directly under `dir`, sorted by path.
fn discover_toml_files(dir: &Utf8Path, diagnostics: &mut MessageCollector) -> Vec<Utf8PathBuf> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            diagnostics.push(io_error(dir.as_str(), &error));
            return Vec::new();
        }
    };

    let mut files = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                diagnostics.push(io_error(dir.as_str(), &error));
                continue;
            }
        };
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "toml") {
            continue;
        }
        match fs::metadata(&path) {
            Ok(metadata) if !metadata.is_file() => continue,
            Ok(_) => {}
            Err(error) => {
                diagnostics.push(io_error(&path.to_string_lossy(), &error));
                continue;
            }
        }
        match Utf8PathBuf::from_path_buf(path) {
            Ok(utf8_path) => files.push(utf8_path),
            Err(non_utf8) => diagnostics.push(invalid_utf8_path_error(&non_utf8)),
        }
    }

    files.sort();
    files
}

/// Discovers `.toml` test specification files directly under `<root>/tests`, sorted by path.
///
/// A missing `tests/` directory is treated as having no tests. Directory or entry
/// I/O errors and non-UTF-8 `.toml` paths are recorded in `diagnostics`.
pub fn discover_test_files(
    root: &Utf8Path,
    diagnostics: &mut MessageCollector,
) -> Vec<Utf8PathBuf> {
    discover_toml_files(&get_tests_dir(root), diagnostics)
}

/// Discovers `.toml` batch specification files directly under `<root>/batch`, sorted by path.
///
/// A missing `batch/` directory is treated as having no batch files. Directory or entry
/// I/O errors and non-UTF-8 `.toml` paths are recorded in `diagnostics`.
pub fn discover_batch_files(
    root: &Utf8Path,
    diagnostics: &mut MessageCollector,
) -> Vec<Utf8PathBuf> {
    discover_toml_files(&get_batch_dir(root), diagnostics)
}

/// Builds a diagnostic for a path that cannot be represented as UTF-8.
fn invalid_utf8_path_error(path: &Path) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "hrafnix_error_invalid_utf8_path",
    )
    .with_param("path", path.to_string_lossy().into_owned())
    .build()
}

/// Maps an I/O error on `path` to a localized file diagnostic.
pub(crate) fn io_error(path: &str, error: &io::Error) -> Message {
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "Only common filesystem error kinds are mapped individually; remaining variants use the generic I/O diagnostic."
    )]
    let key = match error.kind() {
        ErrorKind::NotFound => "files_io_not_found",
        ErrorKind::PermissionDenied => "files_io_permission_denied",
        ErrorKind::NotADirectory => "files_io_not_a_directory",
        ErrorKind::IsADirectory => "files_io_not_a_file",
        ErrorKind::InvalidFilename => "files_io_invalid_filename",
        _ => "files_io_error",
    };
    MessageBuilder::new(MessageLevel::Error, MessageCategory::File, key)
        .with_param("path", path.to_owned())
        .with_extra_detail(Some(error.to_string().into()))
        .build()
}

/// Builds a diagnostic for failing to determine the current working directory.
fn current_dir_error() -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "hrafnix_error_current_dir",
    )
    .build()
}
