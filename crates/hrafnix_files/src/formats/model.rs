use crate::common::deserialize::RootObject;
use crate::common::error::{json_error, json_serialization_error};
use crate::common::file::{
    MODEL_EXTENSION, WriteFailure, ensure_file_name, read_file_to_string, regular_file_exists,
    write_string_to_file,
};
use crate::common::validate::{ValidationScope, validate_model_file};
use crate::common::version::ensure_version_supported;
use crate::data::model::ModelFile;
use crate::formats::project::validate_root_path;
use crate::scheme::reader::model::ModelReader;
use crate::scheme::writer::model::ModelWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_models_dir;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::ComponentKey;
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;

/// Checks that the name identifies a single local `.hxm` file.
///
/// # Errors
///
/// Returns a localized error for an invalid filename.
pub fn validate_file_name(file_name: &Utf8Path) -> Result<(), Message> {
    ensure_file_name(file_name, MODEL_EXTENSION)
}

/// Checks whether `<root>/models/<file_name>` is a regular file on disk.
///
/// Does not consult the cache or read file contents. Returns `Ok(false)` if missing.
///
/// # Errors
///
/// Returns a localized error for an invalid root or filename, a non-file entry,
/// or an I/O error while checking the path.
pub fn model_file_exists(root: &Utf8Path, file_name: &Utf8Path) -> Result<bool, Message> {
    validate_root_path(root)?;
    validate_file_name(file_name)?;
    regular_file_exists(&get_models_dir(root).join(file_name))
}

/// Reads a model file from `<root>/models/<file_name>` using an absolute project root
/// and a `snake_case` `.hxm` file name directly within `models/` (see the
/// [module documentation](super)).
///
/// Returns the loaded model without running semantic or canvas validation.
/// Call [`ModelFile::validate`] explicitly to collect those diagnostics.
/// Writing still rejects files with validation errors, except unsatisfied
/// required-port connections.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, the file
/// cannot be read, exceeds the size limit, contains invalid UTF-8, does not match a
/// supported model JSON format, has invalid identifiers or global or instance
/// parameter values that do not match their embedded definitions, or has a saved
/// child instance requiring a newer Hrafnix than this build.
pub fn read_model_file(root: &Utf8Path, file_name: &Utf8Path) -> Result<ModelFile, Message> {
    validate_root_path(root)?;
    validate_file_name(file_name)?;
    let path = get_models_dir(root).join(file_name);
    let model_string = read_file_to_string(&path)?;
    let model_deserialized: RootObject<ModelReader> =
        serde_json::from_str(&model_string).map_err(|error| json_error(&path, error))?;
    let model = model_deserialized.document.try_into_model_file()?;
    ensure_version_supported(&path, model.metadata().minimum_version())?;
    Ok(model)
}

/// Returns direct child instance IDs and their unresolved component file sources.
///
/// Preserves document order and repeated references. Built-in instances are
/// skipped, and no files are read.
pub fn child_file_references(
    model: &ModelFile,
) -> impl Iterator<Item = (&ComponentKey, &ComponentSource)> {
    model
        .components()
        .iter()
        .filter_map(|instance| match instance.source() {
            source @ (ComponentSource::File { .. } | ComponentSource::ExternalFile { .. }) => {
                Some((instance.id(), source))
            }
            ComponentSource::Builtin { .. } => None,
        })
}

/// Writes a model file to `<root>/models/<file_name>` as pretty-printed JSON without
/// a final newline.
///
/// Requires a `snake_case` `.hxm` file name directly within `models/`.
///
/// # Errors
///
/// Returns localized errors if `root` is relative, `file_name` is invalid, document
/// object or port identifiers are duplicated, component instance dimensions are smaller
/// than 10x10, component source paths or connection endpoints
/// are invalid or incompatible, any port has an unknown type, saved required-port
/// groups are invalid, canvas elements
/// overlap, serialization fails, or atomic file replacement fails.
/// Canvas overlaps produce one error with the total pair count in [`Message::occurrence_count`]
/// and the first overlapping pair as translation parameters.
pub fn write_model_file(
    model_file: &ModelFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), MessageCollector> {
    write_model(model_file, root, file_name).map_err(|failure| failure.error)
}

/// Writes a borrowed model file as [`write_model_file`] does, reporting whether
/// the destination was replaced on failure.
pub(crate) fn write_model(
    model_file: &ModelFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), WriteFailure<MessageCollector>> {
    validate_root_path(root).map_err(MessageCollector::from)?;
    validate_file_name(file_name).map_err(MessageCollector::from)?;
    let path = get_models_dir(root).join(file_name);
    validate_model_file(model_file, ValidationScope::Write)
        .map_err(|errors| errors.with_file_path(&Path::new(path.as_str())))?;
    let model_writer = ModelWriter::from(model_file);

    let model_serialized: String = serde_json::to_string_pretty(&model_writer)
        .map_err(|error| MessageCollector::from(json_serialization_error(&path, error)))?;
    write_string_to_file(model_serialized.as_str(), &path)
        .map_err(|failure| failure.map(MessageCollector::from))
}
