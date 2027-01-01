//! Tests for component file conversion, reading, writing, and diagnostics.

// Panicking helpers are idiomatic in tests.
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use super::common::{self, TestDirectory};

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_domain::project::{PackageVersion, ProjectPackage};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::formats::component::{
    component_file_exists, read_component_file, write_component_file,
};
use hrafnix_keys::project_key;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use hrafnix_translation::generate_translation_map;
use serde_json::{Value, json};
use std::fs;

/// Copies `tests/data/minimal.hxc` into `directory`'s `components/` subdirectory and returns its path.
fn seed_minimal_component(directory: &TestDirectory, file_name: &str) -> Utf8PathBuf {
    let components_dir = directory.create_subdir("components");
    let destination = components_dir.join(file_name);
    fs::copy(
        Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/minimal.hxc"),
        &destination,
    )
    .unwrap();
    destination
}

#[test]
fn component_existence_checks_disk_and_validates_paths() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("minimal.hxc");
    assert!(!component_file_exists(&directory.path, file_name).unwrap());
    seed_minimal_component(&directory, file_name.as_str());
    assert!(component_file_exists(&directory.path, file_name).unwrap());

    let error =
        component_file_exists(&directory.path, Utf8Path::new("../minimal.hxc")).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_invalid_file_name"
    );
}

/// Returns the component stored in `tests/data/minimal.hxc`.
fn minimal_component() -> ComponentFile {
    minimal_component_at("minimal.hxc")
}

/// Returns the `tests/data/minimal.hxc` component as read from `components/<file_name>`,
/// so its source matches that write destination.
fn minimal_component_at(file_name: &str) -> ComponentFile {
    let directory = TestDirectory::new();
    seed_minimal_component(&directory, file_name);
    let component = read_component_file(&directory.path, Utf8Path::new(file_name), None).unwrap();
    assert_eq!(component.validate(), Ok(()));
    component
}

/// Returns the fixture text with LF line endings and no final newline.
fn minimal_text() -> String {
    fs::read_to_string(Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/minimal.hxc"))
        .unwrap()
        .replace("\r\n", "\n")
        .trim_end_matches('\n')
        .to_owned()
}

#[test]
fn validate_accepts_valid_component_without_changing_file_data() {
    let component = minimal_component();
    let original = component.clone();

    assert_eq!(component.validate(), Ok(()));
    assert_eq!(component, original);
}

#[test]
fn package_information_is_preserved_in_component_source() {
    let directory = TestDirectory::new();
    seed_minimal_component(&directory, "minimal.hxc");
    let package = ProjectPackage::new(
        project_key!("@hrafnix/components").into(),
        PackageVersion::from_parts(1, 2, 3),
    );
    let component = read_component_file(
        &directory.path,
        Utf8Path::new("minimal.hxc"),
        Some(&package),
    )
    .unwrap();
    assert_eq!(component.validate(), Ok(()));

    assert_eq!(
        component.source(),
        &ComponentSource::ExternalFile {
            package,
            path: "minimal.hxc".into(),
        }
    );
}

#[test]
fn version_one_document_variants_preserve_metadata() {
    common::assert_document_variants("component", |root, file_name| {
        let component = read_component_file(root, file_name, None)?;
        assert_eq!(component.validate(), Ok(()));
        common::assert_component_content_eq_ref(&minimal_component(), &component);
        Ok(())
    });
}

#[test]
fn malformed_documents_report_json_categories_and_positions() {
    common::assert_malformed_documents("component", |root, file_name| {
        read_component_file(root, file_name, None).map(|_| ())
    });
}

#[test]
fn schema_errors_include_file_diagnostic_context() {
    common::assert_schema_error_context("component", |root, file_name| {
        read_component_file(root, file_name, None).map(|_| ())
    });
}

#[test]
fn validates_the_entire_json_document() {
    common::assert_json_trailing_content("component", |root, file_name| {
        read_component_file(root, file_name, None).map(|_| ())
    });
}

#[test]
fn validates_utf8_before_parsing() {
    common::assert_utf8_handling("component", |root, file_name| {
        read_component_file(root, file_name, None).map(|_| ())
    });
}

#[cfg(unix)]
#[test]
fn opening_fifo_does_not_block() {
    common::assert_fifo_rejected("components", |root, file_name| {
        read_component_file(root, file_name, None).map(|_| ())
    });
}

#[cfg(unix)]
#[test]
fn directory_access_failure_does_not_replace_existing_file() {
    common::assert_save_error_preserves_file("components", |root, file_name| {
        write_component_file(&minimal_component_at(file_name.as_str()), root, file_name)
            .map_err(|errors| errors.into_iter().next().unwrap())
    });
}

#[test]
fn read_only_component_file_is_not_replaced() {
    common::assert_read_only_file_preserved("components/read_only.hxc", |root| {
        write_component_file(
            &minimal_component_at("read_only.hxc"),
            root,
            Utf8Path::new("read_only.hxc"),
        )
        .map_err(|errors| errors.into_iter().next().unwrap())
    });
}

#[test]
fn oversized_component_file_is_rejected() {
    common::assert_oversized_file_rejected("components/oversized.hxc", |root| {
        read_component_file(root, Utf8Path::new("oversized.hxc"), None).map(|_| ())
    });
}

#[test]
fn unknown_content_is_rejected_instead_of_being_dropped() {
    let directory = TestDirectory::new();
    let components_dir = directory.create_subdir("components");
    let path = components_dir.join("unknown.hxc");
    let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
    document["component"]["unknown"] = json!({});
    fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();

    let error =
        read_component_file(&directory.path, Utf8Path::new("unknown.hxc"), None).unwrap_err();

    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_json_data"
    );
}

#[test]
fn component_round_trips_through_the_writer_and_disk() {
    let directory = TestDirectory::new();
    let components_dir = directory.create_subdir("components");
    let file_name = Utf8Path::new("round_trip.hxc");
    let destination = components_dir.join(file_name);
    let component = minimal_component_at("round_trip.hxc");
    write_component_file(&component, &directory.path, file_name).unwrap();

    assert_eq!(fs::read_to_string(&destination).unwrap(), minimal_text());
    let reloaded = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    common::assert_component_content_eq_ref(&component, &reloaded);
}

#[test]
fn populated_component_sections_round_trip_through_disk() {
    let directory = TestDirectory::new();
    let components_dir = directory.create_subdir("components");
    let file_name = Utf8Path::new("populated.hxc");
    let path = components_dir.join(file_name);
    let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
    let component = &mut document["component"];
    component["gui_metadata"] = json!({
        "dimensions": {"width": 100, "height": 50},
        "icon": {"type": "file", "path": "missing.svg"}
    });
    component["ports"] = json!([
        {"id": "temperature", "display_name": "Temperature", "required": false, "type": "output", "kind": "signal", "gui_metadata": {"location": {"x": 100, "y": 25}}},
        {"id": "power", "display_name": "Power", "required": false, "type": "power-c", "kind": "electric", "gui_metadata": {"location": {"x": 0, "y": 50}}}
    ]);
    component["foreground_decorations"] = json!([{
        "id": "label", "position": {"x": -10, "y": 60},
        "dimensions": {"width": 100, "height": 50},
        "kind": {"Text": {"text": "Title", "font_size": 2050}}
    }]);
    component["background_decorations"] = json!([{
        "id": "shape", "position": {"x": -20, "y": -30},
        "dimensions": {"width": 120, "height": 80}, "kind": "Frame"
    }]);
    component["components"] = common::instances_json();
    component["connections"] = common::connections_json();
    component["translations"] = json!({
        "language": "en",
        "translations": {
            "Target temperature": {"es": "Temperatura objetivo", "fr": "Temp\u{e9}rature cible"},
            "empty": {}, "quoted \"key\"\n": {"": ""}
        }
    });
    component["parameter_definition"] = json!([
        {"key": "p_label", "type": "string", "description": "Label", "default": "base"}
    ]);
    component["variable_definition"] = json!([
        {"key": "v_label", "type": "string", "description": "Output label", "default": ""}
    ]);
    fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
    let original = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(original.validate(), Ok(()));

    write_component_file(&original, &directory.path, file_name).unwrap();

    let reloaded = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    assert_eq!(reloaded, original);
    let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written, common::canonical_document("component", document));
    assert_eq!(common::entries_in(&components_dir), ["populated.hxc"]);
}

#[test]
fn reading_caps_ports_to_the_icon_bounds() {
    let directory = TestDirectory::new();
    let components_dir = directory.create_subdir("components");
    let file_name = Utf8Path::new("ports.hxc");
    let path = components_dir.join(file_name);
    for (x, y) in [(101, 25), (100, 51), (u16::MAX, u16::MAX)] {
        let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
        document["component"]["ports"] = json!([{
            "id": "temperature",
            "display_name": "Temperature",
            "required": false,
            "type": "output",
            "kind": "signal",
            "gui_metadata": {"location": {"x": x, "y": y}},
        }]);
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        let component = read_component_file(&directory.path, file_name, None).unwrap();
        assert_eq!(component.validate(), Ok(()));
        let ports = component.ports();
        assert_eq!(ports.len(), 1);
        assert_eq!(ports[0].id().as_str(), "temperature");
        assert_eq!(ports[0].gui_metadata().location().x(), x.min(100));
        assert_eq!(ports[0].gui_metadata().location().y(), y.min(50));
        write_component_file(&component.clone(), &directory.path, file_name).unwrap();
        let reloaded = read_component_file(&directory.path, file_name, None).unwrap();
        assert_eq!(reloaded.validate(), Ok(()));
        common::assert_component_content_eq_ref(&component, &reloaded);
        let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            written["component"]["ports"][0]["gui_metadata"]["location"],
            json!({"x": x.min(100), "y": y.min(50)}),
        );
    }
}

#[test]
fn writing_replaces_an_existing_component_file() {
    let directory = TestDirectory::new();
    let components_dir = directory.create_subdir("components");
    let file_name = Utf8Path::new("existing.hxc");
    let path = components_dir.join(file_name);
    fs::write(
        &path,
        "old content that must be completely replaced".repeat(10),
    )
    .unwrap();
    let component = minimal_component_at("existing.hxc");

    write_component_file(&component, &directory.path, file_name).unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), minimal_text());
    let reloaded = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    common::assert_component_content_eq_ref(&minimal_component(), &reloaded);
    assert_eq!(common::entries_in(&components_dir), ["existing.hxc"]);
}

#[test]
fn writing_long_filenames_succeeds() {
    common::assert_long_filenames(
        "components",
        "hxc",
        |root, file_name| {
            write_component_file(&minimal_component_at(file_name.as_str()), root, file_name)
                .map_err(|errors| errors.into_iter().next().unwrap())
        },
        |root, file_name| read_component_file(root, file_name, None).map(|_| ()),
    );
}

#[test]
fn writing_to_a_directory_fails_and_leaves_its_contents_and_no_temporary_file() {
    let directory = TestDirectory::new();
    let target_dir = directory.create_subdir("components/subdir.hxc");
    fs::write(target_dir.join("keep.txt"), "kept").unwrap();
    let component = minimal_component_at("subdir.hxc");

    let errors =
        write_component_file(&component, &directory.path, Utf8Path::new("subdir.hxc")).unwrap_err();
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
    let file_name = Utf8Path::new("component.hxc");
    let path = directory.path.join("components").join(file_name);
    let component = minimal_component_at("component.hxc");
    let errors = write_component_file(&component, &directory.path, file_name).unwrap_err();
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
fn opening_missing_component_reports_localized_io_error() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("missing_component.hxc");
    let path = directory.path.join("components").join(file_name);
    let error = read_component_file(&directory.path, file_name, None).unwrap_err();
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
    let subdir = directory.create_subdir("components/subdir.hxc");
    let error =
        read_component_file(&directory.path, Utf8Path::new("subdir.hxc"), None).unwrap_err();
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
    let file_name = Utf8Path::new("invalid.hxc");
    let path = root.join("components").join(file_name);
    let error = read_component_file(&root, file_name, None).unwrap_err();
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
fn opening_existing_component_succeeds() {
    let directory = TestDirectory::new();
    seed_minimal_component(&directory, "minimal.hxc");

    let component =
        read_component_file(&directory.path, Utf8Path::new("minimal.hxc"), None).unwrap();
    assert_eq!(component.validate(), Ok(()));
    common::assert_component_content_eq_ref(&minimal_component(), &component);
}

#[test]
fn component_dimensions_must_be_at_least_10x10() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("minimum_dimensions.hxc");
    let path = directory.create_subdir("components").join(file_name);
    let map = generate_translation_map(&SharedStringStore::new());

    let mut valid: Value = serde_json::from_str(&minimal_text()).unwrap();
    valid["component"]["gui_metadata"]["dimensions"] = json!({"width": 10, "height": 10});
    fs::write(&path, serde_json::to_string(&valid).unwrap()).unwrap();
    let component = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(component.validate(), Ok(()));
    assert_eq!(
        write_component_file(&component, &directory.path, file_name),
        Ok(())
    );

    for (width, height) in [(0, 0), (9, 9), (9, 10), (10, 9)] {
        let mut invalid: Value = serde_json::from_str(&minimal_text()).unwrap();
        invalid["component"]["gui_metadata"]["dimensions"] =
            json!({"width": width, "height": height});
        let original = serde_json::to_string(&invalid).unwrap();
        fs::write(&path, &original).unwrap();

        let component = read_component_file(&directory.path, file_name, None).unwrap();
        let errors = component.validate().unwrap_err();
        assert_eq!(errors.len(), 1);
        let error = errors.first().unwrap();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_component_dimensions_too_small"
        );
        let params = error.translate_data().message_params();
        assert_eq!(params["width"].as_str(), width.to_string());
        assert_eq!(params["height"].as_str(), height.to_string());
        assert_eq!(params["minimum"].as_str(), "10");
        assert_eq!(
            error
                .translated_message(&map, "en")
                .as_ref()
                .map(ShareableString::as_str),
            Some(format!("Component dimensions {width}x{height} must be at least 10x10").as_str())
        );

        let write_errors =
            write_component_file(&component, &directory.path, file_name).unwrap_err();
        assert_eq!(
            write_errors,
            errors.with_file_path(&hrafnix_message::path::Path::new(path.as_str()))
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
}

#[test]
fn component_file_icon_paths_must_be_direct_icon_files() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("icon_path.hxc");
    let path = directory.create_subdir("components").join(file_name);
    let map = generate_translation_map(&SharedStringStore::new());

    for invalid in [
        "",
        "../icons/component.svg",
        "/component.svg",
        "Component.svg",
    ] {
        let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
        document["component"]["gui_metadata"]["icon"] = json!({"type": "file", "path": invalid});
        let original = serde_json::to_string(&document).unwrap();
        fs::write(&path, &original).unwrap();

        // Invalid paths are retained on read, while validation and writes reject them.
        let component = read_component_file(&directory.path, file_name, None).unwrap();
        assert_eq!(
            component.gui_metadata().icon(),
            &hrafnix_domain::Icon::File(invalid.into())
        );
        let errors = component.validate().unwrap_err();
        assert_eq!(errors.len(), 1, "{invalid}: {errors:?}");
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_key()
                .as_str(),
            "files_invalid_component_icon_path"
        );
        assert_eq!(
            errors.first().unwrap()
                .translated_message(&map, "en")
                .as_ref()
                .map(ShareableString::as_str),
            Some(format!(
                "Component icon file name '{invalid}' must be 1-64 lowercase letters, digits, underscores, or hyphens starting with a letter, followed by '.svg' or '.png', and must not be a reserved device name"
            ).as_str())
        );
        assert_eq!(
            write_component_file(&component, &directory.path, file_name).unwrap_err(),
            errors.with_file_path(&hrafnix_message::path::Path::new(path.as_str()))
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
}

#[test]
fn component_file_icons_cannot_be_builtin() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("builtin_icon.hxc");
    let path = directory.create_subdir("components").join(file_name);
    let map = generate_translation_map(&SharedStringStore::new());

    let mut document: Value = serde_json::from_str(&minimal_text()).unwrap();
    document["component"]["gui_metadata"]["icon"] = json!({"type": "builtin"});
    let original = serde_json::to_string(&document).unwrap();
    fs::write(&path, &original).unwrap();

    // The file stays readable for repair, while validation and writes reject it.
    let component = read_component_file(&directory.path, file_name, None).unwrap();
    let errors = component.validate().unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors
            .first()
            .unwrap()
            .translate_data()
            .message_key()
            .as_str(),
        "files_component_builtin_icon"
    );
    assert_eq!(
        errors
            .first()
            .unwrap()
            .translated_message(&map, "en")
            .as_ref()
            .map(ShareableString::as_str),
        Some(
            "Component file icons must reference a file because component files have no built-in source"
        )
    );
    assert_eq!(
        write_component_file(&component, &directory.path, file_name).unwrap_err(),
        errors.with_file_path(&hrafnix_message::path::Path::new(path.as_str()))
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}
