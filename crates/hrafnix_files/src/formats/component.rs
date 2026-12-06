use crate::common::deserialize::RootObject;
use crate::common::error::{json_error, json_serialization_error};
use crate::common::file::{
    ensure_absolute_path, ensure_file_name, read_file_to_string, write_string_to_file,
};
use crate::data::component::ComponentFile;
use crate::scheme::reader::component::ComponentReader;
use crate::scheme::writer::component::ComponentWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_components_dir;
use hrafnix_common::project::ProjectPackage;
use hrafnix_common::source::ComponentSource;
use hrafnix_message::message::Message;

/// Reads a component file from `<root>/components/<file_name>` using an absolute
/// project/package root, a single file name directly within `components/`, and
/// optional package provenance. Nested paths and `.`/`..` segments are rejected.
///
/// Stores `<file_name>` in [`ComponentFile::source`].
/// Returns the loaded component without running semantic or canvas validation.
/// Call [`ComponentFile::validate`] explicitly to collect those diagnostics.
/// Writing still rejects files with validation errors.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, the file
/// cannot be read, exceeds the size limit, contains invalid UTF-8, does not match a
/// supported component JSON format, or has invalid identifiers or instance parameter
/// values that do not match their embedded definitions.
pub fn read_component_file(
    root: &Utf8Path,
    file_name: &Utf8Path,
    package_information: Option<&ProjectPackage>,
) -> Result<ComponentFile, Message> {
    ensure_absolute_path(root)?;
    ensure_file_name(file_name)?;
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
    component_deserialized
        .document
        .try_into_component_file(source)
}

/// Writes a component file to `<root>/components/<file_name>` as pretty-printed JSON
/// without a final newline.
///
/// Requires a single file name; nested paths and `.`/`..` segments are rejected.
///
/// # Errors
///
/// Returns localized errors if `root` is relative, `file_name` is invalid, component
/// or port identifiers, interface port references, or connection endpoints are invalid,
/// canvas elements overlap, serialization fails, or atomic file replacement fails.
/// Canvas overlaps produce one error with the total pair count in [`Message::occurrence_count`]
/// and the first overlapping pair as translation parameters.
pub fn write_component_file(
    component_file: ComponentFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), Vec<Message>> {
    ensure_absolute_path(root).map_err(|error| vec![error])?;
    ensure_file_name(file_name).map_err(|error| vec![error])?;
    let path = get_components_dir(root).join(file_name);
    component_file.validate()?;
    let component_writer: ComponentWriter = component_file.into();

    let component_serialized: String = serde_json::to_string_pretty(&component_writer)
        .map_err(|error| vec![json_serialization_error(&path, error)])?;
    write_string_to_file(component_serialized.as_str(), &path).map_err(|error| vec![error])?;
    Ok(())
}
