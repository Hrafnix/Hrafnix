//! Project batch specification (`batch/<name>.toml`) reading and writing.

use crate::common::deserialize::RootObject;
use crate::common::error::{file_io_error, toml_error, toml_serialization_error};
use crate::common::file::{
    BATCH_EXTENSION, ensure_file_name, read_file_to_string, write_string_to_file,
};
use crate::data::batch::BatchFile;
use crate::formats::project::validate_root_path;
use crate::scheme::reader::batch::BatchReader;
use crate::scheme::writer::batch::BatchWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_batch_dir;
use hrafnix_message::message::Message;
use std::fs;

/// Checks that `file_name` is a single valid `.toml` filename under `batch/`.
///
/// # Errors
///
/// Returns a localized error for nested paths, `.` / `..` segments, or invalid filenames.
pub fn validate_batch_file_name(file_name: &Utf8Path) -> Result<(), Message> {
    ensure_file_name(file_name, BATCH_EXTENSION)
}

/// Reads and parses a batch specification from `<root>/batch/<file_name>`.
///
/// Does not run semantic validation; call [`BatchFile::validate`] explicitly.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, the file
/// cannot be read, or its TOML contents do not match a supported batch schema.
pub fn read_batch_file(root: &Utf8Path, file_name: &Utf8Path) -> Result<BatchFile, Message> {
    validate_root_path(root)?;
    validate_batch_file_name(file_name)?;
    let path = get_batch_dir(root).join(file_name);
    let contents = read_file_to_string(&path)?;
    parse_batch_toml(&contents, &path)
}

/// Parses a batch specification from a TOML string, attributing parse errors to `path`.
///
/// # Errors
///
/// Returns a localized error if the TOML does not match a supported batch schema.
pub fn parse_batch_toml(contents: &str, path: &Utf8Path) -> Result<BatchFile, Message> {
    let reader: RootObject<BatchReader> =
        toml::from_str(contents).map_err(|error| toml_error(path, &error))?;
    reader.document.try_into()
}

/// Atomically writes a batch specification to `<root>/batch/<file_name>` as pretty-printed TOML.
///
/// Creates `<root>/batch` if it does not yet exist.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, serialization fails,
/// or file creation/replacement fails.
pub fn write_batch_file(
    batch_file: &BatchFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), Message> {
    validate_root_path(root)?;
    validate_batch_file_name(file_name)?;
    let dir = get_batch_dir(root);
    fs::create_dir_all(&dir).map_err(|error| file_io_error(&dir, &error))?;
    let path = dir.join(file_name);
    let writer = BatchWriter::from(batch_file);
    let contents =
        toml::to_string_pretty(&writer).map_err(|error| toml_serialization_error(&path, &error))?;
    write_string_to_file(&contents, &path).map_err(|failure| failure.error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::parameter_override::ParameterOverrideValue;

    #[test]
    fn parses_cascading_parameters_and_round_trips() {
        let toml = r#"
file-version = "1"
model = "relief_valve.hxm"

[parameters]
p_ambient_gain = 1.5

[[case]]
name = "nominal"

[[case]]
name = "stiff_spring"

[case.parameters]
p_cracking_pressure = { value = 280.0, unit = "bar" }
"#;

        let parsed = parse_batch_toml(toml, Utf8Path::new("batch/sweep.toml")).unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.model(), "relief_valve.hxm");
        assert_eq!(parsed.cases().len(), 2);

        let stiff = &parsed.cases()[1];
        let params = parsed.resolved_parameters(Some(stiff));
        assert_eq!(
            params.get("p_ambient_gain"),
            Some(&ParameterOverrideValue::Number(1.5))
        );
        assert_eq!(
            params.get("p_cracking_pressure"),
            Some(&ParameterOverrideValue::NumberWithUnits {
                value: 280.0,
                unit: "bar".to_string()
            })
        );

        let serialized = toml::to_string_pretty(&BatchWriter::from(&parsed)).unwrap();
        let reparsed = parse_batch_toml(&serialized, Utf8Path::new("batch/sweep.toml")).unwrap();
        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn rejects_duplicate_cases() {
        let dup = r#"
file-version = "1"
model = "relief_valve.hxm"

[[case]]
name = "nominal"

[[case]]
name = "nominal"
"#;
        let parsed = parse_batch_toml(dup, Utf8Path::new("batch/dup.toml")).unwrap();
        let errs = parsed.validate().unwrap_err();
        assert!(
            errs.iter()
                .any(|m| m.translate_data().message_key() == "files_batch_duplicate_case")
        );
    }
}
