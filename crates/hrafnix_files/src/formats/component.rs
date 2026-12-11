use crate::common::deserialize::RootObject;
use crate::common::error::{json_error, json_serialization_error};
use crate::common::file::{
    COMPONENT_EXTENSION, WriteFailure, create_string_to_file, ensure_absolute_path,
    ensure_file_name, read_file_to_string, regular_file_exists, write_string_to_file,
};
use crate::common::validate::{ValidationScope, validate_component_file};
use crate::common::version::ensure_version_supported;
use crate::data::component::ComponentFile;
use crate::scheme::reader::component::ComponentReader;
use crate::scheme::writer::component::ComponentWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_components_dir;
use hrafnix_domain::project::ProjectPackage;
use hrafnix_domain::source::ComponentSource;
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use std::collections::HashMap;

/// Checks that the name identifies a single local `.hxc` file.
///
/// # Errors
///
/// Returns a localized error for an invalid filename.
pub fn validate_file_name(file_name: &Utf8Path) -> Result<(), Message> {
    ensure_file_name(file_name, COMPONENT_EXTENSION)
}

/// Checks whether `<root>/components/<file_name>` is a regular file on disk.
///
/// Does not consult the cache or read file contents. Returns `Ok(false)` if missing.
///
/// # Errors
///
/// Returns a localized error for an invalid root or filename, a non-file entry,
/// or an I/O error while checking the path.
pub fn component_file_exists(root: &Utf8Path, file_name: &Utf8Path) -> Result<bool, Message> {
    ensure_absolute_path(root)?;
    ensure_file_name(file_name, COMPONENT_EXTENSION)?;
    regular_file_exists(&get_components_dir(root).join(file_name))
}

/// Rejects components whose source is not a local file at `<file_name>`,
/// since reading the written file back would produce a different source and hashes.
///
/// External package components are read-only and cannot be written.
fn ensure_source_matches_destination(
    component_file: &ComponentFile,
    file_name: &Utf8Path,
    path: &Utf8Path,
) -> Result<(), Message> {
    let matches = match component_file.source() {
        ComponentSource::File { path: source_path } => source_path.as_str() == file_name.as_str(),
        ComponentSource::ExternalFile { .. } | ComponentSource::Builtin { .. } => false,
    };
    if matches {
        return Ok(());
    }
    Err(Message::new_with_params(
        MessageLevel::Error,
        MessageCategory::File,
        "files_component_source_mismatch".into(),
        HashMap::from([
            ("path".into(), path.as_str().into()),
            ("expected".into(), file_name.as_str().into()),
        ]),
        None,
    ))
}

/// Reads a component file from `<root>/components/<file_name>` using an absolute
/// project/package root, a `snake_case` `.hxc` file name directly within `components/`
/// (see the [module documentation](super)), and optional package provenance.
///
/// Stores `<file_name>` in [`ComponentFile::source`].
/// Returns the loaded component without running semantic or canvas validation.
/// Call [`ComponentFile::validate`] explicitly to collect those diagnostics.
/// Writing still rejects files with validation errors, except unsatisfied
/// required-port connections.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, the file
/// cannot be read, exceeds the size limit, contains invalid UTF-8, does not match a
/// supported component JSON format, has invalid identifiers or instance parameter
/// values that do not match their embedded definitions, or has a saved child
/// instance requiring a newer Hrafnix than this build. Also rejects derived
/// required-port expansion exceeding 1,000,000 total candidate port entries.
pub fn read_component_file(
    root: &Utf8Path,
    file_name: &Utf8Path,
    package_information: Option<&ProjectPackage>,
) -> Result<ComponentFile, Message> {
    ensure_absolute_path(root)?;
    ensure_file_name(file_name, COMPONENT_EXTENSION)?;
    let path = get_components_dir(root).join(file_name);
    let component_string = read_file_to_string(&path)?;

    let component_deserialized: RootObject<ComponentReader> =
        serde_json::from_str(&component_string).map_err(|error| json_error(&path, error))?;
    let source = match package_information {
        Some(package) => ComponentSource::ExternalFile {
            package: package.clone(),
            path: file_name.to_owned(),
        },
        None => ComponentSource::File {
            path: file_name.to_owned(),
        },
    };
    let component = component_deserialized
        .document
        .try_into_component_file(source)?;
    ensure_version_supported(&path, component.metadata().minimum_version())?;
    Ok(component)
}

/// Writes a component file to `<root>/components/<file_name>` as pretty-printed JSON
/// without a final newline.
///
/// Requires a `snake_case` `.hxc` file name directly within `components/`.
/// The component's source must be a local [`ComponentSource::File`] with path
/// `<file_name>`, matching the source a later local read of the destination would
/// produce. External package components cannot be written.
///
/// # Errors
///
/// Returns localized errors if `root` is relative, `file_name` is invalid, the
/// source does not match the destination, document object or port identifiers are
/// duplicated, component dimensions (must be at least 10x10), component source
/// paths or interface port references are invalid, connection endpoints
/// are missing or have incompatible types, any declared port is a multiport or
/// has an unknown type, saved required-port groups are invalid,
/// canvas elements overlap, serialization fails, or atomic file replacement fails.
/// Canvas overlaps produce one error with the total pair count in [`Message::occurrence_count`]
/// and the first overlapping pair as translation parameters.
pub fn write_component_file(
    component_file: &ComponentFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), MessageCollector> {
    write_component(component_file, root, file_name).map_err(|failure| failure.error)
}

/// Creates a new component file, refusing to replace any existing destination.
pub(crate) fn create_component(
    component_file: &ComponentFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), WriteFailure<MessageCollector>> {
    write_component_mode(component_file, root, file_name, true)
}

/// Writes a borrowed component file as [`write_component_file`] does, reporting
/// whether the destination was replaced on failure.
pub(crate) fn write_component(
    component_file: &ComponentFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), WriteFailure<MessageCollector>> {
    write_component_mode(component_file, root, file_name, false)
}

/// Serializes a validated component using atomic replace or exclusive-create semantics.
fn write_component_mode(
    component_file: &ComponentFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
    create: bool,
) -> Result<(), WriteFailure<MessageCollector>> {
    ensure_absolute_path(root).map_err(MessageCollector::from)?;
    ensure_file_name(file_name, COMPONENT_EXTENSION).map_err(MessageCollector::from)?;
    let path = get_components_dir(root).join(file_name);
    ensure_source_matches_destination(component_file, file_name, &path)
        .map_err(MessageCollector::from)?;
    validate_component_file(component_file, ValidationScope::Write)?;
    let component_writer = ComponentWriter::from(component_file);

    let component_serialized: String = serde_json::to_string_pretty(&component_writer)
        .map_err(|error| MessageCollector::from(json_serialization_error(&path, error)))?;
    let write = if create {
        create_string_to_file
    } else {
        write_string_to_file
    };
    write(component_serialized.as_str(), &path)
        .map_err(|failure| failure.map(MessageCollector::from))
}
