//! Saved component instances in model and component documents.

use super::common::{self, TestDirectory, instances_json};

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_built_in_registry::registry;
use hrafnix_datastore::definition::{NumberDefinition, ParameterObjectDefinition, UnitDefinition};
use hrafnix_datastore::frozen::{ItemFrozen, NumberFrozen, ParameterObjectFrozen, UnitFrozen};
use hrafnix_domain::Icon;
use hrafnix_domain::constant::rotation::Rotation;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
use hrafnix_domain::project::{PackageVersion, ProjectPackage};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::data::component_instance::ComponentInstance;
use hrafnix_files::formats::component::{
    child_file_references as component_child_file_references, read_component_file,
    write_component_file,
};
use hrafnix_files::formats::model::{
    child_file_references as model_child_file_references, read_model_file, write_model_file,
};
use hrafnix_keys::{parameter_key, project_key};
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_units::UnitFamilyId;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

/// Creates an otherwise minimal model or component document.
pub(super) fn document(root: &str, instances: Value) -> Value {
    let mut document: Value = serde_json::from_str(&format!(
        "{{\"file-version\":\"1\",\"{root}\":{}}}",
        common::contents(root)
    ))
    .unwrap();
    document[root]["components"] = instances;
    document
}

#[test]
fn child_file_references_preserve_order_and_provenance_without_reading_children() {
    let directory = TestDirectory::new();
    let mut instances = instances_json().as_array().unwrap().clone();
    let mut repeated = instances[1].clone();
    repeated["id"] = json!("another_heater");
    instances.push(repeated);

    let package = ProjectPackage::new(
        project_key!("@hrafnix/sensors").into(),
        PackageVersion::from_parts(1, 2, 3),
    );
    let expected = [
        (
            "another_heater",
            ComponentSource::File {
                path: "heater.hxc".into(),
            },
        ),
        (
            "heater",
            ComponentSource::File {
                path: "heater.hxc".into(),
            },
        ),
        (
            "temperature_sensor",
            ComponentSource::ExternalFile {
                package,
                path: "temperature_sensor.hxc".into(),
            },
        ),
    ];
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "child_references");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        fs::write(
            path,
            serde_json::to_string(&document(root, json!(instances))).unwrap(),
        )
        .unwrap();
        let actual: Vec<_> = if root == "model" {
            let model = read_model_file(&directory.path, &file_name).unwrap();
            model_child_file_references(&model)
                .map(|(id, source)| (id.as_str().to_owned(), source.clone()))
                .collect()
        } else {
            let component = read_component_file(&directory.path, &file_name, None).unwrap();
            component_child_file_references(&component)
                .map(|(id, source)| (id.as_str().to_owned(), source.clone()))
                .collect()
        };
        assert!(
            actual
                .iter()
                .map(|(id, source)| (id.as_str(), source))
                .eq(expected.iter().map(|(id, source)| (*id, source))),
            "{actual:?}"
        );
    }
}

#[test]
fn saved_names_and_descriptions_round_trip_without_changing_identifiers() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "saved_labels");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        for label in [
            "",
            "  custom.name / \"label\"\n  ",
            "\u{00c9}l\u{00e9}ment \u{6e29}\u{5ea6}",
        ] {
            let mut value = if root == "component" {
                interface_document()
            } else {
                let mut value = document(root, instances_json());
                value[root]["connections"] = json!([{
                    "source_component": "temperature_sensor", "source_port": "temperature",
                    "destination_component": "heater", "destination_port": "temperature_input",
                    "line": {"midpoints": []}
                }]);
                value
            };
            for instance in value[root]["components"].as_array_mut().unwrap() {
                instance["metadata"]["display-name"] = json!(label);
                instance["metadata"]["description"] = json!(label);
                for port in instance["ports"].as_array_mut().unwrap() {
                    port["display_name"] = json!(label);
                }
            }
            value[root]["components"][0]["ports"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "id": "auxiliary", "display_name": label, "required": false, "type": "input", "kind": "signal",
                    "gui_metadata": {"location": {"x": 0, "y": 0}}
                }));
            if root == "component" {
                for port in value[root]["ports"].as_array_mut().unwrap() {
                    port["display_name"] = json!(label);
                }
            }
            fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
            let instances = read(root, &directory.path, &file_name).unwrap();
            for instance in &instances {
                assert_eq!(instance.metadata().display_name(), label);
                assert_eq!(instance.metadata().description(), label);
                for port in instance.ports() {
                    assert_eq!(port.display_name(), label);
                }
            }
            let sensor = instances
                .iter()
                .find(|instance| instance.id().as_str() == "temperature_sensor")
                .unwrap();
            assert_eq!(sensor.ports()[0].id().as_str(), "temperature");
            assert_eq!(sensor.ports()[1].id().as_str(), "auxiliary");
            write(root, &directory.path, &file_name).unwrap();
            assert_eq!(read(root, &directory.path, &file_name).unwrap(), instances);
            let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(written, common::canonical_document(root, value));
        }
    }
}

#[test]
fn saved_names_and_descriptions_require_explicit_strings() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "invalid_labels");
        let original = if root == "component" {
            interface_document()
        } else {
            document(root, instances_json())
        };
        let mut fields = vec![
            ("/components/0/metadata", "display-name"),
            ("/components/0/metadata", "description"),
            ("/components/0/metadata", "author"),
            ("/components/0/ports/0", "display_name"),
        ];
        if root == "component" {
            fields.push(("/ports/0", "display_name"));
        }
        for (pointer, field) in fields {
            let mut missing = original.clone();
            missing[root]
                .pointer_mut(pointer)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&missing).unwrap(),
            );
            for invalid in [Value::Null, json!(true), json!(0), json!([]), json!({})] {
                let mut value = original.clone();
                value[root].pointer_mut(pointer).unwrap()[field] = invalid;
                assert_rejected(
                    root,
                    &directory,
                    &file_name,
                    &serde_json::to_string(&value).unwrap(),
                );
            }
        }
    }
}

#[test]
fn builtin_sources_validate_both_keys_and_require_the_new_shape() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "builtin_keys");
        for field in ["plugin", "component_key"] {
            for (key, diagnostic) in [
                ("", "keys_identifier_empty"),
                ("true", "keys_identifier_reserved"),
                ("a_key", "keys_identifier_invalid_prefix"),
                ("Invalid", "keys_identifier_invalid_character"),
                ("builtin.clock", "keys_identifier_invalid_character"),
            ] {
                let mut document = document(root, instances_json());
                document[root]["components"][2]["source"][field] = json!(key);
                assert_rejected_with(
                    root,
                    &directory,
                    &file_name,
                    &serde_json::to_string(&document).unwrap(),
                    diagnostic,
                );
            }
        }
        for source in [
            json!({"type": "builtin", "name": "builtin.clock", "version": 1}),
            json!({"type": "builtin", "component_key": "clock", "version": 1}),
            json!({"type": "builtin", "plugin": "builtin", "version": 1}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "clock"}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "clock", "version": -1}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "clock", "version": 4294967296_u64}),
        ] {
            let mut document = document(root, instances_json());
            document[root]["components"][2]["source"] = source;
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&document).unwrap(),
            );
        }
    }
}

#[test]
fn builtin_sources_round_trip_version_boundaries_without_resolution() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "builtin_versions");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        for version in [0, u32::MAX] {
            let mut document = document(root, instances_json());
            document[root]["components"][2]["source"] = json!({
                "type": "builtin", "plugin": "unknown", "component_key": "clock", "version": version
            });
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            let instances = read(root, &directory.path, &file_name).unwrap();
            let clock = instances
                .iter()
                .find(|instance| instance.id().as_str() == "simulation_clock")
                .unwrap();
            assert_eq!(
                clock.source(),
                &ComponentSource::Builtin {
                    key: hrafnix_keys::BuiltinComponentKey::new(
                        hrafnix_keys::plugin_key!("unknown").into(),
                        hrafnix_keys::component_key!("clock").into(),
                        version,
                    ),
                }
            );
            write(root, &directory.path, &file_name).unwrap();
            assert_eq!(read(root, &directory.path, &file_name).unwrap(), instances);
            let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(written, common::canonical_document(root, document));
        }
    }
}

/// A component with exposed ports wired to its nested heater and sensor.
pub(super) fn interface_document() -> Value {
    let mut document = document("component", instances_json());
    let component = &mut document["component"];
    component["ports"] = json!([
        {"id": "setpoint", "display_name": "Setpoint", "required": false, "type": "input", "kind": "signal", "gui_metadata": {"location": {"x": 0, "y": 25}}},
        {"id": "temperature", "display_name": "Temperature", "required": false, "type": "output", "kind": "signal", "gui_metadata": {"location": {"x": 100, "y": 25}}}
    ]);
    component["interface_components"] = json!([
        {"id": "inlet", "port": "setpoint", "position": {"x": -100, "y": 25}, "rotation": 0},
        {"id": "outlet", "port": "temperature", "position": {"x": 500, "y": -25}, "rotation": 180}
    ]);
    component["connections"] = json!([
        {"source_component": "inlet", "source_port": "setpoint",
         "destination_component": "heater", "destination_port": "temperature_input", "line": {"midpoints": []}},
        {"source_component": "temperature_sensor", "source_port": "temperature",
         "destination_component": "outlet", "destination_port": "temperature", "line": {"midpoints": []}}
    ]);
    document
}

#[test]
fn decoration_id_collisions_can_be_read_but_not_validated_or_written() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "duplicate_objects");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        let original = if root == "model" {
            document(root, instances_json())
        } else {
            interface_document()
        };
        for (foreground_ids, background_ids) in [
            (&["label", "label"][..], &[][..]),
            (&[][..], &["frame", "frame"][..]),
            (&["shared"][..], &["shared"][..]),
            (&["heater"][..], &[][..]),
            (&[][..], &["heater"][..]),
        ]
        .into_iter()
        .chain((root == "component").then_some((&[][..], &["inlet"][..])))
        {
            let mut document = original.clone();
            document[root]["foreground_decorations"] = json!(
                foreground_ids
                    .iter()
                    .enumerate()
                    .map(|(index, id)| json!({
                        "id": id,
                        "position": {"x": index * 100, "y": 1000},
                        "dimensions": {"width": 20, "height": 20},
                        "kind": {"Text": {"text": "Label", "font_size": 1000}}
                    }))
                    .collect::<Vec<_>>()
            );
            document[root]["background_decorations"] = json!(
                background_ids
                    .iter()
                    .map(|id| json!({
                        "id": id,
                        "position": {"x": 0, "y": 2000},
                        "dimensions": {"width": 20, "height": 20},
                        "kind": "Frame"
                    }))
                    .collect::<Vec<_>>()
            );
            let contents = serde_json::to_string(&document).unwrap();
            fs::write(&path, &contents).unwrap();
            let (validation, write) = if root == "model" {
                let file = read_model_file(&directory.path, &file_name).unwrap();
                (
                    file.validate(),
                    write_model_file(&file, &directory.path, &file_name),
                )
            } else {
                let file = read_component_file(&directory.path, &file_name, None).unwrap();
                (
                    file.validate(),
                    write_component_file(&file, &directory.path, &file_name),
                )
            };
            for result in [validation, write] {
                let errors = result.unwrap_err();
                assert!(
                    errors.iter().any(|error| {
                        error.translate_data().message_key().as_str()
                            == "files_duplicate_document_id"
                    }),
                    "{root}: {foreground_ids:?}, {background_ids:?}: {errors:?}"
                );
            }
            assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        }
    }
}

#[test]
fn interface_components_connect_exposed_ports_to_nested_components_and_round_trip() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("interfaces.hxc");
    let path = directory.create_subdir("components").join(file_name);
    let mut document = interface_document();
    document["component"]["interface_components"][0]["rotation"] = json!(45);
    fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
    let original = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(original.validate(), Ok(()));
    let interfaces = original.interface_components();
    assert_eq!(interfaces.len(), 2);
    assert_eq!(interfaces[0].id().as_str(), "inlet");
    assert_eq!(interfaces[0].port().as_str(), "setpoint");
    assert_eq!(interfaces[0].position().x(), -100);
    assert_eq!(interfaces[0].position().y(), 25);
    assert_eq!(interfaces[0].rotation(), Rotation::Degrees90);
    assert_eq!(interfaces[1].id().as_str(), "outlet");
    assert_eq!(interfaces[1].port().as_str(), "temperature");
    assert_eq!(
        original.connections()[0].source_component(),
        interfaces[0].id()
    );
    assert_eq!(
        original.connections()[0].source_port(),
        interfaces[0].port()
    );
    assert_eq!(
        original.connections()[1].destination_component(),
        interfaces[1].id()
    );
    assert_eq!(
        original.connections()[1].destination_port(),
        interfaces[1].port()
    );

    write_component_file(&original.clone(), &directory.path, file_name).unwrap();
    let reloaded = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(reloaded.validate(), Ok(()));
    assert_eq!(reloaded, original);
    document["component"]["interface_components"][0]["rotation"] = json!(90);
    let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written, common::canonical_document("component", document));
}

#[test]
fn interface_components_validate_keys_shared_ids_and_exposed_port_references() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("invalid_interfaces.hxc");
    let path = directory.create_subdir("components").join(file_name);
    for (pointer, value, diagnostic) in [
        (
            "/interface_components/0/id",
            json!(""),
            "keys_identifier_empty",
        ),
        (
            "/interface_components/0/port",
            json!(""),
            "keys_identifier_empty",
        ),
        (
            "/interface_components/0/port",
            json!("Unknown"),
            "keys_identifier_invalid_character",
        ),
    ] {
        let mut document = interface_document();
        *document["component"].pointer_mut(pointer).unwrap() = value;
        assert_rejected_with(
            "component",
            &directory,
            file_name,
            &serde_json::to_string(&document).unwrap(),
            diagnostic,
        );
    }
    // Each change also breaks the connection wired to the original interface endpoint.
    for (pointer, value, diagnostics) in [
        (
            "/interface_components/0/port",
            json!("missing"),
            [
                "files_interface_component_unknown_port",
                "files_connection_unknown_port",
            ],
        ),
        (
            "/interface_components/1/port",
            json!("setpoint"),
            [
                "files_duplicate_interface_component_port",
                "files_connection_unknown_port",
            ],
        ),
        (
            "/interface_components/1/id",
            json!("inlet"),
            [
                "files_duplicate_component_id",
                "files_connection_unknown_component",
            ],
        ),
        (
            "/interface_components/0/id",
            json!("heater"),
            [
                "files_duplicate_component_id",
                "files_connection_unknown_component",
            ],
        ),
    ] {
        let mut document = interface_document();
        *document["component"].pointer_mut(pointer).unwrap() = value;
        assert_loaded_with_errors(
            "component",
            &directory,
            file_name,
            &serde_json::to_string(&document).unwrap(),
            &diagnostics,
        );
    }

    // Reading preserves invalid content; explicit validation collects all semantic errors.
    let mut multi = interface_document();
    multi["component"]["interface_components"][0]["id"] = json!("heater");
    multi["component"]["interface_components"][0]["port"] = json!("missing");
    let duplicate_port = multi["component"]["ports"][0].clone();
    multi["component"]["ports"]
        .as_array_mut()
        .unwrap()
        .push(duplicate_port);
    fs::write(&path, serde_json::to_string(&multi).unwrap()).unwrap();
    let file = read_component_file(&directory.path, file_name, None).unwrap();
    let errors = file.validate().unwrap_err();
    assert_eq!(file.interface_components().len(), 2);
    assert_eq!(file.ports().len(), 3);
    assert!(
        errors
            .iter()
            .all(|error| error.level() == hrafnix_message::message::MessageLevel::Error)
    );
    let keys: Vec<&str> = errors
        .iter()
        .map(|error| error.translate_data().message_key().as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "files_duplicate_port_id",
            "files_duplicate_component_id",
            "files_interface_component_unknown_port",
            "files_connection_unknown_component",
        ]
    );
    assert_eq!(file.validate(), Err(errors.clone()));
    let write_errors = write_component_file(&file, &directory.path, file_name).unwrap_err();
    assert_eq!(
        write_errors,
        errors.with_file_path(&Path::new(path.as_str()))
    );
}

#[test]
fn canvas_overlaps_are_reported_by_validate_and_rejected_on_write() {
    let directory = TestDirectory::new();
    let stem = "canvas_overlaps";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        // Overlapping component instances (heater overlaps temperature_sensor).
        let mut overlapping_components = document(root, instances_json());
        overlapping_components[root]["components"][1]["position"] = json!({"x": 200, "y": 10});
        assert_loaded_with_error(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&overlapping_components).unwrap(),
            "files_canvas_overlap",
        );

        // Foreground decoration overlapping a component; background decoration at the same
        // coordinates does not cause an error.
        let mut foreground_overlap = document(root, instances_json());
        foreground_overlap[root]["background_decorations"] = json!([{
            "id": "backdrop", "position": {"x": 0, "y": 0},
            "dimensions": {"width": 500, "height": 200}, "kind": "Frame"
        }]);
        fs::write(&path, serde_json::to_string(&foreground_overlap).unwrap()).unwrap();
        assert!(read(root, &directory.path, file_name).is_ok());

        foreground_overlap[root]["foreground_decorations"] = json!([{
            "id": "title", "position": {"x": 160, "y": 10},
            "dimensions": {"width": 40, "height": 20},
            "kind": {"Text": {"text": "Hi", "font_size": 1200}}
        }]);
        assert_loaded_with_error(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&foreground_overlap).unwrap(),
            "files_canvas_overlap",
        );

        // Connection midpoint strictly inside a component fails; on its edge succeeds.
        let mut midpoint_edge = document(root, instances_json());
        midpoint_edge[root]["connections"] = json!([{
            "source_component": "simulation_clock", "source_port": "time",
            "destination_component": "heater", "destination_port": "temperature_input",
            "line": {"midpoints": [{"x": 100, "y": 25}]}
        }]);
        fs::write(&path, serde_json::to_string(&midpoint_edge).unwrap()).unwrap();
        assert!(read(root, &directory.path, file_name).is_ok());

        midpoint_edge[root]["connections"][0]["line"]["midpoints"] = json!([{"x": 50, "y": 25}]);
        assert_loaded_with_error(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&midpoint_edge).unwrap(),
            "files_canvas_overlap",
        );
    }

    // Interface component overlapping a component or connection midpoint.
    let mut interface_overlap = interface_document();
    interface_overlap["component"]["interface_components"][0]["position"] =
        json!({"x": 50, "y": 25});
    assert_loaded_with_error(
        "component",
        &directory,
        &file_name_for("component", stem),
        &serde_json::to_string(&interface_overlap).unwrap(),
        "files_canvas_overlap",
    );

    let mut interface_midpoint = interface_document();
    interface_midpoint["component"]["connections"][0]["line"]["midpoints"] =
        json!([{"x": -100, "y": 25}]);
    assert_loaded_with_error(
        "component",
        &directory,
        &file_name_for("component", stem),
        &serde_json::to_string(&interface_midpoint).unwrap(),
        "files_canvas_overlap",
    );
}

#[test]
fn connections_must_reference_existing_components_and_ports() {
    let directory = TestDirectory::new();
    let stem = "connection_endpoints";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut valid = document(root, instances_json());
        valid[root]["connections"] = common::connections_json();
        fs::write(&path, serde_json::to_string(&valid).unwrap()).unwrap();
        assert!(read(root, &directory.path, file_name).is_ok());

        for (pointer, value, expected) in [
            (
                "/connections/0/source_component",
                json!("missing"),
                ("files_connection_unknown_component", "missing", None),
            ),
            (
                "/connections/1/destination_component",
                json!("missing"),
                ("files_connection_unknown_component", "missing", None),
            ),
            (
                "/connections/0/source_port",
                json!("missing"),
                (
                    "files_connection_unknown_port",
                    "simulation_clock",
                    Some("missing"),
                ),
            ),
            // A port that exists, but on a different component.
            (
                "/connections/1/destination_port",
                json!("time"),
                ("files_connection_unknown_port", "heater", Some("time")),
            ),
        ] {
            let mut invalid = valid.clone();
            *invalid[root].pointer_mut(pointer).unwrap() = value;
            let text = serde_json::to_string(&invalid).unwrap();
            assert_loaded_with_error(root, &directory, file_name, &text, expected.0);
            let errors = if root == "model" {
                read_model_file(&directory.path, file_name)
                    .unwrap()
                    .validate()
                    .unwrap_err()
            } else {
                read_component_file(&directory.path, file_name, None)
                    .unwrap()
                    .validate()
                    .unwrap_err()
            };
            let params = errors.first().unwrap().translate_data().message_params();
            assert_eq!(params["component"], expected.1, "{root}{pointer}");
            match expected.2 {
                Some(port) => assert_eq!(params["port"], port, "{root}{pointer}"),
                None => assert_eq!(params.len(), 1, "{root}{pointer}"),
            }
        }

        // Both endpoints of one connection are reported independently.
        let mut both = valid.clone();
        both[root]["connections"][0]["source_component"] = json!("missing");
        both[root]["connections"][0]["destination_port"] = json!("missing");
        assert_loaded_with_errors(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&both).unwrap(),
            &[
                "files_connection_unknown_component",
                "files_connection_unknown_port",
            ],
        );
    }

    // Interface components expose only their own port, and only in component files.
    let mut wrong_interface_port = interface_document();
    wrong_interface_port["component"]["connections"][0]["source_port"] = json!("temperature");
    assert_loaded_with_error(
        "component",
        &directory,
        &file_name_for("component", stem),
        &serde_json::to_string(&wrong_interface_port).unwrap(),
        "files_connection_unknown_port",
    );
}

#[test]
fn dense_canvas_overlaps_return_one_summary_on_validate_and_write() {
    let directory = TestDirectory::new();
    let stem = "dense_canvas_overlaps";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut document = document(root, instances_json());
        document[root]["connections"] = json!([{
            "source_component": "simulation_clock", "source_port": "time",
            "destination_component": "heater", "destination_port": "temperature_input",
            // Alternating repeats survive consecutive-duplicate filtering.
            "line": {"midpoints": (0..500)
                .map(|index| json!({"x": -100, "y": if index % 2 == 0 { -100 } else { -90 }}))
                .collect::<Vec<_>>()}
        }]);
        let original = serde_json::to_string(&document).unwrap();
        fs::write(&path, &original).unwrap();
        let (errors, write_errors) = if root == "model" {
            let file = read_model_file(&directory.path, file_name).unwrap();
            let errors = file.validate().unwrap_err();
            (
                errors,
                write_model_file(&file, &directory.path, file_name).unwrap_err(),
            )
        } else {
            let file = read_component_file(&directory.path, file_name, None).unwrap();
            let errors = file.validate().unwrap_err();
            (
                errors,
                write_component_file(&file, &directory.path, file_name).unwrap_err(),
            )
        };
        assert_eq!(errors.len(), 1);
        let error = errors.first().unwrap();
        assert_eq!(error.level(), hrafnix_message::message::MessageLevel::Error);
        assert_eq!(
            error.category(),
            hrafnix_message::message::MessageCategory::File
        );
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_canvas_overlap"
        );
        assert_eq!(error.occurrence_count(), 2 * (250 * 249 / 2));
        let params = error.translate_data().message_params();
        assert_eq!(params.len(), 2);
        assert_eq!(
            params["first"],
            "connection:simulation_clock.time-heater.temperature_input[0]"
        );
        assert_eq!(
            params["second"],
            "connection:simulation_clock.time-heater.temperature_input[2]"
        );
        assert_eq!(
            write_errors,
            errors.with_file_path(&Path::new(path.as_str()))
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
}

#[test]
fn interface_components_require_explicit_object_fields_and_are_component_only() {
    let directory = TestDirectory::new();
    let stem = "interface_schema";
    let original = interface_document();
    let mut invalid_documents = Vec::new();
    for field in ["id", "port", "position", "rotation"] {
        let mut invalid = original.clone();
        invalid["component"]["interface_components"][0]
            .as_object_mut()
            .unwrap()
            .remove(field);
        invalid_documents.push(invalid);
    }
    let mut missing = original.clone();
    missing["component"]
        .as_object_mut()
        .unwrap()
        .remove("interface_components");
    invalid_documents.push(missing);
    for (pointer, value) in [
        ("/interface_components", Value::Null),
        ("/interface_components", json!({})),
        (
            "/interface_components",
            json!([["inlet", "setpoint", {"x": 0, "y": 0}, 0]]),
        ),
        ("/interface_components/0/id", json!(1)),
        ("/interface_components/0/port", json!({"port": "setpoint"})),
        ("/interface_components/0/position", json!([-100, 25])),
        ("/interface_components/0/position/x", json!(2147483648_u64)),
        ("/interface_components/0/rotation", json!(-1)),
        ("/interface_components/0/rotation", json!(90.0)),
    ] {
        let mut invalid = original.clone();
        *invalid["component"].pointer_mut(pointer).unwrap() = value;
        invalid_documents.push(invalid);
    }
    for (field, value) in [
        ("source", json!({"type": "builtin"})),
        ("type", json!("input")),
    ] {
        let mut extra = original.clone();
        extra["component"]["interface_components"][0][field] = value;
        invalid_documents.push(extra);
    }
    for invalid in invalid_documents {
        assert_rejected(
            "component",
            &directory,
            &file_name_for("component", stem),
            &serde_json::to_string(&invalid).unwrap(),
        );
    }
    let mut model = document("model", json!([]));
    model["model"]["interface_components"] = json!([]);
    assert_rejected(
        "model",
        &directory,
        &file_name_for("model", stem),
        &serde_json::to_string(&model).unwrap(),
    );
}

#[test]
fn interface_components_affect_only_file_hash_and_launder_their_keys() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("interface_hashes.hxc");
    let path = directory.create_subdir("components").join(file_name);
    let mut original = interface_document();
    original["component"]["ports"].as_array_mut().unwrap().push(
        json!({"id": "aux", "display_name": "Auxiliary", "required": false, "type": "input", "kind": "signal", "gui_metadata": {"location": {"x": 0, "y": 10}}}),
    );
    fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
    let file = read_component_file(&directory.path, file_name, None).unwrap();
    assert_eq!(file.validate(), Ok(()));
    for (pointer, value) in [
        ("/interface_components/0/id", json!("other")),
        ("/interface_components/0/port", json!("aux")),
        ("/interface_components/0/position/x", json!(-101)),
        ("/interface_components/0/position/y", json!(26)),
        ("/interface_components/0/rotation", json!(270)),
        ("/interface_components", json!([])),
    ] {
        let mut changed = original.clone();
        *changed["component"].pointer_mut(pointer).unwrap() = value;
        fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
        let changed = read_component_file(&directory.path, file_name, None).unwrap();
        // Renaming, re-pointing, or removing interfaces can strand their connections;
        // hashes are still computed for files with validation errors.
        if let Err(errors) = changed.validate() {
            assert!(
                errors.iter().all(|error| error
                    .translate_data()
                    .message_key()
                    .as_str()
                    .starts_with("files_connection_unknown_")),
                "{pointer}: {errors:?}"
            );
        }
        assert_ne!(changed.file_hash(), file.file_hash(), "{pointer}");
        assert_eq!(changed.interface_hash(), file.interface_hash(), "{pointer}");
    }

    let store = hrafnix_shareable_string::SharedStringStore::new();
    for interface in file.interface_components() {
        store.get(interface.id().as_str());
        store.get(interface.port().as_str());
    }
    let mut laundered = file.clone();
    laundered.launder(&store);
    assert_eq!(laundered, file);
    for interface in laundered.interface_components() {
        assert!(
            interface
                .id()
                .as_shareable_string()
                .ptr_eq(&store.get(interface.id().as_str()))
        );
        assert!(
            interface
                .port()
                .as_shareable_string()
                .ptr_eq(&store.get(interface.port().as_str()))
        );
    }
}

#[test]
fn exposed_port_types_round_trip_without_duplicate_interface_types() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("interface_port_types.hxc");
    let path = directory.create_subdir("components").join(file_name);
    // (exposed type, exposed role, nested role, domain)
    for (port_type, name, nested, kind) in [
        (
            PortType::Input(SignalKind::Scalar),
            "input",
            "input",
            "signal",
        ),
        (
            PortType::Input(SignalKind::Scalar),
            "input",
            "input-multi",
            "signal",
        ),
        (
            PortType::Output(SignalKind::Scalar),
            "output",
            "output",
            "signal",
        ),
        (
            PortType::Power(PowerKind::Hydraulic, hrafnix_domain::port::PortCausality::C),
            "power-c",
            "power-c",
            "hydraulic",
        ),
        (
            PortType::Power(PowerKind::Hydraulic, hrafnix_domain::port::PortCausality::Q),
            "power-q",
            "power-q",
            "hydraulic",
        ),
        (
            PortType::Power(PowerKind::Hydraulic, hrafnix_domain::port::PortCausality::C),
            "power-c",
            "power-c-multi",
            "hydraulic",
        ),
        (
            PortType::Power(PowerKind::Hydraulic, hrafnix_domain::port::PortCausality::Q),
            "power-q",
            "power-q-multi",
            "hydraulic",
        ),
        (
            PortType::PowerRead(PowerKind::Hydraulic),
            "power-read",
            "power-read",
            "hydraulic",
        ),
        (
            PortType::BidirectionalSignal(SignalKind::Scalar),
            "bidirectional-signal",
            "bidirectional-signal",
            "signal",
        ),
        (
            PortType::PetriNet(hrafnix_domain::port::PortCausality::C),
            "petri-net-c",
            "petri-net-c",
            "petri_net",
        ),
        (
            PortType::PetriNet(hrafnix_domain::port::PortCausality::Q),
            "petri-net-q",
            "petri-net-q",
            "petri_net",
        ),
        (
            PortType::PetriNet(hrafnix_domain::port::PortCausality::C),
            "petri-net-c",
            "petri-net-c-multi",
            "petri_net",
        ),
        (
            PortType::PetriNet(hrafnix_domain::port::PortCausality::Q),
            "petri-net-q",
            "petri-net-q-multi",
            "petri_net",
        ),
    ] {
        let mut document = interface_document();
        document["component"]["ports"][0]["type"] = json!(name);
        document["component"]["ports"][0]["kind"] = json!(kind);
        document["component"]["components"][1]["ports"][0]["type"] = json!(nested);
        document["component"]["components"][1]["ports"][0]["kind"] = json!(kind);
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        let original = read_component_file(&directory.path, file_name, None).unwrap();
        assert_eq!(original.validate(), Ok(()));
        let interface = &original.interface_components()[0];
        let port = original
            .ports()
            .iter()
            .find(|port| port.id() == interface.port())
            .unwrap();
        assert_eq!(port.port_type(), port_type);
        write_component_file(&original.clone(), &directory.path, file_name).unwrap();
        let reloaded = read_component_file(&directory.path, file_name, None).unwrap();
        assert_eq!(reloaded.validate(), Ok(()));
        assert_eq!(reloaded, original);
        let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, common::canonical_document("component", document));
    }
}

#[test]
fn port_domains_and_petri_net_roles_round_trip_in_definitions_and_snapshots() {
    let directory = TestDirectory::new();
    for root in ["component", "model"] {
        let file_name = file_name_for(root, "port_domains");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        let mut instance_hashes = BTreeSet::new();
        let mut component_hashes = BTreeSet::new();
        for (port_type, role, name) in [
            (PortType::Output(SignalKind::Scalar), "output", "signal"),
            (
                PortType::Output(SignalKind::NDimensional),
                "output",
                "signal_nd",
            ),
            (
                PortType::Output(SignalKind::TwoDimensional),
                "output",
                "signal_2d",
            ),
            (
                PortType::Output(SignalKind::ThreeDimensional),
                "output",
                "signal_3d",
            ),
            (
                PortType::Power(PowerKind::Hydraulic, hrafnix_domain::port::PortCausality::C),
                "power-c",
                "hydraulic",
            ),
            (
                PortType::Power(
                    PowerKind::HydraulicTemperature,
                    hrafnix_domain::port::PortCausality::C,
                ),
                "power-c",
                "hydraulic_temperature",
            ),
            (
                PortType::Power(PowerKind::Pneumatic, hrafnix_domain::port::PortCausality::Q),
                "power-q",
                "pneumatic",
            ),
            (
                PortType::Power(
                    PowerKind::TranslationalMechanical,
                    hrafnix_domain::port::PortCausality::Q,
                ),
                "power-q",
                "translational_mechanical",
            ),
            (
                PortType::Power(
                    PowerKind::RotationalMechanical,
                    hrafnix_domain::port::PortCausality::C,
                ),
                "power-c",
                "rotational_mechanical",
            ),
            (
                PortType::Power(PowerKind::Electric, hrafnix_domain::port::PortCausality::C),
                "power-c",
                "electric",
            ),
            (
                PortType::Power(
                    PowerKind::PlanarMechanical,
                    hrafnix_domain::port::PortCausality::Q,
                ),
                "power-q",
                "planar_mechanical",
            ),
            (
                PortType::PetriNet(hrafnix_domain::port::PortCausality::C),
                "petri-net-c",
                "petri_net",
            ),
            (
                PortType::PetriNetMulti(hrafnix_domain::port::PortCausality::C),
                "petri-net-c-multi",
                "petri_net",
            ),
        ] {
            let mut document = if root == "component" {
                interface_document()
            } else {
                document(root, instances_json())
            };
            document[root]["components"][0]["ports"][0]["kind"] = json!(name);
            document[root]["components"][0]["ports"][0]["type"] = json!(role);
            // Component files cannot declare multiports, so they expose the single
            // counterpart, which attaches to the nested multiport.
            let (exposed_type, exposed_role) =
                if port_type == PortType::PetriNetMulti(hrafnix_domain::port::PortCausality::C) {
                    (
                        PortType::PetriNet(hrafnix_domain::port::PortCausality::C),
                        "petri-net-c",
                    )
                } else {
                    (port_type, role)
                };
            if root == "component" {
                document[root]["ports"][0]["kind"] = json!(name);
                document[root]["ports"][0]["type"] = json!(exposed_role);
                document[root]["components"][1]["ports"][0]["kind"] = json!(name);
                document[root]["components"][1]["ports"][0]["type"] = json!(role);
                document[root]["ports"][1]["kind"] = json!(name);
                document[root]["ports"][1]["type"] = json!(exposed_role);
            }
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            let instances = read(root, &directory.path, &file_name).unwrap();
            let sensor = instances
                .iter()
                .find(|instance| instance.id().as_str() == "temperature_sensor")
                .unwrap();
            let port = &sensor.ports()[0];
            assert_eq!(port.port_type(), port_type);
            instance_hashes.insert(sensor.interface_hash());
            if root == "component" {
                let component = read_component_file(&directory.path, &file_name, None).unwrap();
                assert_eq!(component.ports()[0].port_type(), exposed_type);
                component_hashes.insert(component.interface_hash());
                assert_eq!(
                    component.interface_components()[0].port(),
                    component.ports()[0].id()
                );
            }
            write(root, &directory.path, &file_name).unwrap();
            assert_eq!(read(root, &directory.path, &file_name).unwrap(), instances);
            let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(written, common::canonical_document(root, document));
        }
        assert_eq!(instance_hashes.len(), 13);
        if root == "component" {
            // The `petri-net-multi` case exposes the same `petri-net` ports.
            assert_eq!(component_hashes.len(), 12);
        }
    }
}

/// Checks a connection document can be read, validates as expected, and preserves
/// the original file when validation blocks writing.
fn assert_connection_document(
    root: &str,
    directory: &TestDirectory,
    file_name: &Utf8Path,
    value: &Value,
    expected_error: Option<&str>,
) {
    let text = serde_json::to_string(value).unwrap();
    let path = directory
        .create_subdir(common::format_subdir(root))
        .join(file_name);
    if let Some(message_key) = expected_error {
        assert_loaded_with_error(root, directory, file_name, &text, message_key);
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    } else {
        fs::write(&path, text).unwrap();
        let validation = if root == "model" {
            read_model_file(&directory.path, file_name)
                .unwrap()
                .validate()
        } else {
            read_component_file(&directory.path, file_name, None)
                .unwrap()
                .validate()
        };
        assert_eq!(validation, Ok(()));
        write(root, &directory.path, file_name).unwrap();
        let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, common::canonical_document(root, value.clone()));
    }
}

#[test]
fn connections_check_basic_port_type_compatibility_in_models_and_components() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "connection_types");
        for (from_role, from_kind, to_role, to_kind, compatible) in [
            ("output", "signal", "input", "signal", true),
            ("input", "signal", "output", "signal", true),
            ("output", "signal", "input-multi", "signal", true),
            ("output", "signal_2d", "input", "signal_3d", false),
            ("input", "signal", "input", "signal", false),
            ("output", "signal", "bidirectional-signal", "signal", false),
            (
                "bidirectional-signal",
                "signal_nd",
                "bidirectional-signal",
                "signal_nd",
                true,
            ),
            ("power-c", "electric", "power-q-multi", "electric", true),
            ("power-read", "electric", "power-c-multi", "electric", true),
            ("power-read", "electric", "power-q-multi", "electric", true),
            ("power-c", "electric", "power-c", "electric", false),
            ("power-c", "electric", "power-q", "hydraulic", false),
            (
                "power-c",
                "hydraulic",
                "power-q",
                "hydraulic_temperature",
                false,
            ),
            (
                "petri-net-c",
                "petri_net",
                "petri-net-q-multi",
                "petri_net",
                true,
            ),
            ("power-c", "electric", "petri-net-q", "petri_net", false),
        ] {
            let mut value = document(root, instances_json());
            value[root]["components"][0]["ports"][0]["type"] = json!(from_role);
            value[root]["components"][0]["ports"][0]["kind"] = json!(from_kind);
            value[root]["components"][1]["ports"][0]["type"] = json!(to_role);
            value[root]["components"][1]["ports"][0]["kind"] = json!(to_kind);
            value[root]["connections"] = json!([{
                "source_component": "temperature_sensor", "source_port": "temperature",
                "destination_component": "heater", "destination_port": "temperature_input",
                "line": {"midpoints": []}
            }]);
            assert_connection_document(
                root,
                &directory,
                &file_name,
                &value,
                if compatible {
                    None
                } else {
                    Some("files_connection_incompatible_ports")
                },
            );
            if !compatible {
                let errors = if root == "model" {
                    read_model_file(&directory.path, &file_name)
                        .unwrap()
                        .validate()
                        .unwrap_err()
                } else {
                    read_component_file(&directory.path, &file_name, None)
                        .unwrap()
                        .validate()
                        .unwrap_err()
                };
                let params = errors.first().unwrap().translate_data().message_params();
                assert_eq!(params.len(), 4);
                assert_eq!(params["source_component"], "temperature_sensor");
                assert_eq!(params["source_port"], "temperature");
                assert_eq!(params["destination_component"], "heater");
                assert_eq!(params["destination_port"], "temperature_input");
            }
        }
    }
}

#[test]
fn interface_connections_require_matching_port_types_at_either_end() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("interface_connection_types.hxc");
    for (interface_index, instance_index) in [(0, 1), (1, 0)] {
        for (exposed_role, exposed_kind, nested_role, nested_kind, matches) in [
            ("input", "signal", "input", "signal", true),
            ("output", "signal", "output", "signal", true),
            ("input", "signal", "output", "signal", false),
            ("input", "signal", "input-multi", "signal", true),
            ("input-multi", "signal", "input-multi", "signal", false),
            ("output", "signal", "output", "signal_2d", false),
            ("power-c", "electric", "power-c", "electric", true),
            ("power-c", "electric", "power-q", "electric", false),
            ("power-c", "electric", "power-c-multi", "electric", true),
            ("power-c", "electric", "power-q-multi", "electric", false),
            (
                "power-c-multi",
                "electric",
                "power-c-multi",
                "electric",
                false,
            ),
            (
                "petri-net-c",
                "petri_net",
                "petri-net-c-multi",
                "petri_net",
                true,
            ),
            (
                "petri-net-c-multi",
                "petri_net",
                "petri-net-c-multi",
                "petri_net",
                false,
            ),
            (
                "bidirectional-signal",
                "signal",
                "bidirectional-signal",
                "signal",
                true,
            ),
            (
                "bidirectional-signal",
                "signal_nd",
                "bidirectional-signal",
                "signal",
                false,
            ),
        ] {
            let mut value = interface_document();
            value["component"]["ports"][interface_index]["type"] = json!(exposed_role);
            value["component"]["ports"][interface_index]["kind"] = json!(exposed_kind);
            value["component"]["components"][instance_index]["ports"][0]["type"] =
                json!(nested_role);
            value["component"]["components"][instance_index]["ports"][0]["kind"] =
                json!(nested_kind);
            assert_connection_document(
                "component",
                &directory,
                file_name,
                &value,
                if matches {
                    None
                } else if exposed_role.ends_with("-multi") {
                    // Equal multi types match, but component files cannot declare them.
                    Some("files_component_multi_port")
                } else {
                    Some("files_connection_incompatible_ports")
                },
            );
        }
    }
}

#[test]
fn interface_passthrough_connections_use_compatible_port_pairs() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("interface_passthrough.hxc");
    let mut value = interface_document();
    value["component"]["connections"] = json!([{
        "source_component": "inlet", "source_port": "setpoint",
        "destination_component": "outlet", "destination_port": "temperature",
        "line": {"midpoints": []}
    }]);
    assert_connection_document("component", &directory, file_name, &value, None);
    value["component"]["ports"][1]["kind"] = json!("signal_2d");
    assert_connection_document(
        "component",
        &directory,
        file_name,
        &value,
        Some("files_connection_incompatible_ports"),
    );
}

#[test]
fn component_files_cannot_declare_multi_ports() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("component_multi_ports.hxc");
    for (multi, kind) in [
        ("power-c-multi", "hydraulic"),
        ("power-q-multi", "hydraulic"),
        ("input-multi", "signal"),
        ("petri-net-c-multi", "petri_net"),
        ("petri-net-q-multi", "petri_net"),
    ] {
        let mut value = interface_document();
        value["component"]["ports"][0]["type"] = json!(multi);
        value["component"]["ports"][0]["kind"] = json!(kind);
        value["component"]["components"][1]["ports"][0]["type"] = json!(multi);
        value["component"]["components"][1]["ports"][0]["kind"] = json!(kind);
        assert_connection_document(
            "component",
            &directory,
            file_name,
            &value,
            Some("files_component_multi_port"),
        );
        let component = read_component_file(&directory.path, file_name, None).unwrap();
        let errors = component.validate().unwrap_err();
        let params = errors.first().unwrap().translate_data().message_params();
        assert_eq!(params["port"], "setpoint");
        assert_eq!(params["type"], multi);
    }
}

#[test]
fn exposed_single_ports_attach_to_nested_multiports_using_one_subport_each() {
    let directory = TestDirectory::new();
    let file_name = Utf8Path::new("exposed_single_ports.hxc");
    for (single, multi, kind) in [
        ("power-c", "power-c-multi", "hydraulic"),
        ("power-q", "power-q-multi", "hydraulic"),
        ("input", "input-multi", "signal"),
        ("petri-net-c", "petri-net-c-multi", "petri_net"),
        ("petri-net-q", "petri-net-q-multi", "petri_net"),
    ] {
        let mut value = interface_document();
        for port in value["component"]["ports"].as_array_mut().unwrap() {
            port["type"] = json!(single);
            port["kind"] = json!(kind);
        }
        value["component"]["components"][1]["ports"][0]["type"] = json!(multi);
        value["component"]["components"][1]["ports"][0]["kind"] = json!(kind);
        value["component"]["connections"] = json!([
            {"source_component": "inlet", "source_port": "setpoint",
             "destination_component": "heater", "destination_port": "temperature_input", "line": {"midpoints": []}},
            {"source_component": "heater", "source_port": "temperature_input",
             "destination_component": "outlet", "destination_port": "temperature", "line": {"midpoints": []}}
        ]);
        assert_connection_document("component", &directory, file_name, &value, None);
    }
}

#[test]
fn self_connections_are_rejected_while_distinct_ports_on_same_component_are_allowed() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "self_connections");
        for (role, kind) in [
            ("power-c", "hydraulic"),
            ("bidirectional-signal", "signal"),
            ("petri-net-c", "petri_net"),
            ("input", "signal"),
        ] {
            let mut value = document(root, instances_json());
            value[root]["components"][0]["ports"] = json!([{
                "id": "port_a", "display_name": "Port A", "required": false, "type": role, "kind": kind,
                "gui_metadata": {"location": {"x": 0, "y": 0}}
            }]);
            value[root]["connections"] = json!([{
                "source_component": "temperature_sensor", "source_port": "port_a",
                "destination_component": "temperature_sensor", "destination_port": "port_a",
                "line": {"midpoints": []}
            }]);
            assert_connection_document(
                root,
                &directory,
                &file_name,
                &value,
                Some("files_connection_self"),
            );
        }

        let mut feedback = document(root, instances_json());
        feedback[root]["components"][0]["ports"] = json!([
            {
                "id": "out_port", "display_name": "Output", "required": false, "type": "output", "kind": "signal",
                "gui_metadata": {"location": {"x": 0, "y": 0}}
            },
            {
                "id": "in_port", "display_name": "Input", "required": false, "type": "input", "kind": "signal",
                "gui_metadata": {"location": {"x": 10, "y": 0}}
            }
        ]);
        feedback[root]["connections"] = json!([{
            "source_component": "temperature_sensor", "source_port": "out_port",
            "destination_component": "temperature_sensor", "destination_port": "in_port",
            "line": {"midpoints": []}
        }]);
        assert_connection_document(root, &directory, &file_name, &feedback, None);
    }

    let file_name = Utf8Path::new("interface_self_connection.hxc");
    let mut interface_self = interface_document();
    interface_self["component"]["ports"][0]["type"] = json!("power-c");
    interface_self["component"]["ports"][0]["kind"] = json!("hydraulic");
    interface_self["component"]["connections"] = json!([{
        "source_component": "inlet", "source_port": "setpoint",
        "destination_component": "inlet", "destination_port": "setpoint",
        "line": {"midpoints": []}
    }]);
    assert_connection_document(
        "component",
        &directory,
        file_name,
        &interface_self,
        Some("files_connection_self"),
    );
}

#[test]
fn duplicate_connections_are_rejected_for_all_compatible_port_pairs() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "duplicate_connections");
        for (first_role, first_kind, second_role, second_kind) in [
            ("output", "signal", "input", "signal"),
            ("output", "signal", "input-multi", "signal"),
            ("input-multi", "signal", "output", "signal"),
            ("power-c", "hydraulic", "power-q", "hydraulic"),
            ("power-c-multi", "hydraulic", "power-q", "hydraulic"),
            ("power-read", "hydraulic", "power-c", "hydraulic"),
            (
                "bidirectional-signal",
                "signal",
                "bidirectional-signal",
                "signal",
            ),
            ("petri-net-c", "petri_net", "petri-net-q", "petri_net"),
            ("petri-net-c-multi", "petri_net", "petri-net-q", "petri_net"),
        ] {
            for reversed in [false, true] {
                let mut value = document(root, instances_json());
                value[root]["components"][0]["ports"] = json!([{
                    "id": "port_a", "display_name": "Port A", "required": false, "type": first_role, "kind": first_kind,
                    "gui_metadata": {"location": {"x": 0, "y": 0}}
                }]);
                value[root]["components"][1]["ports"] = json!([{
                    "id": "port_b", "display_name": "Port B", "required": false, "type": second_role, "kind": second_kind,
                    "gui_metadata": {"location": {"x": 0, "y": 0}}
                }]);
                let first = json!({
                    "source_component": "temperature_sensor", "source_port": "port_a",
                    "destination_component": "heater", "destination_port": "port_b",
                    "line": {"midpoints": []}
                });
                let second = if reversed {
                    json!({
                        "source_component": "heater", "source_port": "port_b",
                        "destination_component": "temperature_sensor", "destination_port": "port_a",
                        "line": {"midpoints": []}
                    })
                } else {
                    first.clone()
                };
                value[root]["connections"] = json!([first, second]);
                assert_connection_document(
                    root,
                    &directory,
                    &file_name,
                    &value,
                    Some("files_connection_duplicate"),
                );
            }
        }
    }
}

#[test]
fn file_connection_checks_remain_pairwise_without_graph_limits() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "pairwise_connections");
        let mut value = document(root, instances_json());
        value[root]["components"][0]["ports"] = json!([
            {
                "id": "temperature", "display_name": "Temperature", "required": false, "type": "output", "kind": "signal",
                "gui_metadata": {"location": {"x": 120, "y": 30}}
            },
            {
                "id": "second_in", "display_name": "Second input", "required": false, "type": "input", "kind": "signal",
                "gui_metadata": {"location": {"x": 0, "y": 30}}
            }
        ]);
        value[root]["connections"] = json!([
            {
                "source_component": "simulation_clock", "source_port": "time",
                "destination_component": "heater", "destination_port": "temperature_input",
                "line": {"midpoints": []}
            },
            {
                "source_component": "temperature_sensor", "source_port": "temperature",
                "destination_component": "heater", "destination_port": "temperature_input",
                "line": {"midpoints": []}
            },
            {
                "source_component": "simulation_clock", "source_port": "time",
                "destination_component": "temperature_sensor", "destination_port": "second_in",
                "line": {"midpoints": []}
            }
        ]);
        assert_connection_document(root, &directory, &file_name, &value, None);
        // The two different outputs may also share an input multiport.
        value[root]["components"][1]["ports"][0]["type"] = json!("input-multi");
        assert_connection_document(root, &directory, &file_name, &value, None);
        value[root]["components"][0]["ports"][0]["type"] = json!("unknown");
        value[root]["components"][0]["ports"][0]["kind"] = json!("unknown");
        assert_connection_document(
            root,
            &directory,
            &file_name,
            &value,
            Some("files_unknown_port_type"),
        );
    }
}

#[test]
fn port_domains_are_required_known_strings_in_definitions_and_snapshots() {
    let directory = TestDirectory::new();
    for (root, pointer) in [
        ("component", ""),
        ("component", "/components/0"),
        ("model", "/components/0"),
    ] {
        let file_name = file_name_for(root, "port_domain_schema");
        let mut original = document(root, instances_json());
        original[root].pointer_mut(pointer).unwrap()["ports"] = json!([{
            "id": "flow", "display_name": "Flow", "required": false, "type": "power-c", "kind": "hydraulic",
            "gui_metadata": {"location": {"x": 0, "y": 0}}
        }]);
        let mut missing = original.clone();
        missing[root].pointer_mut(pointer).unwrap()["ports"][0]
            .as_object_mut()
            .unwrap()
            .remove("kind");
        assert_rejected(
            root,
            &directory,
            &file_name,
            &serde_json::to_string(&missing).unwrap(),
        );
        for invalid in [
            Value::Null,
            json!("Unknown"),
            json!("empty"),
            json!(""),
            json!("Hydraulic"),
            json!("signal_input"),
            json!("signal_output"),
            json!("modelica"),
            json!({"hydraulic": null}),
            json!(["hydraulic"]),
            json!(true),
            json!(123),
        ] {
            let mut value = original.clone();
            value[root].pointer_mut(pointer).unwrap()["ports"][0]["kind"] = invalid;
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&value).unwrap(),
            );
        }
    }
}

#[test]
fn unsupported_port_types_are_rejected_in_definitions_and_snapshots() {
    let directory = TestDirectory::new();
    for (root, pointer) in [
        ("component", ""),
        ("component", "/components/0"),
        ("model", "/components/0"),
    ] {
        let file_name = file_name_for(root, "unsupported_port_types");
        for role in ["Unknown", "system"] {
            let mut value = document(root, instances_json());
            value[root].pointer_mut(pointer).unwrap()["ports"] = json!([{
                "id": "port", "display_name": "Port", "required": false, "type": role, "kind": "signal",
                "gui_metadata": {"location": {"x": 0, "y": 0}}
            }]);
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&value).unwrap(),
            );
        }
    }
}

#[test]
fn unknown_port_types_are_readable_but_fail_validation_and_writing() {
    let directory = TestDirectory::new();
    for (root, pointer) in [
        ("component", ""),
        ("component", "/components/0"),
        ("model", "/components/0"),
    ] {
        let file_name = file_name_for(root, "unknown_port_types");
        let mut value = document(root, instances_json());
        value[root].pointer_mut(pointer).unwrap()["ports"] = json!([{
            "id": "flow", "display_name": "Flow", "required": false, "type": "unknown", "kind": "unknown",
            "gui_metadata": {"location": {"x": 0, "y": 0}}
        }]);
        let text = serde_json::to_string(&value).unwrap();
        assert_loaded_with_error(
            root,
            &directory,
            &file_name,
            &text,
            "files_unknown_port_type",
        );
        let path = directory
            .path
            .join(common::format_subdir(root))
            .join(&file_name);
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
}

#[test]
fn port_types_reject_incompatible_kinds_in_definitions_and_snapshots() {
    let directory = TestDirectory::new();
    for (root, pointer) in [
        ("component", ""),
        ("component", "/components/0"),
        ("model", "/components/0"),
    ] {
        let file_name = file_name_for(root, "incompatible_ports");
        for (role, kind) in [
            ("input", "hydraulic"),
            ("output", "electric"),
            ("bidirectional-signal", "petri_net"),
            ("input-multi", "pneumatic"),
            ("power-c", "signal"),
            ("power-c-multi", "signal_2d"),
            ("power-read", "signal"),
            ("power-q", "petri_net"),
            ("power-q-multi", "petri_net"),
            ("petri-net-c", "signal"),
            ("petri-net-q", "hydraulic"),
            ("petri-net-c-multi", "signal_2d"),
            ("petri-net-q-multi", "electric"),
            ("unknown", "signal"),
            ("unknown", "hydraulic"),
            ("unknown", "petri_net"),
            ("input", "unknown"),
            ("power-c", "unknown"),
            ("petri-net-c", "unknown"),
        ] {
            let mut value = document(root, instances_json());
            value[root].pointer_mut(pointer).unwrap()["ports"] = json!([{
                "id": "port", "display_name": "Port", "required": false, "type": role, "kind": kind,
                "gui_metadata": {"location": {"x": 0, "y": 0}}
            }]);
            assert_rejected_with(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&value).unwrap(),
                "files_invalid_port_kind",
            );
        }
    }
}

#[test]
fn ports_require_sibling_arrays_of_objects_in_definitions_and_snapshots() {
    let directory = TestDirectory::new();
    let stem = "port_schema";
    for (root, pointer) in [
        ("component", ""),
        ("component", "/components/0"),
        ("model", "/components/0"),
    ] {
        let file_name = &file_name_for(root, stem);
        let original = document(root, instances_json());
        let mut missing = original.clone();
        missing[root]
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("ports");
        assert_rejected(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&missing).unwrap(),
        );
        for invalid in [
            Value::Null,
            json!({}),
            json!([null]),
            json!([["port", "input", "signal", {"location": {"x": 0, "y": 0}}]]),
        ] {
            let mut value = original.clone();
            value[root].pointer_mut(pointer).unwrap()["ports"] = invalid;
            assert_rejected(
                root,
                &directory,
                file_name,
                &serde_json::to_string(&value).unwrap(),
            );
        }
        let mut legacy = original;
        let target = legacy[root].pointer_mut(pointer).unwrap();
        target["gui_metadata"]["ports"] = target.as_object_mut().unwrap().remove("ports").unwrap();
        assert_rejected(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&legacy).unwrap(),
        );
    }
}

#[test]
fn duplicate_port_ids_are_reported_by_validate_and_rejected_on_write() {
    let directory = TestDirectory::new();
    let stem = "duplicate_ports";
    for (root, pointer) in [
        ("component", ""),
        ("component", "/components/0"),
        ("model", "/components/0"),
    ] {
        let file_name = &file_name_for(root, stem);
        let mut value = document(root, instances_json());
        let target = value[root].pointer_mut(pointer).unwrap();
        let port = json!({"id": "flow", "display_name": "Flow", "required": false, "type": "input", "kind": "signal", "gui_metadata": {"location": {"x": 0, "y": 0}}});
        target["ports"] = json!([port, port]);
        assert_loaded_with_error(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&value).unwrap(),
            "files_duplicate_port_id",
        );
    }
}

#[test]
fn snapshot_port_locations_are_capped_using_the_snapshot_dimensions() {
    let directory = TestDirectory::new();
    let stem = "snapshot_port_bounds";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        for (width, height) in [(10, 10), (100, 50), (u16::MAX, 10), (10, u16::MAX)] {
            let mut value = document(root, json!([instances_json()[0]]));
            let instance = &mut value[root]["components"][0];
            instance["gui_metadata"]["dimensions"] = json!({"width": width, "height": height});
            instance["ports"][0]["gui_metadata"]["location"] =
                json!({"x": u16::MAX, "y": u16::MAX});
            fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
            let instances = read(root, &directory.path, file_name).unwrap();
            let location = instances[0].ports()[0].gui_metadata().location();
            assert_eq!((location.x(), location.y()), (width, height));
            write(root, &directory.path, file_name).unwrap();
            assert_eq!(read(root, &directory.path, file_name).unwrap(), instances);
            value[root]["components"][0]["ports"][0]["gui_metadata"]["location"] =
                json!({"x": width, "y": height});
            let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(written, value);
        }
        for (width, height) in [(0, 0), (u16::MAX, 0), (0, u16::MAX)] {
            let mut value = document(root, json!([instances_json()[0]]));
            let instance = &mut value[root]["components"][0];
            instance["gui_metadata"]["dimensions"] = json!({"width": width, "height": height});
            instance["ports"][0]["gui_metadata"]["location"] =
                json!({"x": u16::MAX, "y": u16::MAX});
            fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
            let location = if root == "model" {
                read_model_file(&directory.path, file_name)
                    .unwrap()
                    .components()[0]
                    .ports()[0]
                    .gui_metadata()
                    .location()
            } else {
                read_component_file(&directory.path, file_name, None)
                    .unwrap()
                    .components()[0]
                    .ports()[0]
                    .gui_metadata()
                    .location()
            };
            assert_eq!((location.x(), location.y()), (width, height));
            assert_loaded_with_error(
                root,
                &directory,
                file_name,
                &serde_json::to_string(&value).unwrap(),
                "files_component_instance_dimensions_too_small",
            );
        }
    }
}

#[test]
fn component_instance_dimensions_must_be_at_least_10x10() {
    let directory = TestDirectory::new();
    let stem = "instance_minimum_dimensions";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);

        let mut valid = document(root, json!([instances_json()[0]]));
        valid[root]["components"][0]["gui_metadata"]["dimensions"] =
            json!({"width": 10, "height": 10});
        fs::write(&path, serde_json::to_string(&valid).unwrap()).unwrap();
        assert!(read(root, &directory.path, file_name).is_ok());
        assert!(write(root, &directory.path, file_name).is_ok());

        for (width, height) in [(0, 0), (9, 9), (9, 10), (10, 9)] {
            let mut invalid = document(root, json!([instances_json()[0]]));
            invalid[root]["components"][0]["gui_metadata"]["dimensions"] =
                json!({"width": width, "height": height});
            let text = serde_json::to_string(&invalid).unwrap();
            assert_loaded_with_error(
                root,
                &directory,
                file_name,
                &text,
                "files_component_instance_dimensions_too_small",
            );
            let errors = write(root, &directory.path, file_name).unwrap_err();
            assert_eq!(errors.len(), 1);
            let params = errors.first().unwrap().translate_data().message_params();
            assert_eq!(params["component"].as_str(), "temperature_sensor");
            assert_eq!(params["width"].as_str(), width.to_string());
            assert_eq!(params["height"].as_str(), height.to_string());
            assert_eq!(params["minimum"].as_str(), "10");
        }
    }
}

#[test]
fn snapshot_labels_ports_and_minimum_versions_contribute_to_instance_and_interface_hashes() {
    let directory = TestDirectory::new();
    let stem = "snapshot_port_hashes";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut value = document(root, instances_json());
        let first = value[root]["components"][0]["ports"][0].clone();
        let mut second = first.clone();
        second["id"] = json!("other");
        value[root]["components"][0]["ports"] = json!([first, second]);
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let original = read(root, &directory.path, file_name)
            .unwrap()
            .into_iter()
            .find(|item| item.id().as_str() == "temperature_sensor")
            .unwrap();
        for (pointer, replacement) in [
            ("/metadata/display-name", json!("Changed name")),
            ("/metadata/description", json!("Changed description")),
            ("/metadata/author", json!("Changed author")),
            ("/metadata/minimum-version-minor", json!(1)),
            ("/ports/0/id", json!("renamed")),
            ("/ports/0/display_name", json!("Changed port")),
            ("/ports/0/type", json!("input")),
            ("/ports/0/kind", json!("signal_nd")),
            ("/ports/0/gui_metadata/location/x", json!(119)),
            ("/ports/0/gui_metadata/location/y", json!(29)),
            ("/ports", json!([])),
            ("/ports", json!([second, first])),
        ] {
            let mut changed = value.clone();
            *changed[root]["components"][0].pointer_mut(pointer).unwrap() = replacement;
            fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
            let instance = read(root, &directory.path, file_name)
                .unwrap()
                .into_iter()
                .find(|item| item.id().as_str() == "temperature_sensor")
                .unwrap();
            assert_ne!(
                instance.interface_hash(),
                original.interface_hash(),
                "{root}{pointer}"
            );
            assert_ne!(
                instance.instance_hash(),
                original.instance_hash(),
                "{root}{pointer}"
            );
            assert_ne!(instance, original);
            assert_eq!(instance.gui_metadata(), original.gui_metadata());
            assert_eq!(instance.parameters(), original.parameters());
        }
    }
}

/// Reads the parent file's effective minimum Hrafnix version.
fn parent_minimum_version(
    root: &str,
    project_root: &Utf8Path,
    file_name: &Utf8Path,
) -> MinimumVersion {
    if root == "model" {
        read_model_file(project_root, file_name)
            .unwrap()
            .metadata()
            .minimum_version()
    } else {
        read_component_file(project_root, file_name, None)
            .unwrap()
            .metadata()
            .minimum_version()
    }
}

#[test]
fn parents_use_the_lowest_version_able_to_open_them() {
    let directory = TestDirectory::new();
    let format = MinimumVersion::new(0, 1);
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "minimum_versions");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        for (has_children, raise_child, own) in [
            (false, false, MinimumVersion::new(0, 0)),
            (false, false, format),
            (true, false, MinimumVersion::new(0, 0)),
            (true, true, MinimumVersion::new(0, 0)),
            (true, true, format),
        ] {
            let mut value = document(
                root,
                if has_children {
                    instances_json()
                } else {
                    json!([])
                },
            );
            value[root]["metadata"]["minimum-version-major"] = json!(own.major());
            value[root]["metadata"]["minimum-version-minor"] = json!(own.minor());
            if raise_child {
                value[root]["components"][1]["metadata"]["minimum-version-minor"] = json!(1);
            }
            for reverse in [false, true] {
                if reverse {
                    value[root]["components"].as_array_mut().unwrap().reverse();
                }
                fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
                assert_eq!(
                    parent_minimum_version(root, &directory.path, &file_name),
                    format
                );
                let instances = read(root, &directory.path, &file_name).unwrap();
                write(root, &directory.path, &file_name).unwrap();
                assert_eq!(read(root, &directory.path, &file_name).unwrap(), instances);
                let mut canonical = value.clone();
                canonical[root]["metadata"]["minimum-version-major"] = json!(format.major());
                canonical[root]["metadata"]["minimum-version-minor"] = json!(format.minor());
                let written: Value =
                    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
                assert_eq!(written, common::canonical_document(root, canonical));
            }
        }
    }
}

#[test]
fn children_requiring_a_newer_hrafnix_are_rejected_after_loading() {
    let directory = TestDirectory::new();
    let next_minor = MinimumVersion::new(
        MinimumVersion::CURRENT.major(),
        MinimumVersion::CURRENT.minor() + 1,
    );
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "newer_minimum_versions");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        // Saved file-level versions, even newer ones, are replaced by the derived one.
        for own in [next_minor, MinimumVersion::new(u16::MAX, u16::MAX)] {
            let mut value = document(root, instances_json());
            value[root]["metadata"]["minimum-version-major"] = json!(own.major());
            value[root]["metadata"]["minimum-version-minor"] = json!(own.minor());
            fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
            assert_eq!(
                parent_minimum_version(root, &directory.path, &file_name),
                MinimumVersion::new(0, 1)
            );
        }
        for (children, expected) in [
            ([next_minor, MinimumVersion::new(0, 0)], next_minor),
            (
                [MinimumVersion::new(1, u16::MAX), MinimumVersion::new(2, 0)],
                MinimumVersion::new(2, 0),
            ),
        ] {
            let mut value = document(root, instances_json());
            for (index, child) in children.iter().enumerate() {
                let metadata = &mut value[root]["components"][index]["metadata"];
                metadata["minimum-version-major"] = json!(child.major());
                metadata["minimum-version-minor"] = json!(child.minor());
            }
            let text = serde_json::to_string(&value).unwrap();
            fs::write(&path, &text).unwrap();
            let error = read(root, &directory.path, &file_name).unwrap_err();
            let data = error.translate_data();
            assert_eq!(data.message_key(), "files_requires_newer_hrafnix");
            assert_eq!(data.message_params()["required"], expected.to_string());
            assert_eq!(
                data.message_params()["current"],
                MinimumVersion::CURRENT.to_string()
            );
            assert_eq!(data.message_params()["path"], path.as_str());
            assert!(write(root, &directory.path, &file_name).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
    }
}

#[test]
fn registered_builtin_requirements_replace_snapshot_versions_and_propagate_to_parents() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "builtin_minimum_versions");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        for definition in registry::definitions() {
            let key = definition.key();
            for saved in [
                MinimumVersion::new(0, 0),
                MinimumVersion::new(0, 1),
                MinimumVersion::new(0, 2),
                MinimumVersion::new(2, 0),
                MinimumVersion::new(u16::MAX, u16::MAX),
            ] {
                let mut first = instances_json()[2].clone();
                first["source"] = json!({
                    "type": "builtin",
                    "plugin": key.plugin().as_str(),
                    "component_key": key.component_key().as_str(),
                    "version": key.version()
                });
                first["metadata"]["minimum-version-major"] = json!(saved.major());
                first["metadata"]["minimum-version-minor"] = json!(saved.minor());
                let mut second = instances_json()[1].clone();
                second["id"] = json!("partner");
                second["position"] = json!({"x": 200, "y": 0});
                second["ports"] = json!(
                    definition
                        .ports()
                        .iter()
                        .filter(|port| port.required())
                        .map(|port| {
                            let (port_type, kind) = compatible_partner_port(port.port_type());
                            json!({
                                "id": port.id().as_str(),
                                "display_name": port.display_name(),
                                "required": false,
                                "type": port_type,
                                "kind": kind,
                                "gui_metadata": {"location": {"x": 0, "y": 0}}
                            })
                        })
                        .collect::<Vec<_>>()
                );
                let mut value = document(root, json!([first, second]));
                value[root]["connections"] = json!(
                    definition
                        .ports()
                        .iter()
                        .filter(|port| port.required())
                        .map(|port| {
                            json!({
                                "source_component": "simulation_clock",
                                "source_port": port.id().as_str(),
                                "destination_component": "partner",
                                "destination_port": port.id().as_str(),
                                "line": {"midpoints": []}
                            })
                        })
                        .collect::<Vec<_>>()
                );
                fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
                let expected = definition.minimum_version();
                let instances = read(root, &directory.path, &file_name).unwrap();
                let clock = instances
                    .iter()
                    .find(|instance| instance.id().as_str() == "simulation_clock")
                    .unwrap();
                assert_eq!(clock.metadata().minimum_version(), expected);
                assert_eq!(clock.metadata().display_name(), definition.display_name());
                assert_eq!(clock.metadata().description(), definition.description());
                assert_eq!(clock.metadata().author(), "");
                assert_eq!(
                    clock.gui_metadata().dimensions(),
                    definition.icon().dimensions()
                );
                assert_eq!(clock.gui_metadata().icon(), &Icon::Builtin);
                assert_eq!(
                    *clock.parameters().definition(),
                    definition.parameters().into_definition()
                );
                assert_eq!(clock.ports().len(), definition.ports().len());
                for (port, defined) in clock.ports().iter().zip(definition.ports()) {
                    assert_eq!(*port.id(), defined.id());
                    assert_eq!(port.display_name(), defined.display_name());
                    assert_eq!(port.port_type(), defined.port_type());
                    assert_eq!(*port.gui_metadata(), defined.gui_metadata());
                    assert_eq!(port.required(), defined.required());
                }
                assert_eq!(
                    parent_minimum_version(root, &directory.path, &file_name),
                    expected
                );
                write(root, &directory.path, &file_name).unwrap();
                assert_eq!(read(root, &directory.path, &file_name).unwrap(), instances);
                let minimum_version = definition.minimum_version();
                value[root]["components"][0]["metadata"] = json!({
                    "display-name": definition.display_name(),
                    "description": definition.description(),
                    "author": "",
                    "minimum-version-major": minimum_version.major(),
                    "minimum-version-minor": minimum_version.minor()
                });
                value[root]["metadata"]["minimum-version-major"] = json!(expected.major());
                value[root]["metadata"]["minimum-version-minor"] = json!(expected.minor());
                let mut written: Value =
                    serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
                // Rebuilt GUI metadata, ports, parameters, variables, and constraints are checked against the registry above.
                for document in [&mut written, &mut value] {
                    for instance in document[root]["components"].as_array_mut().unwrap() {
                        instance["ports"] = Value::Null;
                        instance["gui_metadata"] = Value::Null;
                        instance["parameters"] = Value::Null;
                        instance["variables"] = Value::Null;
                        instance["constraints"] = Value::Null;
                    }
                }
                assert_eq!(written, common::canonical_document(root, value));
            }
        }
    }
}

/// Returns a single-port `(type, kind)` pair compatible with `port_type`.
fn compatible_partner_port(port_type: PortType) -> (&'static str, &'static str) {
    use hrafnix_domain::port::PortCausality;
    match port_type {
        PortType::Input(kind) | PortType::InputMulti(kind) => ("output", kind.as_str()),
        PortType::Output(kind) => ("input", kind.as_str()),
        PortType::BidirectionalSignal(kind) => ("bidirectional-signal", kind.as_str()),
        PortType::Power(kind, PortCausality::C) | PortType::PowerMulti(kind, PortCausality::C) => {
            ("power-q", kind.as_str())
        }
        PortType::Power(kind, PortCausality::Q) | PortType::PowerMulti(kind, PortCausality::Q) => {
            ("power-c", kind.as_str())
        }
        PortType::PowerRead(kind) => ("power-c", kind.as_str()),
        PortType::PetriNet(PortCausality::C) | PortType::PetriNetMulti(PortCausality::C) => {
            ("petri-net-q", "petri_net")
        }
        PortType::PetriNet(PortCausality::Q) | PortType::PetriNetMulti(PortCausality::Q) => {
            ("petri-net-c", "petri_net")
        }
        PortType::Unknown => panic!("built-in required ports cannot be unknown"),
    }
}

/// Wires each required port of `simulation_clock` and `partner` to a compatible port
/// on the other instance, preferring the same port id when available.
fn builtin_partner_connections(
    first: &hrafnix_built_in_registry::prelude::BuiltInComponentDefinition,
    second: &hrafnix_built_in_registry::prelude::BuiltInComponentDefinition,
) -> Value {
    let partner =
        |port: &hrafnix_built_in_registry::prelude::PortDefinition,
         other_ports: &[hrafnix_built_in_registry::prelude::PortDefinition]| {
            other_ports
                .iter()
                .find(|other| {
                    other.id() == port.id()
                        && hrafnix_domain::connections::can_connect(
                            port.port_type(),
                            other.port_type(),
                        )
                })
                .or_else(|| {
                    other_ports.iter().find(|other| {
                        hrafnix_domain::connections::can_connect(
                            port.port_type(),
                            other.port_type(),
                        )
                    })
                })
                .expect("built-in required ports need a compatible partner port")
                .id()
        };
    let mut pairs = BTreeSet::new();
    for (source, destination, source_ports, destination_ports) in [
        ("simulation_clock", "partner", first.ports(), second.ports()),
        ("partner", "simulation_clock", second.ports(), first.ports()),
    ] {
        for port in source_ports.iter().filter(|port| port.required()) {
            let other = partner(port, destination_ports);
            let mut pair = [(source, port.id().as_str()), (destination, other.as_str())];
            pair.sort_unstable();
            pairs.insert(pair);
        }
    }
    Value::Array(
        pairs
            .into_iter()
            .map(|[(source_component, source_port), (destination_component, destination_port)]| {
                json!({
                    "source_component": source_component, "source_port": source_port,
                    "destination_component": destination_component, "destination_port": destination_port,
                    "line": {"midpoints": []}
                })
            })
            .collect(),
    )
}

#[test]
fn registered_builtin_parameters_merge_saved_values_into_registry_definitions() {
    let directory = TestDirectory::new();
    let definition =
        registry::get(&hrafnix_keys::builtin_component_key!("signal", "gain", 1).into()).unwrap();
    let number = |description: &str, value: &str| {
        json!({
            "key": "p_gain",
            "type": "number",
            "definition": {"description": description, "default": "0", "constraint": {"type": "none"}},
            "value": value
        })
    };
    let string = json!({
        "key": "p_gain",
        "type": "string",
        "definition": {"description": "Gain", "default": ""},
        "value": "2.5"
    });
    let extra = json!({
        "key": "p_extra",
        "type": "number",
        "definition": {"description": "Extra", "default": "0", "constraint": {"type": "none"}},
        "value": "7"
    });
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "builtin_parameters");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        for (saved, expected) in [
            // Compatible saved values replace registry defaults; stale definitions do not.
            (json!([number("Stale", "2.5"), extra.clone()]), "2.5"),
            (json!([string.clone()]), "1.0"),
            (json!([]), "1.0"),
        ] {
            let mut value = document(root, json!([instances_json()[2]]));
            let instance = &mut value[root]["components"][0];
            instance["source"] = json!({
                "type": "builtin", "plugin": "signal", "component_key": "gain", "version": 1
            });
            instance["gui_metadata"]["icon"] = json!({"type": "file", "path": "gain.svg"});
            instance["parameters"] = saved;
            let mut partner = instance.clone();
            partner["id"] = json!("partner");
            partner["position"] = json!({"x": 200, "y": 0});
            value[root]["components"]
                .as_array_mut()
                .unwrap()
                .push(partner);
            value[root]["connections"] = builtin_partner_connections(definition, definition);
            fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();

            let instances = read(root, &directory.path, &file_name).unwrap();
            let parameters = instances[0].parameters();
            assert_eq!(
                *parameters.definition(),
                definition.parameters().into_definition(),
                "{root}"
            );
            assert_eq!(parameters.iter().count(), 1, "{root}");
            let Some(ItemFrozen::Number(gain)) = parameters.get("p_gain") else {
                panic!("{root}: missing p_gain");
            };
            assert_eq!(gain.value(), expected, "{root}");
            assert_eq!(instances[0].gui_metadata().icon(), &Icon::Builtin, "{root}");

            write(root, &directory.path, &file_name).unwrap();
            let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let written = &written[root]["components"][0];
            assert_eq!(written["gui_metadata"]["icon"], json!({"type": "builtin"}));
            assert_eq!(written["parameters"].as_array().unwrap().len(), 1);
            assert_eq!(written["parameters"][0]["key"], json!("p_gain"));
            assert_eq!(
                written["parameters"][0]["definition"]["description"],
                json!("Gain")
            );
            assert_eq!(written["parameters"][0]["value"], json!(expected));
            assert_eq!(read(root, &directory.path, &file_name).unwrap(), instances);
        }
    }
}

#[test]
fn file_child_snapshots_preserve_transitive_requirements_without_resolving_sources() {
    let directory = TestDirectory::new();
    let requirement = MinimumVersion::new(3, 4);
    let child_name = Utf8Path::new("child.hxc");
    let child_path = directory.create_subdir("components").join(child_name);
    let mut child = document("component", json!([instances_json()[0]]));
    child["component"]["components"][0]["metadata"]["minimum-version-major"] =
        json!(requirement.major());
    child["component"]["components"][0]["metadata"]["minimum-version-minor"] =
        json!(requirement.minor());
    fs::write(&child_path, serde_json::to_string(&child).unwrap()).unwrap();
    let error = read_component_file(&directory.path, child_name, None).unwrap_err();
    assert_eq!(
        error.translate_data().message_params()["required"],
        requirement.to_string()
    );
    fs::remove_file(&child_path).unwrap();

    for root in ["model", "component"] {
        let file_name = file_name_for(root, "transitive_minimum_version");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        let mut parent = document(root, json!([instances_json()[0]]));
        let instance = &mut parent[root]["components"][0];
        instance["source"] = json!({"type": "file", "path": child_name.as_str()});
        instance["metadata"]["minimum-version-major"] = json!(requirement.major());
        instance["metadata"]["minimum-version-minor"] = json!(requirement.minor());
        fs::write(&path, serde_json::to_string(&parent).unwrap()).unwrap();
        let error = read(root, &directory.path, &file_name).unwrap_err();
        assert_eq!(
            error.translate_data().message_key(),
            "files_requires_newer_hrafnix"
        );
        assert_eq!(
            error.translate_data().message_params()["required"],
            requirement.to_string()
        );
    }
}

#[test]
fn snapshot_minimum_versions_require_both_unsigned_integer_parts() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "invalid_minimum_versions");
        for field in ["minimum-version-major", "minimum-version-minor"] {
            let mut missing = document(root, instances_json());
            missing[root]["components"][0]["metadata"]
                .as_object_mut()
                .unwrap()
                .remove(field);
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&missing).unwrap(),
            );
            for invalid in [json!(-1), json!(65536), json!("1"), Value::Null] {
                let mut value = document(root, instances_json());
                value[root]["components"][0]["metadata"][field] = invalid;
                assert_rejected(
                    root,
                    &directory,
                    &file_name,
                    &serde_json::to_string(&value).unwrap(),
                );
            }
        }
    }
}

/// Returns the `<stem>.hxm` or `<stem>.hxc` file name for a `"model"` or `"component"` root.
fn file_name_for(root: &str, stem: &str) -> Utf8PathBuf {
    Utf8PathBuf::from(format!("{stem}.{}", common::format_extension(root)))
}

/// Reads saved instances and explicitly validates the file before returning them.
fn read(
    root: &str,
    project_root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<Vec<ComponentInstance>, Message> {
    let (components, validation) = if root == "model" {
        let file = read_model_file(project_root, file_name)?;
        (file.components().to_vec(), file.validate())
    } else {
        let file = read_component_file(project_root, file_name, None)?;
        (file.components().to_vec(), file.validate())
    };
    validation.map_err(|errors| {
        errors
            .into_iter()
            .next()
            .expect("validation failures must contain an error")
    })?;
    Ok(components)
}

/// Saves a seeded document unchanged through its public reader and writer.
fn write(
    root: &str,
    project_root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), MessageCollector> {
    if root == "model" {
        let file = read_model_file(project_root, file_name)?;
        write_model_file(&file, project_root, file_name)
    } else {
        let file = read_component_file(project_root, file_name, None)?;
        write_component_file(&file, project_root, file_name)
    }
}

/// Verifies reading succeeds but a single explicit validation error blocks writing.
fn assert_loaded_with_error(
    root: &str,
    directory: &TestDirectory,
    file_name: &Utf8Path,
    document: &str,
    message_key: &str,
) {
    assert_loaded_with_errors(root, directory, file_name, document, &[message_key]);
}

/// Verifies reading succeeds and explicit validation matches the ordered errors blocking writing.
fn assert_loaded_with_errors(
    root: &str,
    directory: &TestDirectory,
    file_name: &Utf8Path,
    document: &str,
    message_keys: &[&str],
) {
    let path = directory
        .create_subdir(common::format_subdir(root))
        .join(file_name);
    fs::write(&path, document).unwrap();
    let (errors, write_errors) = if root == "model" {
        let file = read_model_file(&directory.path, file_name).unwrap();
        let errors = file.validate().unwrap_err();
        let write_errors = write_model_file(&file, &directory.path, file_name).unwrap_err();
        (errors, write_errors)
    } else {
        let file = read_component_file(&directory.path, file_name, None).unwrap();
        let errors = file.validate().unwrap_err();
        let write_errors = write_component_file(&file, &directory.path, file_name).unwrap_err();
        (errors, write_errors)
    };
    assert!(
        errors
            .iter()
            .all(|error| error.level() == hrafnix_message::message::MessageLevel::Error)
    );
    let keys: Vec<&str> = errors
        .iter()
        .map(|error| error.translate_data().message_key().as_str())
        .collect();
    assert_eq!(keys, message_keys, "{document}");
    assert_eq!(
        write_errors,
        errors.with_file_path(&Path::new(path.as_str())),
        "{document}"
    );
}

/// Verifies JSON-schema failures retain the repository's localized diagnostics.
fn assert_rejected(root: &str, directory: &TestDirectory, file_name: &Utf8Path, document: &str) {
    let path = directory
        .create_subdir(common::format_subdir(root))
        .join(file_name);
    fs::write(&path, document).unwrap();
    let error = read(root, &directory.path, file_name).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_json_data",
        "{document}"
    );
    assert_eq!(
        error.translate_data().message_params()["path"].as_str(),
        path.as_str(),
        "{document}"
    );
    assert!(error.extra_detail().is_some(), "{document}");
}

/// Verifies post-parse validation failures report their own localized diagnostic.
fn assert_rejected_with(
    root: &str,
    directory: &TestDirectory,
    file_name: &Utf8Path,
    document: &str,
    message_key: &str,
) {
    let path = directory
        .create_subdir(common::format_subdir(root))
        .join(file_name);
    fs::write(&path, document).unwrap();
    let error = read(root, &directory.path, file_name).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        message_key,
        "{document}"
    );
}

#[test]
fn example_instances_round_trip_with_sources_snapshots_and_order() {
    let directory = TestDirectory::new();
    let stem = "instances";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let sub = directory.create_subdir(common::format_subdir(root));
        let path = sub.join(file_name);
        let document = document(root, instances_json());
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();

        let instances = read(root, &directory.path, file_name).unwrap();
        assert_eq!(
            instances
                .iter()
                .map(|instance| instance.id().as_str())
                .collect::<Vec<_>>(),
            ["heater", "simulation_clock", "temperature_sensor"]
        );
        assert_eq!(
            instances[0].source(),
            &ComponentSource::File {
                path: "heater.hxc".into(),
            }
        );
        assert_eq!(
            instances[1].source(),
            &ComponentSource::Builtin {
                key: hrafnix_keys::builtin_component_key!("builtin", "clock", 1).into(),
            }
        );
        assert_eq!(
            instances[2].source(),
            &ComponentSource::ExternalFile {
                package: ProjectPackage::new(
                    project_key!("@hrafnix/sensors").into(),
                    PackageVersion::from_parts(1, 2, 3),
                ),
                path: "temperature_sensor.hxc".into(),
            }
        );
        assert_eq!(
            instances
                .iter()
                .map(|instance| (instance.position().x(), instance.position().y()))
                .collect::<Vec<_>>(),
            [(320, 0), (0, 0), (150, 0)]
        );
        assert_eq!(instances[0].rotation(), Rotation::Degrees90);
        assert_eq!(instances[1].rotation(), Rotation::Degrees180);
        assert_eq!(instances[2].rotation(), Rotation::Degrees0);
        let power = NumberDefinition::new_with_default("Maximum power", "2000");
        assert_eq!(
            instances[0].parameters(),
            &ParameterObjectFrozen::new_with_items(
                ParameterObjectDefinition::builder()
                    .with(parameter_key!("p_maximum_power"), power.clone())
                    .finish(),
                BTreeMap::from([(
                    parameter_key!("p_maximum_power").into(),
                    ItemFrozen::Number(NumberFrozen::new(power)),
                )]),
            )
            .unwrap()
        );
        assert_eq!(
            instances[1].parameters(),
            &ParameterObjectFrozen::new(ParameterObjectDefinition::default())
        );
        let unit = UnitDefinition::new_with_default(
            "Unit",
            UnitFamilyId::Temperature,
            "u_temperature_celsius",
        );
        assert_eq!(
            instances[2].parameters(),
            &ParameterObjectFrozen::new_with_items(
                ParameterObjectDefinition::builder()
                    .with(parameter_key!("p_unit"), unit.clone())
                    .finish(),
                BTreeMap::from([(
                    parameter_key!("p_unit").into(),
                    ItemFrozen::Unit(UnitFrozen::new(unit)),
                )]),
            )
            .unwrap()
        );

        write(root, &directory.path, file_name).unwrap();

        assert_eq!(read(root, &directory.path, file_name).unwrap(), instances);
        let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, common::canonical_document(root, document));
        assert_eq!(common::entries_in(&sub), [file_name.as_str()]);
    }
}

#[test]
fn instance_rotations_round_trip_without_changing_icon_local_geometry() {
    let directory = TestDirectory::new();
    let stem = "rotations";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut document = document(root, instances_json());
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        let original = read(root, &directory.path, file_name)
            .unwrap()
            .into_iter()
            .find(|instance| instance.id().as_str() == "temperature_sensor")
            .unwrap();
        for (degrees, rotation) in [
            (0, Rotation::Degrees0),
            (44, Rotation::Degrees0),
            (45, Rotation::Degrees90),
            (90, Rotation::Degrees90),
            (135, Rotation::Degrees180),
            (180, Rotation::Degrees180),
            (225, Rotation::Degrees270),
            (270, Rotation::Degrees270),
            (315, Rotation::Degrees0),
            (360, Rotation::Degrees0),
            (65535, Rotation::Degrees0),
        ] {
            document[root]["components"][0]["rotation"] = json!(degrees);
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            let instances = read(root, &directory.path, file_name).unwrap();
            let instance = instances
                .iter()
                .find(|item| item.id().as_str() == "temperature_sensor")
                .unwrap();
            assert_eq!(instance.rotation(), rotation);
            assert_eq!(instance.position(), original.position());
            assert_eq!(instance.gui_metadata(), original.gui_metadata());
            assert_eq!(
                instance.gui_metadata().dimensions(),
                original.gui_metadata().dimensions(),
            );
            assert_eq!(
                instance.gui_metadata().icon(),
                original.gui_metadata().icon()
            );
            assert_eq!(instance.ports(), original.ports());
            assert_eq!(instance.interface_hash(), original.interface_hash());
            assert_eq!(
                instance.instance_hash() == original.instance_hash(),
                rotation == original.rotation(),
            );
            assert_eq!(instance == &original, rotation == original.rotation(),);

            write(root, &directory.path, file_name).unwrap();

            assert_eq!(read(root, &directory.path, file_name).unwrap(), instances);
            let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            document[root]["components"][0]["rotation"] = json!(rotation.degrees());
            assert_eq!(written, common::canonical_document(root, document.clone()));
        }
    }
}

#[test]
fn instance_rotations_require_sibling_unsigned_integers_and_reject_nested_rotation() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "invalid_rotation");
        let mut missing = document(root, instances_json());
        missing[root]["components"][0]
            .as_object_mut()
            .unwrap()
            .remove("rotation");
        assert_rejected(
            root,
            &directory,
            &file_name,
            &serde_json::to_string(&missing).unwrap(),
        );
        missing[root]["components"][0]["gui_metadata"]["rotation"] = json!(0);
        assert_rejected(
            root,
            &directory,
            &file_name,
            &serde_json::to_string(&missing).unwrap(),
        );
        let mut nested = document(root, instances_json());
        nested[root]["components"][0]["gui_metadata"]["rotation"] = json!(0);
        assert_rejected(
            root,
            &directory,
            &file_name,
            &serde_json::to_string(&nested).unwrap(),
        );
        for invalid in [
            json!(-1),
            json!(65536),
            json!(90.0),
            json!("90"),
            Value::Null,
            json!(true),
            json!([]),
            json!({}),
        ] {
            let mut value = document(root, instances_json());
            value[root]["components"][0]["rotation"] = invalid;
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&value).unwrap(),
            );
        }
        if root == "component" {
            let mut value = document(root, json!([]));
            value[root]["gui_metadata"]["rotation"] = json!(0);
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&value).unwrap(),
            );
            value[root]["gui_metadata"]
                .as_object_mut()
                .unwrap()
                .remove("rotation");
            value[root]["rotation"] = json!(0);
            assert_rejected(
                root,
                &directory,
                &file_name,
                &serde_json::to_string(&value).unwrap(),
            );
        }
    }
}

#[test]
fn instance_rotation_controls_canvas_overlap_bounds() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = file_name_for(root, "rotated_bounds");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(&file_name);
        let mut value = document(root, json!([instances_json()[0], instances_json()[1]]));
        value[root]["components"][0]["position"] = json!({"x": 0, "y": 0});
        value[root]["components"][0]["gui_metadata"]["dimensions"] =
            json!({"width": 100, "height": 50});
        value[root]["components"][1]["position"] = json!({"x": 40, "y": -20});
        value[root]["components"][1]["gui_metadata"]["dimensions"] =
            json!({"width": 10, "height": 10});
        value[root]["components"][1]["rotation"] = json!(0);
        for (degrees, overlaps) in [
            (0, false),
            (45, true),
            (90, true),
            (180, false),
            (225, true),
            (270, true),
            (315, false),
        ] {
            value[root]["components"][0]["rotation"] = json!(degrees);
            let text = serde_json::to_string(&value).unwrap();
            if overlaps {
                assert_loaded_with_error(
                    root,
                    &directory,
                    &file_name,
                    &text,
                    "files_canvas_overlap",
                );
            } else {
                fs::write(&path, text).unwrap();
                assert!(read(root, &directory.path, &file_name).is_ok());
                write(root, &directory.path, &file_name).unwrap();
            }
        }
    }
}

#[test]
fn loose_files_reject_package_fields() {
    let directory = TestDirectory::new();
    let stem = "loose_files";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let mut document = document(root, instances_json());
        document[root]["components"][1]["source"]["package"] = Value::Null;
        assert_rejected(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&document).unwrap(),
        );
    }
}

#[test]
fn instance_conversion_errors_propagate_from_both_readers() {
    let directory = TestDirectory::new();
    let stem = "invalid_fields";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let document = document(root, instances_json());
        let mut invalid_id = document.clone();
        invalid_id[root]["components"][0]["id"] = json!("");
        assert_rejected_with(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&invalid_id).unwrap(),
            "keys_identifier_empty",
        );
        let mut duplicate_id = document.clone();
        duplicate_id[root]["components"][2]["id"] = json!("temperature_sensor");
        assert_loaded_with_error(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&duplicate_id).unwrap(),
            "files_duplicate_component_id",
        );
        let mut duplicate_parameter = document.clone();
        duplicate_parameter[root]["components"][0]["parameters"] = json!([
            document[root]["components"][0]["parameters"][0],
            document[root]["components"][0]["parameters"][0]
        ]);
        assert_rejected_with(
            root,
            &directory,
            file_name,
            &serde_json::to_string(&duplicate_parameter).unwrap(),
            "files_duplicate_parameter_key",
        );
    }
}

#[test]
fn duplicate_fields_are_rejected_without_losing_raw_json_entries() {
    let directory = TestDirectory::new();
    let stem = "duplicates";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let value = document(root, instances_json());
        let document = serde_json::to_string(&value).unwrap();
        for (pointer, field) in [
            (format!("/{root}"), "components"),
            (format!("/{root}/components/0"), "id"),
            (format!("/{root}/components/0/metadata"), "description"),
            (format!("/{root}/components/0/metadata"), "author"),
            (format!("/{root}/components/0"), "required_port_groups"),
            (format!("/{root}/components/0"), "ports"),
            (format!("/{root}/components/0"), "metadata"),
            (format!("/{root}/components/0/metadata"), "display-name"),
            (
                format!("/{root}/components/0/metadata"),
                "minimum-version-major",
            ),
            (
                format!("/{root}/components/0/metadata"),
                "minimum-version-minor",
            ),
            (format!("/{root}/components/0"), "rotation"),
        ] {
            let object = value.pointer(&pointer).unwrap();
            let original = serde_json::to_string(object).unwrap();
            let duplicate = format!(
                "{},\"{field}\":{}}}",
                original.strip_suffix('}').unwrap(),
                object[field]
            );
            let invalid = document.replacen(&original, &duplicate, 1);
            assert_ne!(invalid, document);
            assert_rejected(root, &directory, file_name, &invalid);
        }
    }
}

#[test]
fn embedded_map_parameter_schema_errors_propagate_from_both_readers() {
    let directory = TestDirectory::new();
    let stem = "map_parameters";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        let mut document = document(root, instances_json());
        document[root]["components"][0]["parameters"] = json!([{
            "key": "p_labels",
            "type": "map",
            "definition": {
                "description": "Labels",
                "items": [{"key": "name", "type": "string", "description": "", "default": ""}],
                "default": null
            },
            "value": {"first": ["sample"]}
        }]);
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        let instances = read(root, &directory.path, file_name).unwrap();
        write(root, &directory.path, file_name).unwrap();
        assert_eq!(read(root, &directory.path, file_name).unwrap(), instances);
        let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, common::canonical_document(root, document.clone()));
        for invalid in [json!({"first": []}), json!({"first": ["sample", "extra"]})] {
            document[root]["components"][0]["parameters"][0]["value"] = invalid;
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            let error = read(root, &directory.path, file_name).unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "datastore_schema_mismatch"
            );
        }
    }
}

#[test]
fn snapshot_expressions_parameter_order_and_unresolved_provenance_are_preserved() {
    let directory = TestDirectory::new();
    let stem = "snapshot";
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let sub = directory.create_subdir(common::format_subdir(root));
        let path = sub.join(file_name);
        let mut document = document(root, instances_json());
        document[root]["components"][0]["source"] = json!({
            "type": "external_file",
            "package": {"name": "@missing/component", "version": {"major": u16::MAX, "minor": 0, "patch": 1}},
            "path": "missing.hxc"
        });
        document[root]["components"][2]["source"] = json!({
            "type": "builtin", "plugin": "unknown", "component_key": "builtin", "version": u32::MAX
        });
        document[root]["components"][0]["position"] = json!({"x": i32::MIN, "y": i32::MAX});
        document[root]["components"][0]["parameters"] = json!([
            {
                "key": "p_z",
                "type": "string",
                "definition": {"description": "Z", "default": "\"default\""},
                "value": "\"unevaluated\" + p_a"
            },
            {
                "key": "p_a",
                "type": "number",
                "definition": {"description": "A", "default": "42", "constraint": {"type": "none"}},
                "value": "10 * 2"
            }
        ]);
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        let instances = read(root, &directory.path, file_name).unwrap();
        let sensor = instances
            .iter()
            .find(|instance| instance.id().as_str() == "temperature_sensor")
            .unwrap();
        assert_eq!(
            (sensor.position().x(), sensor.position().y()),
            (i32::MIN, i32::MAX)
        );
        assert_eq!(
            sensor
                .parameters()
                .ordered_iter()
                .map(|(key, _)| key.as_str())
                .collect::<Vec<_>>(),
            ["p_z", "p_a"]
        );

        write(root, &directory.path, file_name).unwrap();

        assert_eq!(read(root, &directory.path, file_name).unwrap(), instances);
        let written: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, common::canonical_document(root, document));
        assert_eq!(common::entries_in(&sub), [file_name.as_str()]);
    }
}

#[test]
fn component_source_paths_must_be_direct_component_files() {
    let directory = TestDirectory::new();
    let stem = "source_paths";

    // Paths must be rejected identically on every platform.
    let invalid_paths = [
        "",
        ".",
        "./",
        "..",
        "./component.hxc",
        "components/component.hxc",
        "models/component.hxc",
        "sub/component.hxc",
        "sub/../component.hxc",
        "component.hxc/",
        "component.hxc/.",
        "../missing.hxc",
        "/component.hxc",
        r"sub\component.hxc",
        r"..\missing.hxc",
        "C:component.hxc",
        r"C:\abs\component.hxc",
        r"\\server\share\component.hxc",
        "component",
        "component.hxm",
        "sensor.json",
        "Component.hxc",
        "-component.hxc",
        "component.hxc.hxc",
    ];

    for root in ["model", "component"] {
        let file_name = &file_name_for(root, stem);
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        for bad_path in &invalid_paths {
            let mut document = document(root, instances_json());
            document[root]["components"][0]["source"] = json!({
                "type": "external_file",
                "package": {"name": "@example/pkg", "version": {"major": 1, "minor": 0, "patch": 0}},
                "path": bad_path
            });
            document[root]["components"][1]["source"] = json!({
                "type": "file",
                "path": bad_path
            });
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();

            // Files remain readable for repair, while validate and write reject invalid paths.
            let errors = write(root, &directory.path, file_name).unwrap_err();
            assert_eq!(errors.len(), 2, "{root} {bad_path:?}: {errors:?}");
            for error in errors {
                assert_eq!(error.level(), hrafnix_message::message::MessageLevel::Error);
                assert_eq!(
                    error.translate_data().message_key().as_str(),
                    "files_invalid_component_source_path"
                );
                assert_eq!(
                    error.translate_data().message_params()["path"].as_str(),
                    *bad_path
                );
            }
        }

        for good_path in ["component.hxc", "sensor_2.hxc", "my-component.hxc"] {
            let mut document = document(root, instances_json());
            document[root]["components"][0]["source"] = json!({
                "type": "external_file",
                "package": {"name": "@example/pkg", "version": {"major": 1, "minor": 0, "patch": 0}},
                "path": good_path
            });
            document[root]["components"][1]["source"] = json!({
                "type": "file",
                "path": good_path
            });
            fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
            assert_eq!(
                write(root, &directory.path, file_name),
                Ok(()),
                "{root} {good_path:?}"
            );
        }
    }
}

#[test]
fn instance_icon_paths_must_be_direct_icon_files() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, "icon_paths");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);
        for invalid in [
            "",
            "../icons/sensor.svg",
            "icons/sensor.svg",
            "/sensor.svg",
            "sensor.jpg",
        ] {
            let mut document = document(root, instances_json());
            document[root]["components"][0]["gui_metadata"]["icon"] =
                json!({"type": "file", "path": invalid});
            let original = serde_json::to_string(&document).unwrap();
            fs::write(&path, &original).unwrap();

            // Invalid paths are retained on read so the file can be repaired.
            let error = read(root, &directory.path, file_name).unwrap_err();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_invalid_component_instance_icon_path",
                "{root}: {invalid}"
            );
            let params = error.translate_data().message_params();
            assert_eq!(params["component"].as_str(), "temperature_sensor");
            assert_eq!(params["path"].as_str(), invalid);

            let errors = write(root, &directory.path, file_name).unwrap_err();
            assert_eq!(
                errors,
                MessageCollector::from(error).with_file_path(&Path::new(path.as_str())),
                "{root}: {invalid}"
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), original, "{root}");
        }
    }
}

#[test]
fn builtin_instance_icons_require_builtin_sources() {
    let directory = TestDirectory::new();
    for root in ["model", "component"] {
        let file_name = &file_name_for(root, "builtin_icons");
        let path = directory
            .create_subdir(common::format_subdir(root))
            .join(file_name);

        // The fixture's built-in clock already pairs a built-in icon with a built-in source.
        let document = document(root, instances_json());
        assert_eq!(
            document[root]["components"][2]["gui_metadata"]["icon"],
            json!({"type": "builtin"})
        );
        fs::write(&path, serde_json::to_string(&document).unwrap()).unwrap();
        assert_eq!(write(root, &directory.path, file_name), Ok(()), "{root}");

        let mut document = document;
        for index in [0, 1] {
            document[root]["components"][index]["gui_metadata"]["icon"] =
                json!({"type": "builtin"});
        }
        let original = serde_json::to_string(&document).unwrap();
        fs::write(&path, &original).unwrap();

        let errors = write(root, &directory.path, file_name).unwrap_err();
        assert_eq!(errors.len(), 2, "{root}: {errors:?}");
        for (error, component) in errors.iter().zip(["heater", "temperature_sensor"]) {
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_component_instance_builtin_icon",
                "{root}"
            );
            assert_eq!(
                error.translate_data().message_params()["component"].as_str(),
                component,
                "{root}"
            );
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), original, "{root}");
    }
}
