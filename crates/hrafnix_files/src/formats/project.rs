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
use crate::common::error::{toml_error, toml_serialization_error};
use crate::common::file::{
    FileVersion, WriteFailure, ensure_absolute_path, read_versioned_string, write_string_to_file,
};
use crate::data::project::ProjectFile;
use crate::scheme::reader::project::ProjectReader;
use crate::scheme::writer::package::ProjectWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_manifest_file;
use hrafnix_message::message::Message;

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
    read_versioned_project(root).map(|(file, _)| file)
}

/// Reads a project manifest with the version of the bytes it was parsed from.
pub(crate) fn read_versioned_project(
    root: &Utf8Path,
) -> Result<(ProjectFile, FileVersion), Message> {
    ensure_absolute_path(root)?;
    let path = get_manifest_file(root);
    let (contents, version) = read_versioned_string(&path)?;
    let reader: RootObject<ProjectReader> =
        toml::from_str(&contents).map_err(|error| toml_error(&path, &error))?;
    Ok((reader.document.try_into()?, version))
}

/// Atomically writes a project manifest to `<root>/hrafnix.toml` as pretty-printed TOML
/// in the current version.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, serialization fails, or
/// atomic file replacement fails.
pub fn write_project_file(project_file: &ProjectFile, root: &Utf8Path) -> Result<(), Message> {
    write_project(project_file, root)
        .map(|_| ())
        .map_err(|failure| *failure.error)
}

/// Writes a borrowed project manifest as [`write_project_file`] does, reporting
/// whether the destination was replaced on failure.
pub(crate) fn write_project(
    project_file: &ProjectFile,
    root: &Utf8Path,
) -> Result<FileVersion, WriteFailure<Box<Message>>> {
    ensure_absolute_path(root)?;
    let path = get_manifest_file(root);
    let writer = ProjectWriter::from(project_file);
    let contents =
        toml::to_string_pretty(&writer).map_err(|error| toml_serialization_error(&path, &error))?;
    write_string_to_file(&contents, &path)
}
