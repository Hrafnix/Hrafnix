//! Semantic file hashes through the public model and component readers.

#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use super::common::{self, TestDirectory};

use camino::Utf8Path;
use hrafnix_datastore::definition::ItemDefinitionType;
use hrafnix_datastore::frozen::ItemFrozen;
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::formats::component::{read_component_file, write_component_file};
use hrafnix_files::formats::model::{read_model_file, write_model_file};
use hrafnix_keys::PortKey;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use serde_json::{Value, json};
use std::fs;

/// A semantic file hash and, for components, the interface hash.
type Hashes = ([u8; 32], Option<[u8; 32]>);

/// Reads a semantic file hash and, for components, the interface hash, requiring
/// the file to have no validation errors.
fn read_hashes(root: &str, project_root: &Utf8Path, file_name: &Utf8Path) -> Hashes {
    let (hashes, errors) = read_hashes_with_errors(root, project_root, file_name);
    assert!(errors.is_empty());
    hashes
}

/// Reads hashes and explicitly validates a file whose mutation may leave references unresolved.
fn read_hashes_with_errors(
    root: &str,
    project_root: &Utf8Path,
    file_name: &Utf8Path,
) -> (Hashes, MessageCollector) {
    if root == "model" {
        let model = read_model_file(project_root, file_name).unwrap();
        let errors = match model.validate() {
            Ok(()) => MessageCollector::new(),
            Err(errors) => errors,
        };
        ((model.file_hash(), None), errors)
    } else {
        let component = read_component_file(project_root, file_name, None).unwrap();
        let errors = match component.validate() {
            Ok(()) => MessageCollector::new(),
            Err(errors) => errors,
        };
        (
            (component.file_hash(), Some(component.interface_hash())),
            errors,
        )
    }
}

/// Builds a document exercising each persisted section.
fn document(root: &str) -> Value {
    let mut document: Value = serde_json::from_str(&format!(
        "{{\"file-version\":\"1\",\"{root}\":{}}}",
        common::contents(root)
    ))
    .unwrap();
    let data = &mut document[root];
    data["foreground_decorations"] = json!([
        {"id": "text", "position": {"x": 1, "y": 2},
         "dimensions": {"width": 30, "height": 40},
         "kind": {"Text": {"text": "Title", "font_size": 2000}}},
        {"id": "image", "position": {"x": 100, "y": 2},
         "dimensions": {"width": 50, "height": 60},
         "kind": {"Image": {"path": "image.png", "fit": "Contain"}}}
    ]);
    data["background_decorations"] = json!([
        {"id": "frame", "position": {"x": 5, "y": 6},
         "dimensions": {"width": 70, "height": 80}, "kind": "Frame"}
    ]);
    data["components"] = json!([
        {"id": "first", "required_port_groups": [],
         "source": {"type": "builtin", "plugin": "builtin", "component_key": "clock", "version": 1},
         "metadata": {"display-name": "First component", "description": "The first component.", "author": "", "minimum-version-major": 0, "minimum-version-minor": 0},
         "position": {"x": 200, "y": 8},
         "rotation": 0,
         "gui_metadata": {"dimensions": {"width": 100, "height": 50}, "icon": {"type": "file", "path": "clock.svg"}},
         "ports": [{"id": "time", "display_name": "Time", "required": false, "type": "output", "kind": "signal", "gui_metadata": {"location": {"x": 10, "y": 20}}}],
         "parameters": [
             {"key": "p_first", "type": "number",
              "definition": {"description": "First", "default": "1", "constraint": {"type": "none"}},
              "value": "2"},
             {"key": "p_second", "type": "number",
              "definition": {"description": "Second", "default": "3", "constraint": {"type": "none"}},
              "value": "4"}],
         "variables": [
             {"key": "v_first", "type": "number", "description": "First", "default": "1",
              "constraint": {"type": "none"}},
             {"key": "v_second", "type": "number", "description": "Second", "default": "3",
             "constraint": {"type": "none"}}], "constraints": []},
        {"id": "second", "required_port_groups": [],
         "source": {"type": "external_file", "path": "sensor.hxc",
             "package": {"name": "sensors", "version": {"major": 1, "minor": 2, "patch": 3}}},
         "metadata": {"display-name": "Second component", "description": "The second component.", "author": "", "minimum-version-major": 0, "minimum-version-minor": 0},
         "position": {"x": 400, "y": 10},
         "rotation": 90,
         "gui_metadata": {"dimensions": {"width": 100, "height": 50}, "icon": {"type": "file", "path": "sensor.svg"}},
         "ports": [{"id": "input", "display_name": "Input", "required": false, "type": "input", "kind": "signal", "gui_metadata": {"location": {"x": 0, "y": 25}}}],
         "parameters": [], "variables": [], "constraints": []}
    ]);
    data["connections"] = json!([
        {"source_component": "first", "source_port": "time", "destination_component": "second", "destination_port": "input",
         "line": {"midpoints": [{"x": 310, "y": 12}, {"x": 350, "y": 14}]}}
    ]);
    data["translations"] = json!({"language": "en", "translations": {
        "Title": {"de": "Titel", "fr": "Titre"}, "Other": {"de": "Andere"}
    }});
    for (field, prefix) in [("parameter_definition", "p"), ("variable_definition", "v")] {
        data[field] = json!([
            {"key": format!("{prefix}_first"), "type": "number", "description": "First",
             "default": "1", "constraint": {"type": "none"}},
            {"key": format!("{prefix}_second"), "type": "number", "description": "Second",
             "default": "2", "constraint": {"type": "none"}}
        ]);
    }
    if root == "model" {
        data["global_settings"] = serde_json::from_str(common::CANONICAL_GLOBAL_SETTINGS).unwrap();
    } else {
        data["ports"] = json!([
            {"id": "time", "display_name": "Time", "required": false, "type": "output", "kind": "signal", "gui_metadata": {"location": {"x": 10, "y": 20}}},
            {"id": "input", "display_name": "Input", "required": false, "type": "input", "kind": "signal", "gui_metadata": {"location": {"x": 0, "y": 25}}}
        ]);
    }
    document
}

/// Checks pointer identity with a string already held by the target store.
fn assert_interned(value: &ShareableString, store: &SharedStringStore) {
    assert!(value.ptr_eq(&store.get(value.as_str())), "{value}");
}

/// Checks the string-bearing sections shared by both document types.
fn assert_interned_sections(
    foreground: &[hrafnix_domain::constant::decoration_foreground::ForegroundDecoration],
    background: &[hrafnix_domain::constant::decoration_background::BackgroundDecoration],
    components: &[hrafnix_files::data::component_instance::ComponentInstance],
    connections: &[hrafnix_files::data::connection::Connection],
    translations: &hrafnix_files::data::translations::TranslationsFile,
    store: &SharedStringStore,
) {
    use hrafnix_domain::constant::decoration_foreground::ForegroundDecorationKind;
    use hrafnix_domain::source::ComponentSource;

    for decoration in foreground {
        assert_interned(decoration.id(), store);
        if let ForegroundDecorationKind::Text(text) = decoration.kind() {
            assert_interned(text.text(), store);
        }
    }
    for decoration in background {
        assert_interned(decoration.id(), store);
    }
    for component in components {
        assert_interned(component.id().as_shareable_string(), store);
        assert_interned(component.metadata().display_name(), store);
        assert_interned(component.metadata().description(), store);
        assert_interned(component.metadata().author(), store);
        match component.source() {
            ComponentSource::Builtin { key } => {
                assert_interned(key.plugin().as_shareable_string(), store);
                assert_interned(key.component_key().as_shareable_string(), store);
            }
            ComponentSource::ExternalFile { package, .. } => {
                assert_interned(package.name().as_shareable_string(), store);
            }
            ComponentSource::File { .. } => {}
        }
        for port in component.ports() {
            assert_interned(port.id().as_shareable_string(), store);
            assert_interned(port.display_name(), store);
        }
        for (key, value) in component.parameters().iter() {
            assert_interned(key.as_shareable_string(), store);
            assert_interned_number(value, store);
        }
    }
    for connection in connections {
        assert_interned(connection.source_component().as_shareable_string(), store);
        assert_interned(
            connection.destination_component().as_shareable_string(),
            store,
        );
        assert_interned(connection.source_port().as_shareable_string(), store);
        assert_interned(connection.destination_port().as_shareable_string(), store);
    }
    assert_interned(translations.language(), store);
    for (text, translations) in translations.translations() {
        assert_interned(text, store);
        for (language, translation) in translations {
            assert_interned(language, store);
            assert_interned(translation, store);
        }
    }
}

/// Checks the numeric frozen values and embedded definitions used by this fixture.
fn assert_interned_number(value: &ItemFrozen, store: &SharedStringStore) {
    match value {
        ItemFrozen::Number(value) => {
            assert_interned(&value.value(), store);
            assert_interned(value.definition().description_ref(), store);
            assert_interned(value.definition().default_value_ref(), store);
        }
        ItemFrozen::NumberWithUnits(value) => {
            assert_interned(&value.value(), store);
            assert_interned(&value.units(), store);
            assert_interned(value.definition().description_ref(), store);
            assert_interned(value.definition().default_value_ref(), store);
        }
        ItemFrozen::Boolean(_)
        | ItemFrozen::Choice(_)
        | ItemFrozen::File(_)
        | ItemFrozen::Folder(_)
        | ItemFrozen::Integer(_)
        | ItemFrozen::Map(_)
        | ItemFrozen::String(_)
        | ItemFrozen::Table(_)
        | ItemFrozen::TableWithUnits(_)
        | ItemFrozen::Unit(_)
        | ItemFrozen::Separator(_) => panic!("expected a numeric fixture value"),
    }
}

#[test]
fn laundering_recursively_interns_strings_and_preserves_file_data() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("launder.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let document = document(root);
        let text = serde_json::to_string(&document).unwrap();
        fs::write(&path, &text).unwrap();
        let store = SharedStringStore::new();
        // Populate a distinct store before reading, so unchanged allocations fail pointer checks.
        for token in text.split('"') {
            store.get(token);
        }

        let (metadata, parameter_definition, variable_definition) = if root == "model" {
            let original = read_model_file(&directory.path, file_name).unwrap();
            assert_eq!(original.validate(), Ok(()));
            let mut file = original.clone();
            file.launder(&store);
            assert_eq!(file, original);
            file.launder(&store);
            assert_eq!(file, original);
            assert_eq!(file.file_hash(), original.file_hash());
            assert!(
                !original
                    .metadata()
                    .display_name()
                    .ptr_eq(file.metadata().display_name())
            );
            assert_interned_sections(
                file.foreground_decorations(),
                file.background_decorations(),
                file.components(),
                file.connections(),
                file.translations(),
                &store,
            );
            for (key, value) in file.global_settings().iter() {
                assert_interned(key.as_shareable_string(), &store);
                assert_interned_number(value, &store);
            }
            (
                file.metadata().clone(),
                file.parameter_definition().clone(),
                file.variable_definition().clone(),
            )
        } else {
            let package = hrafnix_domain::project::ProjectPackage::new(
                hrafnix_keys::project_key!("sensors").into(),
                hrafnix_domain::project::PackageVersion::from_parts(1, 2, 3),
            );
            let original = read_component_file(&directory.path, file_name, Some(&package)).unwrap();
            assert_eq!(original.validate(), Ok(()));
            let mut file = original.clone();
            file.launder(&store);
            assert_eq!(file, original);
            file.launder(&store);
            assert_eq!(file, original);
            assert_eq!(file.file_hash(), original.file_hash());
            assert_eq!(file.interface_hash(), original.interface_hash());
            for port in file.ports() {
                assert_interned(port.id().as_shareable_string(), &store);
                assert_interned(port.display_name(), &store);
            }
            assert_interned_sections(
                file.foreground_decorations(),
                file.background_decorations(),
                file.components(),
                file.connections(),
                file.translations(),
                &store,
            );
            let hrafnix_domain::source::ComponentSource::ExternalFile { package, .. } =
                file.source()
            else {
                panic!("expected packaged source");
            };
            assert_interned(package.name().as_shareable_string(), &store);
            (
                file.metadata().clone(),
                file.parameter_definition().clone(),
                file.variable_definition().clone(),
            )
        };
        assert_interned(metadata.display_name(), &store);
        assert_interned(metadata.description(), &store);
        assert_interned(metadata.author(), &store);
        for (key, definition) in parameter_definition.iter() {
            assert_interned(key.as_shareable_string(), &store);
            let ItemDefinitionType::Number(definition) = definition else {
                panic!("expected numeric fixture definition");
            };
            assert_interned(definition.description_ref(), &store);
            assert_interned(definition.default_value_ref(), &store);
        }
        for (key, definition) in variable_definition.iter() {
            assert_interned(key.as_shareable_string(), &store);
            let ItemDefinitionType::Number(definition) = definition else {
                panic!("expected numeric fixture definition");
            };
            assert_interned(definition.description_ref(), &store);
            assert_interned(definition.default_value_ref(), &store);
        }
    }
}

#[test]
fn formatting_and_round_trips_preserve_file_hashes() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("hash.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let document = document(root);
        let compact = serde_json::to_string(&document).unwrap();
        fs::write(&path, &compact).unwrap();
        let expected = read_hashes(root, &directory.path, file_name);
        let pretty = serde_json::to_string_pretty(&document).unwrap();
        for text in [
            pretty,
            format!("\u{feff}{compact}\r\n"),
            compact.replace("Title", "\\u0054itle"),
            format!(
                "{{\"{root}\":{},\"file-version\":\"1\"}}",
                serde_json::to_string(&document[root]).unwrap()
            ),
        ] {
            fs::write(&path, text).unwrap();
            assert_eq!(read_hashes(root, &directory.path, file_name), expected);
        }
        if root == "model" {
            let model = read_model_file(&directory.path, file_name).unwrap();
            assert_eq!(model.validate(), Ok(()));
            write_model_file(&model, &directory.path, file_name).unwrap();
        } else {
            let component = read_component_file(&directory.path, file_name, None).unwrap();
            assert_eq!(component.validate(), Ok(()));
            write_component_file(&component, &directory.path, file_name).unwrap();
        }
        assert_eq!(read_hashes(root, &directory.path, file_name), expected);
    }
}

#[test]
fn saved_parent_minimum_versions_do_not_affect_hashes() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("saved_version.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut value = document(root);
        value[root]["components"][0]["metadata"]["minimum-version-minor"] = json!(1);
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let derived = read_hashes(root, &directory.path, file_name);
        for (major, minor) in [(0, 0), (0, 1), (9, 9), (u16::MAX, u16::MAX)] {
            value[root]["metadata"]["minimum-version-major"] = json!(major);
            value[root]["metadata"]["minimum-version-minor"] = json!(minor);
            fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
            assert_eq!(read_hashes(root, &directory.path, file_name), derived);
        }
    }
}

#[test]
fn child_minimum_versions_affect_file_hashes_even_below_the_format_requirement() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("minimum_versions.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let original = document(root);
        fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
        let expected = read_hashes(root, &directory.path, file_name);
        // Children at or below the format requirement leave the parent's requirement unchanged.
        for (major, minor) in [(0, 1), (0, 0)] {
            let mut changed = original.clone();
            changed[root]["components"][0]["metadata"]["minimum-version-major"] = json!(major);
            changed[root]["components"][0]["metadata"]["minimum-version-minor"] = json!(minor);
            changed[root]["components"][1]["metadata"]["minimum-version-minor"] = json!(1);
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            let actual = read_hashes(root, &directory.path, file_name);
            assert_ne!(actual.0, expected.0);
            assert_eq!(actual.1, expected.1);
            if root == "model" {
                let model = read_model_file(&directory.path, file_name).unwrap();
                write_model_file(&model, &directory.path, file_name).unwrap();
            } else {
                let component = read_component_file(&directory.path, file_name, None).unwrap();
                write_component_file(&component, &directory.path, file_name).unwrap();
            }
            assert_eq!(read_hashes(root, &directory.path, file_name), actual);
        }
    }
}

#[test]
fn rounded_rotations_have_the_same_hashes_as_canonical_angles() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("rotations.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut document = document(root);
        for (degrees, canonical) in [
            (44, 0),
            (45, 90),
            (135, 180),
            (225, 270),
            (315, 0),
            (65535, 0),
        ] {
            document[root]["components"][0]["rotation"] = json!(degrees);
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            let rounded = read_hashes(root, &directory.path, file_name);
            document[root]["components"][0]["rotation"] = json!(canonical);
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            assert_eq!(
                read_hashes(root, &directory.path, file_name),
                rounded,
                "{root}: {degrees}"
            );
        }
    }
}

#[test]
fn file_hashes_cover_data_beyond_the_interface() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("hash.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let original = document(root);
        fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
        let expected = read_hashes(root, &directory.path, file_name);
        let mut mutations = vec![
            ("/foreground_decorations/0/id", json!("other")),
            ("/foreground_decorations/0/position/x", json!(-1)),
            ("/foreground_decorations/0/position/y", json!(-2)),
            ("/foreground_decorations/0/dimensions/width", json!(31)),
            ("/foreground_decorations/0/dimensions/height", json!(41)),
            ("/foreground_decorations/0/kind/Text/text", json!("Changed")),
            ("/foreground_decorations/0/kind/Text/font_size", json!(2100)),
            (
                "/foreground_decorations/1/kind/Image/path",
                json!("other.png"),
            ),
            ("/foreground_decorations/1/kind/Image/fit", json!("Cover")),
            ("/foreground_decorations/1/kind/Image/fit", json!("Fill")),
            ("/background_decorations/0/id", json!("other")),
            ("/background_decorations/0/position/x", json!(-5)),
            ("/background_decorations/0/position/y", json!(-6)),
            ("/background_decorations/0/dimensions/width", json!(71)),
            ("/background_decorations/0/dimensions/height", json!(81)),
            ("/components/0/id", json!("other")),
            ("/components/0/metadata/display-name", json!("Changed name")),
            (
                "/components/0/metadata/description",
                json!("Changed description"),
            ),
            ("/components/0/metadata/author", json!("Changed author")),
            ("/components/0/source/plugin", json!("other")),
            ("/components/0/source/component_key", json!("other")),
            ("/components/0/source/version", json!(2)),
            ("/components/0/position/x", json!(201)),
            ("/components/0/position/y", json!(9)),
            ("/components/0/rotation", json!(90)),
            ("/components/0/rotation", json!(180)),
            ("/components/0/rotation", json!(270)),
            (
                "/components/0/gui_metadata/icon",
                json!({"type": "file", "path": "other.svg"}),
            ),
            (
                "/components/0/gui_metadata/icon",
                json!({"type": "builtin"}),
            ),
            ("/components/0/gui_metadata/dimensions/width", json!(101)),
            ("/components/0/gui_metadata/dimensions/height", json!(51)),
            ("/components/0/ports/0/id", json!("other")),
            ("/components/0/ports/0/display_name", json!("Changed port")),
            ("/components/0/ports/0/required", json!(true)),
            ("/components/0/ports/0/type", json!("input")),
            ("/components/0/ports/0/kind", json!("signal_2d")),
            ("/components/0/ports/0/gui_metadata/location/x", json!(11)),
            ("/components/0/ports/0/gui_metadata/location/y", json!(21)),
            ("/components/0/ports", json!([])),
            ("/components/0/parameters/0/value", json!("5")),
            (
                "/components/0/parameters/0/definition/description",
                json!("Changed"),
            ),
            ("/components/0/parameters/0/definition/default", json!("5")),
            ("/components/0/variables/0/description", json!("Changed")),
            ("/components/0/variables/0/default", json!("5")),
            ("/components/1/source/path", json!("other.hxc")),
            ("/components/1/source/package/name", json!("other")),
            ("/components/1/source/package/version/major", json!(2)),
            ("/components/1/source/package/version/minor", json!(3)),
            ("/components/1/source/package/version/patch", json!(4)),
            ("/connections/0/source_component", json!("other")),
            ("/connections/0/source_port", json!("other")),
            ("/connections/0/destination_component", json!("other")),
            ("/connections/0/destination_port", json!("other")),
            ("/connections/0/line/midpoints/0/x", json!(311)),
            ("/connections/0/line/midpoints/0/y", json!(13)),
            ("/translations/language", json!("de")),
            ("/translations/translations/Title/de", json!("Changed")),
        ];
        if root == "model" {
            mutations.extend([
                ("/variable_definition/0/description", json!("Changed")),
                ("/variable_definition/0/default", json!("5")),
                ("/global_settings/0/value", json!("5")),
                ("/global_settings/0/units", json!("u_time_millisecond")),
            ]);
        }
        for (pointer, value) in mutations {
            let mut changed = original.clone();
            *changed[root].pointer_mut(pointer).unwrap() = value;
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            let actual = read_hashes_with_errors(root, &directory.path, file_name).0;
            assert_ne!(actual.0, expected.0, "{root}{pointer}");
            assert_eq!(actual.1, expected.1, "{root}{pointer}");
        }
        for pointer in ["/foreground_decorations", "/components"] {
            let mut changed = original.clone();
            changed[root]
                .pointer_mut(pointer)
                .unwrap()
                .as_array_mut()
                .unwrap()
                .reverse();
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            assert_eq!(
                read_hashes(root, &directory.path, file_name).0,
                expected.0,
                "{root}{pointer}"
            );
        }
        let mut arrays = vec![
            "/components/0/parameters",
            "/components/0/variables",
            "/connections/0/line/midpoints",
        ];
        if root == "model" {
            arrays.push("/variable_definition");
        }
        for pointer in arrays {
            let mut changed = original.clone();
            changed[root]
                .pointer_mut(pointer)
                .unwrap()
                .as_array_mut()
                .unwrap()
                .reverse();
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            assert_ne!(
                read_hashes(root, &directory.path, file_name).0,
                expected.0,
                "{root}{pointer}"
            );
        }
    }
}

#[test]
fn file_hashes_cover_interface_fields() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("hash.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let original = document(root);
        fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
        let expected = read_hashes(root, &directory.path, file_name);
        let mut mutations = vec![
            ("/metadata/display-name", json!("Changed")),
            ("/metadata/description", json!("Changed")),
            ("/metadata/author", json!("Changed")),
            ("/parameter_definition/0/description", json!("Changed")),
            ("/parameter_definition/0/default", json!("5")),
        ];
        if root == "component" {
            mutations.extend([
                (
                    "/gui_metadata/icon",
                    json!({"type": "file", "path": "other.svg"}),
                ),
                ("/gui_metadata/icon", json!({"type": "builtin"})),
                ("/gui_metadata/dimensions/width", json!(101)),
                ("/gui_metadata/dimensions/height", json!(51)),
                ("/ports/0/id", json!("renamed")),
                ("/ports/0/display_name", json!("Changed port")),
                ("/ports/0/type", json!("input")),
                ("/ports/0/kind", json!("signal_2d")),
                ("/ports/0/gui_metadata/location/x", json!(11)),
                ("/ports/0/gui_metadata/location/y", json!(21)),
                (
                    "/ports",
                    json!([{"id": "time", "display_name": "Time", "required": false, "type": "output", "kind": "signal", "gui_metadata": {"location": {"x": 10, "y": 20}}}]),
                ),
                ("/variable_definition/0/description", json!("Changed")),
                ("/variable_definition/0/default", json!("5")),
            ]);
        }
        for (pointer, value) in mutations {
            let mut changed = original.clone();
            *changed[root].pointer_mut(pointer).unwrap() = value;
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            let actual = read_hashes_with_errors(root, &directory.path, file_name).0;
            assert_ne!(actual.0, expected.0, "{root}{pointer}");
            if root == "component" {
                assert_ne!(actual.1, expected.1, "{root}{pointer}");
            }
        }
        // The saved file-level minimum version is replaced by the derived one on read.
        let mut changed = original.clone();
        changed[root]["metadata"]["minimum-version-major"] = json!(7);
        fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
        assert_eq!(read_hashes(root, &directory.path, file_name), expected);
        if root == "component" {
            for array in ["ports", "variable_definition"] {
                let mut changed = original.clone();
                changed[root][array].as_array_mut().unwrap().reverse();
                fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
                let actual = read_hashes(root, &directory.path, file_name);
                assert_ne!(actual.0, expected.0, "{root}/{array}");
                assert_ne!(actual.1, expected.1, "{root}/{array}");
            }
        }
        let mut changed = original;
        changed[root]["parameter_definition"]
            .as_array_mut()
            .unwrap()
            .reverse();
        fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
        assert_ne!(read_hashes(root, &directory.path, file_name).0, expected.0);
    }
}

#[test]
fn component_file_hash_includes_loaded_provenance() {
    let directory = TestDirectory::new();
    let components_dir = directory.create_subdir("components");
    let first = Utf8Path::new("first.hxc");
    let second = Utf8Path::new("second.hxc");
    let text = serde_json::to_string(&document("component")).unwrap();
    fs::write(components_dir.join(first), &text).unwrap();
    fs::write(components_dir.join(second), &text).unwrap();
    assert_ne!(
        read_hashes("component", &directory.path, first),
        read_hashes("component", &directory.path, second)
    );
    let without_package = read_component_file(&directory.path, first, None).unwrap();
    assert_eq!(without_package.validate(), Ok(()));
    let with_package = read_component_file(
        &directory.path,
        first,
        Some(&hrafnix_domain::project::ProjectPackage::new(
            hrafnix_keys::project_key!("package").into(),
            hrafnix_domain::project::PackageVersion::from_parts(1, 0, 0),
        )),
    )
    .unwrap();
    assert_eq!(with_package.validate(), Ok(()));
    assert_ne!(without_package.file_hash(), with_package.file_hash());
}

/// Builds frozen table, unit-table, and map items whose table references can be mutated.
fn frozen_table_items(prefix: &str) -> Value {
    json!([
        {
            "key": format!("{prefix}_table"),
            "type": "table",
            "definition": {
                "description": "Table",
                "columns": [
                    {"key": "value", "description": "", "default": "", "constraint": {"type": "none"}, "requirement": "none"}
                ],
                "default": null
            },
            "parameter": "",
            "rows": [["1"]]
        },
        {
            "key": format!("{prefix}_table_units"),
            "type": "table_with_units",
            "definition": {
                "description": "Units table",
                "columns": [
                    {"key": "distance", "description": "", "default": "", "constraint": {"type": "none"}, "requirement": "none", "preferred_unit": "length_meter"}
                ],
                "default": null
            },
            "parameter": "",
            "units": ["length_meter"],
            "rows": [["2"]]
        },
        {
            "key": format!("{prefix}_map"),
            "type": "map",
            "definition": {
                "description": "Map",
                "items": [
                    {
                        "key": "table",
                        "type": "table",
                        "description": "Rows",
                        "columns": [
                            {"key": "value", "description": "", "default": "", "constraint": {"type": "none"}, "requirement": "none"}
                        ],
                        "default": null
                    },
                    {
                        "key": "table_units",
                        "type": "table_with_units",
                        "description": "Distances",
                        "columns": [
                            {"key": "distance", "description": "", "default": "", "constraint": {"type": "none"}, "requirement": "none", "preferred_unit": "length_meter"}
                        ],
                        "default": null
                    }
                ],
                "default": null
            },
            "value": {
                "entry": [
                    {"parameter": "", "rows": [["3"]]},
                    {"parameter": "", "units": ["length_meter"], "rows": [["4"]]}
                ]
            }
        }
    ])
}

#[test]
fn file_hashes_cover_table_parameter_references() {
    for root in ["model", "component"] {
        let directory = TestDirectory::new();
        let name = format!("hash_table_refs.{}", common::format_extension(root));
        let file_name = Utf8Path::new(&name);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut original = document(root);
        original[root]["components"][0]["parameters"] = frozen_table_items("p");
        let mutations = vec![
            ("/components/0/parameters/0/parameter", json!("p_ref")),
            ("/components/0/parameters/1/parameter", json!("p_units_ref")),
            (
                "/components/0/parameters/2/value/entry/0/parameter",
                json!("p_map_ref"),
            ),
            (
                "/components/0/parameters/2/value/entry/1/parameter",
                json!("p_map_units_ref"),
            ),
        ];

        fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
        let expected = read_hashes(root, &directory.path, file_name);

        for (pointer, value) in mutations {
            let mut changed = original.clone();
            *changed[root].pointer_mut(pointer).unwrap() = value;
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            let actual = read_hashes(root, &directory.path, file_name);
            assert_ne!(actual.0, expected.0, "{root}{pointer}");
            assert_eq!(actual.1, expected.1, "{root}{pointer}");
        }
    }
}

/// Builds a model instance snapshot copying a component's interface fields.
fn matching_snapshot(document: &Value, component: &ComponentFile) -> Value {
    let data = &document["component"];
    let metadata = component.metadata();
    let version = metadata.minimum_version();
    json!({
        "id": "child",
        "source": {"type": "file", "path": "child.hxc"},
        "metadata": {
            "display-name": metadata.display_name().as_str(),
            "description": metadata.description().as_str(),
            "author": metadata.author().as_str(),
            "minimum-version-major": version.major(),
            "minimum-version-minor": version.minor()
        },
        "position": {"x": 0, "y": 0}, "rotation": 0,
        "gui_metadata": data["gui_metadata"],
        "ports": data["ports"],
        "required_port_groups": component
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        "parameters": data["parameter_definition"]
            .as_array()
            .unwrap()
            .iter()
            .map(|definition| {
                let mut body = definition.clone();
                let body_object = body.as_object_mut().unwrap();
                let key = body_object.remove("key").unwrap();
                let kind = body_object.remove("type").unwrap();
                let value = body_object["default"].clone();
                json!({"key": key, "type": kind, "definition": body, "value": value})
            })
            .collect::<Vec<_>>(),
        "variables": data["variable_definition"],
        "constraints": data["constraint_definition"],
    })
}

#[test]
fn matching_instance_snapshots_share_the_component_interface_hash() {
    let directory = TestDirectory::new();
    let child_path = directory.create_subdir("components").join("child.hxc");
    let model_path = directory.create_subdir("models").join("parent.hxm");
    let read_instance = |instance: &Value| {
        let mut model = document("model");
        model["model"]["components"] = json!([instance]);
        model["model"]["connections"] = json!([]);
        fs::write(&model_path, serde_json::to_string(&model).unwrap()).unwrap();
        read_model_file(&directory.path, Utf8Path::new("parent.hxm"))
            .unwrap()
            .components()[0]
            .clone()
    };
    let mut child = document("component");
    child["component"]["constraint_definition"] =
        json!([{"expression": "v_first >= 0", "message": "First must be nonnegative."}]);
    fs::write(&child_path, serde_json::to_string(&child).unwrap()).unwrap();
    let component = read_component_file(&directory.path, Utf8Path::new("child.hxc"), None).unwrap();
    let snapshot = matching_snapshot(&child, &component);
    let original = read_instance(&snapshot);
    assert_eq!(original.interface_hash(), component.interface_hash());

    for (pointer, value, instance_changes) in [
        ("/source/path", json!("moved.hxc"), true),
        ("/rotation", json!(90), true),
        ("/id", json!("renamed"), false),
        ("/position/x", json!(500), false),
        ("/parameters/0/value", json!("9"), false),
    ] {
        let mut changed = snapshot.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        let instance = read_instance(&changed);
        assert_eq!(
            instance.interface_hash(),
            component.interface_hash(),
            "{pointer}"
        );
        assert_eq!(
            instance.instance_hash() != original.instance_hash(),
            instance_changes,
            "{pointer}"
        );
    }

    for (pointer, value) in [
        ("/metadata/display-name", json!("Renamed")),
        ("/metadata/description", json!("Changed")),
        ("/metadata/author", json!("Changed")),
        ("/constraint_definition/0/expression", json!("v_first > 0")),
    ] {
        let mut changed = child.clone();
        *changed["component"].pointer_mut(pointer).unwrap() = value;
        fs::write(&child_path, serde_json::to_string(&changed).unwrap()).unwrap();
        let relabeled =
            read_component_file(&directory.path, Utf8Path::new("child.hxc"), None).unwrap();
        assert_ne!(
            relabeled.interface_hash(),
            original.interface_hash(),
            "{pointer}"
        );
        assert_ne!(relabeled.file_hash(), component.file_hash(), "{pointer}");
    }

    let mut reordered = child.clone();
    reordered["component"]["foreground_decorations"]
        .as_array_mut()
        .unwrap()
        .reverse();
    fs::write(&child_path, serde_json::to_string(&reordered).unwrap()).unwrap();
    let reordered_file =
        read_component_file(&directory.path, Utf8Path::new("child.hxc"), None).unwrap();
    assert_eq!(reordered_file.interface_hash(), original.interface_hash());
    assert_eq!(reordered_file.file_hash(), component.file_hash());

    let mut moved = child;
    moved["component"]["foreground_decorations"][0]["position"]["x"] = json!(42);
    fs::write(&child_path, serde_json::to_string(&moved).unwrap()).unwrap();
    let internal = read_component_file(&directory.path, Utf8Path::new("child.hxc"), None).unwrap();
    assert_eq!(internal.interface_hash(), original.interface_hash());
    assert_ne!(internal.file_hash(), component.file_hash());

    for (pointer, value) in [
        ("/metadata/minimum-version-minor", json!(0)),
        ("/metadata/display-name", json!("Stale")),
        ("/metadata/description", json!("Stale")),
        ("/metadata/author", json!("Stale")),
        ("/gui_metadata/dimensions/width", json!(200)),
        ("/ports/0/display_name", json!("Stale")),
        ("/parameters/0/definition/default", json!("7")),
        ("/variables/0/description", json!("Stale")),
        ("/variables/0/default", json!("7")),
        ("/constraints/0/expression", json!("v_first > 0")),
    ] {
        let mut stale = snapshot.clone();
        *stale.pointer_mut(pointer).unwrap() = value;
        assert_ne!(
            read_instance(&stale).interface_hash(),
            component.interface_hash(),
            "{pointer}"
        );
    }
}
