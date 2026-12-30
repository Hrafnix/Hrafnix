//! Project test specification (`tests/<name>.toml`) reading and writing.

use crate::common::deserialize::RootObject;
use crate::common::error::{file_io_error, toml_error, toml_serialization_error};
use crate::common::file::{
    TEST_EXTENSION, ensure_file_name, read_file_to_string, write_string_to_file,
};
use crate::data::test::TestFile;
use crate::formats::project::validate_root_path;
use crate::scheme::reader::test::TestReader;
use crate::scheme::writer::test::TestWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_tests_dir;
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path as DiagnosticPath;
use std::fs;

/// Checks that `file_name` is a single valid `.toml` filename under `tests/`.
///
/// # Errors
///
/// Returns a localized error for nested paths, `.` / `..` segments, or invalid filenames.
pub fn validate_test_file_name(file_name: &Utf8Path) -> Result<(), Message> {
    ensure_file_name(file_name, TEST_EXTENSION)
}

/// Reads and parses a test specification from `<root>/tests/<file_name>`.
///
/// Does not run semantic validation; call [`TestFile::validate`] explicitly.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, the file
/// cannot be read, or its TOML contents do not match a supported test schema.
pub fn read_test_file(root: &Utf8Path, file_name: &Utf8Path) -> Result<TestFile, Message> {
    validate_root_path(root)?;
    validate_test_file_name(file_name)?;
    let path = get_tests_dir(root).join(file_name);
    let contents = read_file_to_string(&path)?;
    parse_test_toml(&contents, &path)
}

/// Parses a test specification from a TOML string, attributing parse errors to `path`.
///
/// # Errors
///
/// Returns a localized error if the TOML does not match a supported test schema.
pub fn parse_test_toml(contents: &str, path: &Utf8Path) -> Result<TestFile, Message> {
    let reader: RootObject<TestReader> =
        toml::from_str(contents).map_err(|error| toml_error(path, &error))?;
    reader.document.try_into()
}

/// Validates and atomically writes a test specification to `<root>/tests/<file_name>` as
/// pretty-printed TOML.
///
/// Creates `<root>/tests` if it does not yet exist. Invalid specifications are rejected before
/// touching the filesystem so existing files are preserved.
///
/// # Errors
///
/// Returns localized diagnostics if `root` is relative, `file_name` is invalid, semantic
/// validation fails, serialization fails, or file creation/replacement fails.
pub fn write_test_file(
    test_file: &TestFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), MessageCollector> {
    validate_root_path(root).map_err(MessageCollector::from)?;
    validate_test_file_name(file_name).map_err(MessageCollector::from)?;
    let dir = get_tests_dir(root);
    let path = dir.join(file_name);
    test_file
        .validate()
        .map_err(|errors| errors.with_file_path(&DiagnosticPath::new(path.as_str())))?;
    fs::create_dir_all(&dir)
        .map_err(|error| MessageCollector::from(file_io_error(&dir, &error)))?;
    let writer = TestWriter::from(test_file);
    let contents = toml::to_string_pretty(&writer)
        .map_err(|error| MessageCollector::from(toml_serialization_error(&path, &error)))?;
    write_string_to_file(&contents, &path).map_err(|failure| MessageCollector::from(failure.error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::parameter_override::ParameterOverrideValue;
    use crate::data::test::MetricThresholds;

    #[test]
    fn parses_cascading_metrics_signals_and_parameters() {
        let toml = r#"
file-version = "1"
model = "relief_valve.hxm"
signals = [
    "manifold/p1/pressure",
    "valve_1/out/flow",
]

[metrics]
min-evs = 0.995
min-r2 = 0.99
max-smape = 0.01

[signal-metrics."valve_1/out/flow"]
max-smape = 0.05

[parameters]
p_ambient_gain = 1.5

[[case]]
name = "nominal"
signals = [
    "valve_1/out/flow",
]

[[case]]
name = "stiff_spring"

[case.metrics]
min-r2 = 0.98

[case.signal-metrics."valve_1/out/flow"]
max-smape = 0.08

[case.parameters]
p_cracking_pressure = { value = 280.0, unit = "bar" }
"#;

        let parsed = parse_test_toml(toml, Utf8Path::new("tests/relief_valve.toml")).unwrap();
        parsed.validate().unwrap();

        assert_eq!(parsed.model(), "relief_valve.hxm");
        assert_eq!(parsed.cases().len(), 2);

        let nominal = &parsed.cases()[0];
        assert_eq!(nominal.name().as_str(), "nominal");
        assert_eq!(
            parsed.resolved_signals(Some(nominal)),
            Some(&["valve_1/out/flow".to_string()][..])
        );
        assert_eq!(
            parsed.resolved_metrics(Some(nominal), "valve_1/out/flow"),
            MetricThresholds::new(Some(0.995), Some(0.99), Some(0.05))
        );

        let stiff = &parsed.cases()[1];
        assert_eq!(
            parsed.resolved_signals(Some(stiff)),
            Some(
                &[
                    "manifold/p1/pressure".to_string(),
                    "valve_1/out/flow".to_string()
                ][..]
            )
        );
        assert_eq!(
            parsed.resolved_metrics(Some(stiff), "manifold/p1/pressure"),
            MetricThresholds::new(Some(0.995), Some(0.98), Some(0.01))
        );
        assert_eq!(
            parsed.resolved_metrics(Some(stiff), "valve_1/out/flow"),
            MetricThresholds::new(Some(0.995), Some(0.98), Some(0.08))
        );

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
    }

    #[test]
    fn empty_signals_resets_filter_to_all_signals() {
        let toml = r#"
file-version = "1"
model = "relief_valve.hxm"
signals = ["manifold/p1/pressure"]

[metrics]
min-r2 = 0.99

[[case]]
name = "all_signals"
signals = []
"#;
        let parsed = parse_test_toml(toml, Utf8Path::new("tests/a.toml")).unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.resolved_signals(Some(&parsed.cases()[0])), None);
    }

    #[test]
    fn rejects_missing_metrics_and_duplicate_cases() {
        let no_metrics = r#"
file-version = "1"
model = "relief_valve.hxm"
signals = ["a/p/v"]
"#;
        let parsed = parse_test_toml(no_metrics, Utf8Path::new("tests/b.toml")).unwrap();
        let errs = parsed.validate().unwrap_err();
        assert!(
            errs.iter()
                .any(|m| m.translate_data().message_key() == "files_test_no_active_metrics")
        );

        let dup_cases = r#"
file-version = "1"
model = "relief_valve.hxm"

[metrics]
min-evs = 0.99

[[case]]
name = "nominal"

[[case]]
name = "nominal"
"#;
        let parsed = parse_test_toml(dup_cases, Utf8Path::new("tests/c.toml")).unwrap();
        let errs = parsed.validate().unwrap_err();
        assert!(
            errs.iter()
                .any(|m| m.translate_data().message_key() == "files_test_duplicate_case")
        );
    }

    #[test]
    fn round_trips_through_writer() {
        let toml = r#"
file-version = "1"
model = "relief_valve.hxm"
signals = ["manifold/p1/pressure"]

[metrics]
min-evs = 0.995
min-r2 = 0.99
max-smape = 0.01

[[case]]
name = "stiff_spring"

[case.parameters]
p_cracking_pressure = { value = 280.0, unit = "bar" }
"#;
        let parsed = parse_test_toml(toml, Utf8Path::new("tests/rt.toml")).unwrap();
        let writer = TestWriter::from(&parsed);
        let serialized = toml::to_string_pretty(&writer).unwrap();
        let reparsed = parse_test_toml(&serialized, Utf8Path::new("tests/rt.toml")).unwrap();
        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn write_test_file_rejects_invalid_spec_and_preserves_existing_file() {
        let dir = std::env::temp_dir().join(format!(
            "hrafnix_files_test_write_validate_{}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&dir));
        let root = camino::Utf8PathBuf::try_from(dir.clone()).unwrap();

        let valid = parse_test_toml(
            "file-version = \"1\"\nmodel = \"m.hxm\"\n[metrics]\nmin-r2 = 0.99\n",
            Utf8Path::new("tests/demo.toml"),
        )
        .unwrap();
        write_test_file(&valid, &root, Utf8Path::new("demo.toml")).unwrap();
        let saved_path = get_tests_dir(&root).join("demo.toml");
        let original = fs::read_to_string(&saved_path).unwrap();

        let invalid = parse_test_toml(
            "file-version = \"1\"\nmodel = \"m.hxm\"\n[metrics]\nmax-smape = 100.0\n",
            Utf8Path::new("tests/demo.toml"),
        )
        .unwrap();
        let err = write_test_file(&invalid, &root, Utf8Path::new("demo.toml")).unwrap_err();
        assert!(!err.is_empty());
        assert_eq!(fs::read_to_string(&saved_path).unwrap(), original);

        let mut nan_params = std::collections::BTreeMap::new();
        nan_params.insert(
            hrafnix_keys::ParameterKey::new("p_gain".into()).unwrap(),
            ParameterOverrideValue::Number(f64::NAN),
        );
        let invalid_param = TestFile::new(
            "m.hxm".to_owned(),
            None,
            MetricThresholds::new(None, Some(0.99), None),
            std::collections::BTreeMap::new(),
            nan_params,
            Vec::new(),
        );
        let param_err =
            write_test_file(&invalid_param, &root, Utf8Path::new("demo.toml")).unwrap_err();
        assert!(!param_err.is_empty());
        assert_eq!(fs::read_to_string(&saved_path).unwrap(), original);
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn rejects_positional_arrays_for_table_fields() {
        let positional_metrics = r#"
file-version = "1"
model = "m.hxm"
metrics = [0.99, 0.98, 1.0]
"#;
        assert!(parse_test_toml(positional_metrics, Utf8Path::new("tests/bad.toml")).is_err());

        let positional_signal_metrics = r#"
file-version = "1"
model = "m.hxm"
[metrics]
min-r2 = 0.99
[signal-metrics]
"a/b/c" = [0.99, 0.98, 1.0]
"#;
        assert!(
            parse_test_toml(positional_signal_metrics, Utf8Path::new("tests/bad.toml")).is_err()
        );

        let positional_case = r#"
file-version = "1"
model = "m.hxm"
case = [["nominal", ["a/b/c"], [0.99, 0.98, 1.0], {}, {}]]
"#;
        assert!(parse_test_toml(positional_case, Utf8Path::new("tests/bad.toml")).is_err());
    }
}
