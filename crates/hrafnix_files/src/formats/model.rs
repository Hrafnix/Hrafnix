use crate::common::deserialize::RootObject;
use crate::common::error::{json_error, json_serialization_error};
use crate::common::file::{
    MODEL_EXTENSION, WriteFailure, create_string_to_file, ensure_absolute_path, ensure_file_name,
    read_file_to_string, regular_file_exists, write_string_to_file,
};
use crate::common::validate::{ValidationScope, validate_model_file};
use crate::common::version::ensure_version_supported;
use crate::data::model::ModelFile;
use crate::scheme::reader::model::ModelReader;
use crate::scheme::writer::model::ModelWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_models_dir;
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;

/// Checks whether `<root>/models/<file_name>` is a regular file on disk.
///
/// Does not consult the cache or read file contents. Returns `Ok(false)` if missing.
///
/// # Errors
///
/// Returns a localized error for an invalid root or filename, a non-file entry,
/// or an I/O error while checking the path.
pub fn model_file_exists(root: &Utf8Path, file_name: &Utf8Path) -> Result<bool, Message> {
    ensure_absolute_path(root)?;
    ensure_file_name(file_name, MODEL_EXTENSION)?;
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
    ensure_absolute_path(root)?;
    ensure_file_name(file_name, MODEL_EXTENSION)?;
    let path = get_models_dir(root).join(file_name);
    let model_string = read_file_to_string(&path)?;

    let model_deserialized: RootObject<ModelReader> =
        serde_json::from_str(&model_string).map_err(|error| json_error(&path, error))?;
    let model = model_deserialized.document.try_into_model_file()?;
    ensure_version_supported(&path, model.metadata().minimum_version())?;
    Ok(model)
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

/// Checks a model filename without touching disk or cache state.
///
/// # Errors
///
/// Returns the standard localized filename error for an invalid single `.hxm` filename.
pub fn validate_file_name(file_name: &Utf8Path) -> Result<(), Message> {
    ensure_file_name(file_name, MODEL_EXTENSION)
}

/// Creates a new model file, refusing to replace any existing destination.
pub(crate) fn create_model(
    model_file: &ModelFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), WriteFailure<MessageCollector>> {
    write_model_mode(model_file, root, file_name, true)
}

/// Writes a borrowed model file as [`write_model_file`] does, reporting whether
/// the destination was replaced on failure.
pub(crate) fn write_model(
    model_file: &ModelFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), WriteFailure<MessageCollector>> {
    write_model_mode(model_file, root, file_name, false)
}

/// Serializes a validated model using atomic replace or exclusive-create semantics.
fn write_model_mode(
    model_file: &ModelFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
    create: bool,
) -> Result<(), WriteFailure<MessageCollector>> {
    ensure_absolute_path(root).map_err(MessageCollector::from)?;
    ensure_file_name(file_name, MODEL_EXTENSION).map_err(MessageCollector::from)?;
    let path = get_models_dir(root).join(file_name);
    validate_model_file(model_file, ValidationScope::Write)?;
    let model_writer = ModelWriter::from(model_file);

    let model_serialized: String = serde_json::to_string_pretty(&model_writer)
        .map_err(|error| MessageCollector::from(json_serialization_error(&path, error)))?;
    let write = if create {
        create_string_to_file
    } else {
        write_string_to_file
    };
    write(model_serialized.as_str(), &path).map_err(|failure| failure.map(MessageCollector::from))
}
