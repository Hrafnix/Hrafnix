//! Project manifest (`hrafnix.toml`) reading and writing.
//!
//! Project manifests require a top-level `file-version = "1"` string and a
//! `[package]` table with required string `name` and `version` fields. Unknown
//! fields, duplicate keys, and unsupported or non-string file versions are
//! rejected. Package versions such as `"3.2.1"` are parsed into
//! [`hrafnix_domain::project::PackageVersion`], with unsigned 16-bit major, minor, and patch
//! components via [`str::parse`]. Exactly three decimal components are required; leading zeros,
//! prerelease suffixes, and build metadata are rejected. Writers emit
//! `major.minor.patch` strings. Package metadata is stored in
//! [`crate::data::project::ProjectPackage`], accessed through
//! [`crate::data::project::ProjectFile::package`].
//! Names are validated as [`hrafnix_keys::ProjectKey`] identifiers: an unscoped
//! name or `@scope/name`, with each segment having 1-64 characters, starting with
//! a lowercase ASCII letter, and containing only lowercase ASCII letters,
//! digits, underscores, and hyphens. Reserved device names are rejected on all
//! platforms. Valid names are preserved unchanged and serialized as plain strings.
//!
//! An optional top-level `[dependencies]` table maps validated project names to
//! exact package version strings, for example `"@scope/sensors" = "1.2.3"`.
//! Dependencies use the same name and version validation as `[package]` and are
//! available through [`crate::data::project::ProjectFile::dependencies`] in key order.
//! Readers drop self-dependencies after validation; writers omit them from the output.
//! Omitted and empty tables both mean no dependencies; writers omit empty tables.
//! Version ranges, local paths, and Git sources are not supported. Dependency
//! declarations are stored without downloading or resolving packages.
//!
//! Writers atomically replace the destination with pretty-printed TOML.

use crate::common::deserialize::RootObject;
use crate::common::error::{file_io_error, toml_error, toml_serialization_error};
use crate::common::file::{
    WriteFailure, ensure_absolute_path, read_file_to_string, regular_file_exists,
    write_new_string_to_file, write_string_to_file,
};
use crate::data::project::ProjectFile;
use crate::scheme::reader::project::ProjectReader;
use crate::scheme::writer::package::ProjectWriter;
use camino::Utf8Path;
use hrafnix_common::paths::{get_components_dir, get_data_dir, get_manifest_file, get_models_dir};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use std::fs;

/// Checks that `root` is an absolute project root path.
///
/// # Errors
///
/// Returns a localized error if `root` is relative.
pub fn validate_root_path(root: &Utf8Path) -> Result<(), Message> {
    ensure_absolute_path(root)
}

/// Checks whether `<root>/hrafnix.toml` is a regular file on disk.
///
/// Does not consult the cache or read file contents. Returns `Ok(false)` if missing.
///
/// # Errors
///
/// Returns a localized error for an invalid root, a non-file entry, or an I/O error
/// while checking the path.
pub fn project_file_exists(root: &Utf8Path) -> Result<bool, Message> {
    validate_root_path(root)?;
    regular_file_exists(&get_manifest_file(root))
}

/// Creates a new Hrafnix project directory layout at an absolute `root` path and
/// writes `<root>/hrafnix.toml`.
///
/// Creates `<root>` (with any missing ancestors), `models/`, `components/`, and
/// `data/`, reusing directories that already exist, then exclusively creates the
/// manifest. Never overwrites an existing `hrafnix.toml`. Directories are not removed
/// on failure, so concurrent initializers cannot delete each other's layout; empty
/// leftovers are harmless and a retry reuses them.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `<root>/hrafnix.toml` already
/// exists or is not a regular file, any directory cannot be created, serialization
/// fails, or the manifest cannot be exclusively created. A
/// `files_io_replaced_sync_failed` error means the manifest was created but syncing
/// its parent directory failed.
pub fn initialize_project(project_file: &ProjectFile, root: &Utf8Path) -> Result<(), Message> {
    let manifest_path = get_manifest_file(root);
    if project_file_exists(root)? {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "files_io_already_exists",
        )
        .with_param("path", manifest_path.as_str())
        .build());
    }

    for directory in [
        root.to_path_buf(),
        get_models_dir(root),
        get_components_dir(root),
        get_data_dir(root),
    ] {
        fs::create_dir_all(&directory).map_err(|error| file_io_error(&directory, &error))?;
    }

    let writer = ProjectWriter::from(project_file);
    let contents = toml::to_string_pretty(&writer)
        .map_err(|error| toml_serialization_error(&manifest_path, &error))?;
    write_new_string_to_file(&contents, &manifest_path)
}

/// Reads a project manifest (`<root>/hrafnix.toml`) from an absolute project root.
///
/// Drops self-dependencies after validating dependency names and versions.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, the file cannot be read,
/// exceeds the size limit, contains invalid UTF-8, does not match a supported
/// project TOML format, or contains an invalid package or dependency name or version.
pub fn read_project_file(root: &Utf8Path) -> Result<ProjectFile, Message> {
    validate_root_path(root)?;
    let path = get_manifest_file(root);
    let contents = read_file_to_string(&path)?;
    let reader: RootObject<ProjectReader> =
        toml::from_str(&contents).map_err(|error| toml_error(&path, &error))?;
    reader.document.try_into()
}

/// Atomically writes a project manifest to `<root>/hrafnix.toml` as pretty-printed TOML
/// in the current version.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, serialization fails, or
/// atomic file replacement fails.
pub fn write_project_file(project_file: &ProjectFile, root: &Utf8Path) -> Result<(), Message> {
    write_project(project_file, root).map_err(|failure| failure.error)
}

/// Writes a borrowed project manifest as [`write_project_file`] does, reporting
/// whether the destination was replaced on failure.
pub(crate) fn write_project(
    project_file: &ProjectFile,
    root: &Utf8Path,
) -> Result<(), WriteFailure<Message>> {
    validate_root_path(root)?;
    let path = get_manifest_file(root);
    let writer = ProjectWriter::from(project_file);
    let contents =
        toml::to_string_pretty(&writer).map_err(|error| toml_serialization_error(&path, &error))?;
    write_string_to_file(&contents, &path)
}
