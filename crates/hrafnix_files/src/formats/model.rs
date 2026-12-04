use crate::common::deserialize::RootObject;
use crate::common::error::{json_error, json_serialization_error};
use crate::common::file::{read_file_to_string, write_string_to_file};
pub use crate::common::validate::validate_model_file;
use crate::data::model::ModelFile;
use crate::scheme::reader::model::ModelReader;
use crate::scheme::writer::model::ModelWriter;
use camino::Utf8Path;
use hrafnix_message::message::Message;

/// Reads a model file from disk.
///
/// Returns the loaded model file together with any semantic validation errors
/// (such as duplicate component or snapshot port identifiers, or connections to
/// unknown components or ports) so callers can
/// display and repair them. Files with such errors cannot be written back until fixed.
/// Canvas overlaps produce one error with the total pair count in [`Message::occurrence_count`]
/// and the first overlapping pair as translation parameters.
///
/// # Errors
///
/// Returns a localized error if the file cannot be read, exceeds the size limit,
/// contains invalid UTF-8, does not match a supported model JSON format, or has
/// invalid identifiers or global or instance parameter values that do not match
/// their embedded definitions.
pub fn read_model_file(path: &Utf8Path) -> Result<(ModelFile, Vec<Message>), Message> {
    let model_string = read_file_to_string(path)?;

    let model_deserialized: RootObject<ModelReader> =
        serde_json::from_str(&model_string).map_err(|error| json_error(path, error))?;
    model_deserialized.document.try_into_model_file()
}

/// Writes a model file as pretty-printed JSON without a final newline.
///
/// # Errors
///
/// Returns localized errors if component or port identifiers are duplicated, connection
/// endpoints are unknown, canvas elements overlap, serialization fails, or atomic file
/// replacement fails.
/// Canvas overlaps produce one error with the total pair count in [`Message::occurrence_count`]
/// and the first overlapping pair as translation parameters.
pub fn write_model_file(model_file: ModelFile, path: &Utf8Path) -> Result<(), Vec<Message>> {
    validate_model_file(&model_file)?;
    let model_writer: ModelWriter = model_file.into();

    let model_serialized: String = serde_json::to_string_pretty(&model_writer)
        .map_err(|error| vec![json_serialization_error(path, error)])?;
    write_string_to_file(model_serialized.as_str(), path).map_err(|error| vec![error])?;
    Ok(())
}
