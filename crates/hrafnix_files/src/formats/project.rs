use crate::common::deserialize::RootObject;
use crate::common::error::{toml_error, toml_serialization_error};
use crate::common::file::{read_file_to_string, write_string_to_file, write_string_to_new_file};
use crate::data::project::ProjectFile;
use crate::scheme::reader::project::ProjectReader;
use crate::scheme::writer::package::ProjectWriter;
use camino::Utf8Path;
use hrafnix_message::message::Message;

/// Reads a project manifest such as `hrafnix.toml` from disk.
///
/// Drops self-dependencies after validating dependency names and versions.
///
/// # Errors
///
/// Returns a localized error if the file cannot be read, exceeds the size limit,
/// contains invalid UTF-8, does not match a supported project TOML format, or
/// contains an invalid package or dependency name or version.
pub fn read_project_file(path: &Utf8Path) -> Result<ProjectFile, Message> {
    let contents = read_file_to_string(path)?;
    let reader: RootObject<ProjectReader> =
        toml::from_str(&contents).map_err(|error| toml_error(path, &error))?;
    reader.document.try_into()
}

/// Atomically writes a project manifest as pretty-printed TOML in the current version.
///
/// # Errors
///
/// Returns a localized error if serialization or atomic file replacement fails.
pub fn write_project_file(project_file: ProjectFile, path: &Utf8Path) -> Result<(), Message> {
    let writer = ProjectWriter::from(project_file);
    let contents =
        toml::to_string_pretty(&writer).map_err(|error| toml_serialization_error(path, &error))?;
    write_string_to_file(&contents, path)
}

/// Atomically creates a project manifest without replacing an existing path.
///
/// # Errors
///
/// Returns a localized error if serialization or exclusive file creation fails.
pub fn create_project_file(project_file: ProjectFile, path: &Utf8Path) -> Result<(), Message> {
    let writer = ProjectWriter::from(project_file);
    let contents =
        toml::to_string_pretty(&writer).map_err(|error| toml_serialization_error(path, &error))?;
    write_string_to_new_file(&contents, path)
}
