//! Tests for model file conversion, reading, writing, and diagnostics.

// Panicking helpers are idiomatic in tests.
#![allow(clippy::unwrap_used)]

use super::common::{self, METADATA, TRANSLATIONS, TestDirectory};

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_files::data::model::ModelFile;
use hrafnix_files::formats::model::{model_file_exists, read_model_file, write_model_file};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use hrafnix_translation::generate_translation_map;
use serde_json::{Value, json};
use std::fs;

/// Copies `tests/data/minimal.hxm` into `directory`'s `models/` subdirectory and returns its path.
fn seed_minimal_model(directory: &TestDirectory, file_name: &str) -> Utf8PathBuf {
    let models_dir = directory.create_subdir("models");
    let destination = models_dir.join(file_name);
    fs::copy(
        Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/minimal.hxm"),
        &destination,
    )
    .unwrap();
    destination
}

#[test]
fn model_existence_checks_disk_without_parsing_contents() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("example.hxm");
    assert!(!model_file_exists(&directory.path, file_name).unwrap());

    let path = directory.create_subdir("models").join(file_name);
    fs::write(&path, "not JSON").unwrap();
    assert!(model_file_exists(&directory.path, file_name).unwrap());

    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let error = model_file_exists(&directory.path, file_name).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_a_file"
    );
}

/// Returns the model stored in `tests/data/minimal.hxm`.
fn minimal_model() -> ModelFile {
    let directory = TestDirectory::new();
    seed_minimal_model(&directory, "minimal.hxm");
    let model = read_model_file(&directory.path, Utf8Path::new("minimal.hxm")).unwrap();
    assert_eq!(model.validate(), Ok(()));
    model
}

/// Returns the fixture text with LF line endings and no final newline.
fn minimal_text() -> String {
    fs::read_to_string(Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/minimal.hxm"))
        .unwrap()
        .replace("\r\n", "\n")
        .trim_end_matches('\n')
        .to_owned()
}

#[test]
fn validate_accepts_valid_model_without_changing_file_data() {
    let model = minimal_model();
    let original = model.clone();

    assert_eq!(model.validate(), Ok(()));
    assert_eq!(model, original);
}

#[test]
fn reading_populates_file_hash() {
    let directory = TestDirectory::new();
    let path = seed_minimal_model(&directory, "minimal.hxm");
    let model = read_model_file(&directory.path, Utf8Path::new("minimal.hxm")).unwrap();
    assert_eq!(model.validate(), Ok(()));

    assert_ne!(model.file_hash(), [0; 32]);
    assert_ne!(
        model.file_hash(),
        *blake3::hash(fs::read(&path).unwrap().as_slice()).as_bytes()
    );
}

#[test]
fn version_one_document_variants_preserve_metadata() {
    common::assert_document_variants("model", |root, file_name| {
        let model = read_model_file(root, file_name)?;
        assert_eq!(model.validate(), Ok(()));
        assert_eq!(model, minimal_model());
        Ok(())
    });
}

#[test]
fn malformed_documents_report_json_categories_and_positions() {
    common::assert_malformed_documents("model", |root, file_name| {
        read_model_file(root, file_name).map(|_| ())
    });
}

#[test]
fn schema_errors_include_file_diagnostic_context() {
    common::assert_schema_error_context("model", |root, file_name| {
        read_model_file(root, file_name).map(|_| ())
    });
}

#[test]
fn validates_the_entire_json_document() {
    common::assert_json_trailing_content("model", |root, file_name| {
        read_model_file(root, file_name).map(|_| ())
    });
}

#[test]
fn validates_utf8_before_parsing() {
    common::assert_utf8_handling("model", |root, file_name| {
        read_model_file(root, file_name).map(|_| ())
    });
}

#[cfg(unix)]
#[test]
fn opening_fifo_does_not_block() {
    common::assert_fifo_rejected("models", |root, file_name| {
        read_model_file(root, file_name).map(|_| ())
    });
}

#[cfg(unix)]
#[test]
fn directory_access_failure_does_not_replace_existing_file() {
    common::assert_save_error_preserves_file("models", |root, file_name| {
        write_model_file(&minimal_model(), root, file_name)
            .map_err(|errors| errors.into_iter().next().unwrap())
    });
}

#[test]
fn read_only_model_file_is_not_replaced() {
    common::assert_read_only_file_preserved("models/read_only.hxm", |root| {
        write_model_file(&minimal_model(), root, Utf8Path::new("read_only.hxm"))
            .map_err(|errors| errors.into_iter().next().unwrap())
    });
}

#[test]
fn oversized_model_file_is_rejected() {
    common::assert_oversized_file_rejected("models/oversized.hxm", |root| {
        read_model_file(root, Utf8Path::new("oversized.hxm")).map(|_| ())
    });
}

#[test]
fn unknown_content_is_rejected_instead_of_being_dropped() {
    let directory = TestDirectory::new();
    let models_dir = directory.create_subdir("models");
    let path = models_dir.join("unknown.hxm");
    fs::write(
        &path,
        format!(
            "{{\"file-version\": \"1\", \"model\": {{\"metadata\": {METADATA}, \"translations\": {TRANSLATIONS}, \"foreground_decorations\": [], \"background_decorations\": [], \"global_settings\": [], \"components\": [], \"connections\": [], \"parameter_definition\": [], \"variable_definition\": [], \"unknown\": {{}}}}}}"
        ),
    )
    .unwrap();

    let error = read_model_file(&directory.path, Utf8Path::new("unknown.hxm")).unwrap_err();

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_json_data"
    );
}

#[test]
fn model_round_trips_through_the_writer_and_disk() {
    let directory = TestDirectory::new();
    let models_dir = directory.create_subdir("models");
    let destination = models_dir.join("round_trip.hxm");
    let model = minimal_model();
    write_model_file(&model, &directory.path, Utf8Path::new("round_trip.hxm")).unwrap();

    assert_eq!(fs::read_to_string(&destination).unwrap(), minimal_text());
    let reloaded = read_model_file(&directory.path, Utf8Path::new("round_trip.hxm")).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    assert_eq!(reloaded, model);
}

#[test]
fn populated_model_sections_round_trip_through_disk() {
    let directory = TestDirectory::new();
    let models_dir = directory.create_subdir("models");
    let file_name = Utf8Path::new("populated.hxm");
    let path = models_dir.join(file_name);
    let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
    let model = &mut document["model"];
    model["foreground_decorations"] = json!([{
        "id": "label", "position": {"x": -10, "y": 60},
        "dimensions": {"width": 100, "height": 50},
        "kind": {"Text": {"text": "Title", "font_size": 2050}}
    }]);
    model["background_decorations"] = json!([{
        "id": "shape", "position": {"x": -20, "y": -30},
        "dimensions": {"width": 120, "height": 80}, "kind": "Frame"
    }]);
    model["components"] = common::instances_json();
    model["connections"] = common::connections_json();
    model["translations"] = json!({
        "language": "en",
        "translations": {
            "Target temperature": {"es": "Temperatura objetivo", "fr": "Temp\u{e9}rature cible"},
            "empty": {}, "quoted \"key\"\n": {"": ""}
        }
    });
    model["parameter_definition"] = json!([
        {"key": "p_label", "type": "string", "description": "Label", "default": "base"}
    ]);
    model["variable_definition"] = json!([
        {"key": "v_label", "type": "string", "description": "Output label", "default": ""}
    ]);
    model["global_settings"] = json!([
        {
            "key": "g_start_time", "type": "number_with_units",
            "definition": {
                "description": "Simulation start time", "default": "0.0",
                "constraint": {"type": "min", "min": 0.0, "inclusive": true},
                "preferred_unit": "time_second"
            },
            "value": "0.5", "units": "u_time_second"
        },
        {
            "key": "g_stop_time", "type": "number_with_units",
            "definition": {
                "description": "Simulation stop time", "default": "10.0",
                "constraint": {"type": "min", "min": 0.0, "inclusive": false},
                "preferred_unit": "time_second"
            },
            "value": "20.0", "units": "u_time_second"
        },
        {
            "key": "g_time_step", "type": "number_with_units",
            "definition": {
                "description": "Simulation time step", "default": "0.001",
                "constraint": {"type": "min", "min": 0.0, "inclusive": false},
                "preferred_unit": "time_second"
            },
            "value": "2.0", "units": "u_time_millisecond"
        }
    ]);
    fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
    let original = read_model_file(&directory.path, file_name).unwrap();
    assert_eq!(original.validate(), Ok(()));

    write_model_file(&original, &directory.path, file_name).unwrap();

    let reloaded = read_model_file(&directory.path, file_name).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    assert_eq!(reloaded, original);
    let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written, common::canonical_document("model", document));
    assert_eq!(common::entries_in(&models_dir), ["populated.hxm"]);
}

#[test]
fn global_settings_reconcile_against_canonical_definition_and_propagate_schema_errors() {
    let directory = TestDirectory::new();
    let models_dir = directory.create_subdir("models");
    let file_name = Utf8Path::new("global_reconcile.hxm");
    let path = models_dir.join(file_name);
    let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
    *document.pointer_mut("/model/global_settings").unwrap() = json!([
        {
            "key": "g_stop_time",
            "type": "number_with_units",
            "definition": {
                "description": "Stale description",
                "default": "5.0",
                "constraint": {"type": "none"},
                "preferred_unit": "time_second"
            },
            "value": "25.0",
            "units": "u_time_second"
        },
        {
            "key": "g_labels",
            "type": "map",
            "definition": {
                "description": "Labels",
                "items": [
                    {"key": "name", "type": "string", "description": "", "default": ""}
                ],
                "default": null
            },
            "value": {"first": ["sample"]}
        }
    ]);
    fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
    let model = read_model_file(&directory.path, file_name).unwrap();
    assert_eq!(model.validate(), Ok(()));

    write_model_file(&model, &directory.path, file_name).unwrap();

    let restored: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let mut expected: Value = serde_json::from_str(&minimal_text()).unwrap();
    *expected
        .pointer_mut("/model/global_settings/1/value")
        .unwrap() = json!("25.0");
    assert_eq!(restored, expected);
    let reloaded = read_model_file(&directory.path, file_name).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    assert_eq!(reloaded, model);

    for value in [
        json!({"first": []}),
        json!({"first": ["sample", "extra"]}),
        json!({"first": [{"parameter": "", "rows": [["table instead of string"]]}]}),
    ] {
        *document
            .pointer_mut("/model/global_settings/1/value")
            .unwrap() = value;
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        let error = read_model_file(&directory.path, file_name).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "datastore_schema_mismatch",
            "{document}",
        );
    }
}

#[test]
fn writing_replaces_an_existing_model_file() {
    let directory = TestDirectory::new();
    let models_dir = directory.create_subdir("models");
    let file_name = Utf8Path::new("existing.hxm");
    let path = models_dir.join(file_name);
    fs::write(
        &path,
        "old content that must be completely replaced".repeat(10),
    )
    .unwrap();
    let model = minimal_model();

    write_model_file(&model, &directory.path, file_name).unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), minimal_text());
    let reloaded = read_model_file(&directory.path, file_name).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    assert_eq!(reloaded, minimal_model());
    assert_eq!(common::entries_in(&models_dir), ["existing.hxm"]);
}

#[test]
fn writing_long_filenames_succeeds() {
    common::assert_long_filenames(
        "models",
        "hxm",
        |root, file_name| {
            write_model_file(&minimal_model(), root, file_name)
                .map_err(|errors| errors.into_iter().next().unwrap())
        },
        |root, file_name| read_model_file(root, file_name).map(|_| ()),
    );
}

#[test]
fn writing_to_a_directory_fails_and_leaves_its_contents_and_no_temporary_file() {
    let directory = TestDirectory::new();
    let target_dir = directory.create_subdir("models/subdir.hxm");
    fs::write(target_dir.join("keep.txt"), "kept").unwrap();
    let model = minimal_model();

    let errors =
        write_model_file(&model, &directory.path, Utf8Path::new("subdir.hxm")).unwrap_err();
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();

    assert_eq!(
        error.category(),
        hrafnix_message::message::MessageCategory::File
    );
    // Renaming a file over a directory yields EISDIR on Unix; Windows reports access denied.
    #[cfg(unix)]
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_a_file"
    );
    assert!(target_dir.is_dir());
    assert_eq!(common::entries_in(&target_dir), ["keep.txt"]);
    assert_eq!(
        common::sibling_temporary_files_of(&target_dir),
        Vec::<String>::new()
    );
}

#[test]
fn writing_to_a_missing_parent_reports_localized_io_error() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("model.hxm");
    let path = directory.path.join("models").join(file_name);
    let model = minimal_model();
    let errors = write_model_file(&model, &directory.path, file_name).unwrap_err();
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();
    let map = generate_translation_map(&SharedStringStore::new());

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_found"
    );
    assert_eq!(
        error
            .translated_message(&map, "en")
            .as_ref()
            .map(ShareableString::as_str),
        Some(format!("File or directory not found: '{path}'").as_str())
    );
    assert!(error.extra_detail().is_some());
    assert!(!path.exists());
}

#[test]
fn writing_to_an_invalid_path_reports_localized_io_error() {
    let directory = TestDirectory::new();
    directory.create_subdir("models");
    let model = minimal_model();
    let root = directory.path.join("invalid\0root");
    let errors = write_model_file(&model, &root, Utf8Path::new("invalid.hxm")).unwrap_err();
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_invalid_input"
    );
    assert!(error.extra_detail().is_some());
}

#[test]
fn opening_missing_model_reports_localized_io_error() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("missing_model.hxm");
    let path = directory.path.join("models").join(file_name);
    let error = read_model_file(&directory.path, file_name).unwrap_err();
    let map = generate_translation_map(&SharedStringStore::new());

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_found"
    );
    assert_eq!(
        error
            .translated_message(&map, "en")
            .as_ref()
            .map(ShareableString::as_str),
        Some(format!("File or directory not found: '{path}'").as_str())
    );
    assert_eq!(
        error
            .translated_message(&map, "de")
            .as_ref()
            .map(ShareableString::as_str),
        Some(format!("Datei oder Verzeichnis nicht gefunden: '{path}'").as_str())
    );
    assert!(error.extra_detail().is_some());
}

#[test]
fn opening_directory_reports_not_a_file() {
    let directory = TestDirectory::new();
    let subdir = directory.create_subdir("models/subdir.hxm");
    let error = read_model_file(&directory.path, Utf8Path::new("subdir.hxm")).unwrap_err();
    let map = generate_translation_map(&SharedStringStore::new());

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_a_file"
    );
    assert_eq!(
        error
            .translated_message(&map, "en")
            .as_ref()
            .map(ShareableString::as_str),
        Some(format!("Path is not a file: '{subdir}'").as_str())
    );
}

#[test]
fn invalid_path_reports_localized_io_error_without_os_text() {
    let directory = TestDirectory::new();
    let root = directory.path.join("invalid\0root");
    let file_name = Utf8Path::new("invalid.hxm");
    let path = root.join("models").join(file_name);
    let error = read_model_file(&root, file_name).unwrap_err();
    let map = generate_translation_map(&SharedStringStore::new());

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_invalid_input"
    );
    assert_eq!(
        error
            .translated_message(&map, "en")
            .as_ref()
            .map(ShareableString::as_str),
        Some(format!("Invalid path or file operation argument: '{path}'").as_str())
    );
    assert!(error.extra_detail().is_some());
}

#[test]
fn opening_existing_model_succeeds() {
    let directory = TestDirectory::new();
    seed_minimal_model(&directory, "minimal.hxm");

    let model = read_model_file(&directory.path, Utf8Path::new("minimal.hxm")).unwrap();
    assert_eq!(model.validate(), Ok(()));
    assert_eq!(model, minimal_model());
}
