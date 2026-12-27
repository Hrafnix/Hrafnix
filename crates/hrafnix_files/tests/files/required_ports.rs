//! Required-port declarations, boundary inheritance, and alternative connections.

use super::common::{TestDirectory, instances_json};
use super::component_instances::{document, interface_document};
use camino::Utf8Path;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::port::Port;
use hrafnix_files::formats::component::{read_component_file, write_component_file};
use hrafnix_files::formats::model::{read_model_file, write_model_file};
use hrafnix_keys::PortKey;
use hrafnix_shareable_string::SharedStringStore;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;

/// A required input exposed through two alternative interface ports.
fn requirement_document() -> Value {
    let mut value = interface_document();
    let component = &mut value["component"];
    component["components"] = json!([instances_json()[1]]);
    component["components"][0]["ports"][0]["required"] = json!(true);
    component["ports"] = json!([
        {"id":"setpoint","display_name":"Setpoint","required":true,"type":"input","kind":"signal","gui_metadata":{"location":{"x":0,"y":25}}},
        {"id":"alternative","display_name":"Alternative","required":true,"type":"input","kind":"signal","gui_metadata":{"location":{"x":0,"y":0}}}
    ]);
    component["interface_components"] = json!([
        {"id":"inlet","port":"setpoint","position":{"x":-100,"y":25},"rotation":0},
        {"id":"alternate","port":"alternative","position":{"x":-200,"y":25},"rotation":0}
    ]);
    component["connections"] = json!([
        {"source_component":"inlet","source_port":"setpoint","destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}},
        {"source_component":"alternate","source_port":"alternative","destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}}
    ]);
    value
}

/// Exposes each required snapshot port through its own interface component.
fn grouped_requirement_document(groups: &[Vec<String>]) -> Value {
    let keys: BTreeSet<_> = groups.iter().flatten().collect();
    let ports: Vec<_> = keys
        .iter()
        .map(|key| {
            json!({
                "id":key,"display_name":key,"required":true,"type":"input","kind":"signal",
                "gui_metadata":{"location":{"x":0,"y":0}}
            })
        })
        .collect();
    let mut value = document("component", json!([instances_json()[1]]));
    value["component"]["ports"] = json!(ports);
    value["component"]["components"][0]["ports"] = value["component"]["ports"].clone();
    value["component"]["components"][0]["required_port_groups"] = json!(groups);
    value["component"]["interface_components"] = json!(
        keys.iter()
            .enumerate()
            .map(|(index, key)| json!({
                "id":format!("interface_{index}"),"port":key,
                "position":{"x":-100,"y":i32::try_from(index).unwrap() * 50},"rotation":0
            }))
            .collect::<Vec<_>>()
    );
    value["component"]["connections"] = json!(
        keys.iter()
            .enumerate()
            .map(|(index, key)| json!({
                "source_component":format!("interface_{index}"),"source_port":key,
                "destination_component":"heater","destination_port":key,"line":{"midpoints":[]}
            }))
            .collect::<Vec<_>>()
    );
    value
}

/// Overwrites the saved `required` flags of the component's own ports in order.
fn set_component_ports_required(value: &mut Value, required: &[bool]) {
    for (port, required) in value["component"]["ports"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(required)
    {
        port["required"] = json!(required);
    }
}

/// Reads a component without implicitly running semantic validation.
fn load_component(directory: &TestDirectory, value: &Value) -> ComponentFile {
    let path = directory
        .create_subdir("components")
        .join("requirements.hxc");
    fs::write(path, serde_json::to_string(value).unwrap()).unwrap();
    read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None).unwrap()
}

/// Copies the component's saved port flags and derived alternatives into a parent instance.
fn parent_document(component: &ComponentFile, value: &Value) -> Value {
    let mut instance = instances_json()[1].clone();
    instance["id"] = json!("composite");
    instance["source"] = json!({"type":"file","path":"requirements.hxc"});
    instance["ports"] = value["component"]["ports"].clone();
    for port in instance["ports"].as_array_mut().unwrap() {
        port["required"] = json!(
            component
                .ports()
                .iter()
                .find(|item| item.id().as_str() == port["id"].as_str().unwrap())
                .unwrap()
                .required()
        );
    }
    instance["required_port_groups"] = json!(
        component
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    );
    document("model", json!([instance, instances_json()[0]]))
}

#[test]
fn boundary_aliases_inherit_requirements_and_any_one_connection_satisfies_them() {
    let directory = TestDirectory::new();
    let value = requirement_document();
    let component = load_component(&directory, &value);
    assert_eq!(component.validate(), Ok(()));
    assert!(component.ports().iter().all(Port::required));
    assert_eq!(
        component
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec!["alternative", "setpoint"]]
    );
    write_component_file(
        &component,
        &directory.path,
        Utf8Path::new("requirements.hxc"),
    )
    .unwrap();
    let reloaded =
        read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None).unwrap();
    assert_eq!(reloaded, component);
    let parent = parent_document(&component, &value);
    fs::remove_file(directory.path.join("components/requirements.hxc")).unwrap();
    let path = directory.create_subdir("models").join("parent.hxm");
    for connected in [
        vec![],
        vec!["setpoint"],
        vec!["alternative"],
        vec!["setpoint", "alternative"],
    ] {
        let mut value = parent.clone();
        value["model"]["connections"] = json!(
            connected
                .iter()
                .map(|port| json!({
                    "source_component":"temperature_sensor","source_port":"temperature",
                    "destination_component":"composite","destination_port":port,"line":{"midpoints":[]}
                }))
                .collect::<Vec<_>>()
        );
        let text = serde_json::to_string(&value).unwrap();
        fs::write(&path, &text).unwrap();
        let mut file = read_model_file(&directory.path, Utf8Path::new("parent.hxm")).unwrap();
        if connected.is_empty() {
            let errors = file.validate().unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(
                errors.first().unwrap().translate_data().message_key(),
                "files_required_ports_unconnected"
            );
            write_model_file(&file, &directory.path, Utf8Path::new("parent.hxm")).unwrap();
            let reloaded = read_model_file(&directory.path, Utf8Path::new("parent.hxm")).unwrap();
            assert_eq!(reloaded, file);
            assert_eq!(reloaded.validate().unwrap_err(), errors);
        } else {
            assert_eq!(file.validate(), Ok(()));
            let hash = file.file_hash();
            file.launder(&SharedStringStore::new());
            assert_eq!(file.file_hash(), hash);
            write_model_file(&file, &directory.path, Utf8Path::new("parent.hxm")).unwrap();
            assert_eq!(
                read_model_file(&directory.path, Utf8Path::new("parent.hxm")).unwrap(),
                file
            );
        }
    }
}

#[test]
fn internally_satisfied_requirements_do_not_require_external_connections() {
    let directory = TestDirectory::new();
    let original = load_component(&directory, &requirement_document());
    let mut value = requirement_document();
    value["component"]["components"]
        .as_array_mut()
        .unwrap()
        .push(instances_json()[0].clone());
    value["component"]["connections"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "source_component":"temperature_sensor","source_port":"temperature",
            "destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}
        }));
    set_component_ports_required(&mut value, &[false, false]);
    let component = load_component(&directory, &value);
    assert_eq!(component.validate(), Ok(()));
    assert_eq!(component.required_port_groups(), Vec::<Vec<PortKey>>::new());
    assert!(component.ports().iter().all(|port| !port.required()));
    assert_ne!(component.interface_hash(), original.interface_hash());
}

#[test]
fn signal_output_boundaries_do_not_inherit_input_requirements() {
    let directory = TestDirectory::new();
    let mut value = requirement_document();
    value["component"]["ports"][1]["type"] = json!("output");
    set_component_ports_required(&mut value, &[true, false]);
    value["component"]["connections"] = json!([
        {"source_component":"inlet","source_port":"setpoint","destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}},
        {"source_component":"inlet","source_port":"setpoint","destination_component":"alternate","destination_port":"alternative","line":{"midpoints":[]}}
    ]);
    let component = load_component(&directory, &value);
    assert_eq!(component.validate(), Ok(()));
    assert!(component.ports()[0].required());
    assert!(!component.ports()[1].required());
    assert_eq!(
        component.required_port_groups()[0]
            .iter()
            .map(PortKey::as_str)
            .collect::<Vec<_>>(),
        ["setpoint"]
    );
}

#[test]
fn nested_snapshots_propagate_requirements_through_aliases_without_resolving_files() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let instance = parent_document(&inner, &inner_value)["model"]["components"][0].clone();
    let mut outer = document("component", json!([instance]));
    outer["component"]["ports"] = json!([{
        "id":"outer","display_name":"Outer","required":true,"type":"input","kind":"signal",
        "gui_metadata":{"location":{"x":0,"y":0}}
    }]);
    outer["component"]["interface_components"] = json!([{
        "id":"inlet","port":"outer","position":{"x":-100,"y":0},"rotation":0
    }]);
    outer["component"]["connections"] = json!([{
        "source_component":"inlet","source_port":"outer","destination_component":"composite",
        "destination_port":"alternative","line":{"midpoints":[]}
    }]);
    let outer = load_component(&directory, &outer);
    assert_eq!(outer.validate(), Ok(()));
    assert!(outer.ports()[0].required());
    assert_eq!(outer.required_port_groups()[0][0].as_str(), "outer");
}

#[test]
fn invalid_connections_and_alias_only_loops_cannot_satisfy_requirements() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let original = parent_document(&inner, &inner_value);
    let path = directory.create_subdir("models").join("invalid.hxm");
    for (component, port, kind) in [
        ("missing", "temperature", "signal"),
        ("temperature_sensor", "missing", "signal"),
        ("temperature_sensor", "temperature", "signal_nd"),
        ("composite", "alternative", "signal"),
    ] {
        let mut value = original.clone();
        value["model"]["components"][1]["ports"][0]["kind"] = json!(kind);
        value["model"]["connections"] = json!([{
            "source_component":component,"source_port":port,
            "destination_component":"composite","destination_port":"setpoint","line":{"midpoints":[]}
        }]);
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let file = read_model_file(&directory.path, Utf8Path::new("invalid.hxm")).unwrap();
        assert!(file.validate().unwrap_err().iter().any(
            |error| error.translate_data().message_key() == "files_required_ports_unconnected"
        ));
    }
    let mut value = original;
    for port in value["model"]["components"][0]["ports"]
        .as_array_mut()
        .unwrap()
    {
        port["type"] = json!("bidirectional-signal");
        port["kind"] = json!("signal");
    }
    value["model"]["connections"] = json!([{
        "source_component":"composite","source_port":"alternative",
        "destination_component":"composite","destination_port":"setpoint","line":{"midpoints":[]}
    }]);
    fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
    let errors = read_model_file(&directory.path, Utf8Path::new("invalid.hxm"))
        .unwrap()
        .validate()
        .unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.first().unwrap().translate_data().message_key(),
        "files_required_ports_unconnected"
    );
}

#[test]
fn requirement_groups_are_validated_and_change_snapshot_hashes() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let original = parent_document(&inner, &inner_value);
    let path = directory.create_subdir("models").join("groups.hxm");
    fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
    let baseline = read_model_file(&directory.path, Utf8Path::new("groups.hxm")).unwrap();
    for groups in [
        json!([[]]),
        json!([["missing"]]),
        json!([["setpoint", "setpoint"]]),
        json!([["setpoint", "alternative"], ["alternative", "setpoint"]]),
        json!([["setpoint", "alternative"], ["setpoint"]]),
    ] {
        let mut value = original.clone();
        value["model"]["components"][0]["required_port_groups"] = groups;
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let file = read_model_file(&directory.path, Utf8Path::new("groups.hxm")).unwrap();
        let errors = file.validate().unwrap_err();
        let invalid = errors
            .iter()
            .find(|error| {
                error.translate_data().message_key() == "files_invalid_required_port_group"
            })
            .unwrap();
        if value["model"]["components"][0]["required_port_groups"] == json!([[]]) {
            assert_eq!(invalid.translate_data().message_params()["ports"], "[]");
        }
    }
    let mut changed = original;
    changed["model"]["components"][0]["required_port_groups"] = json!([]);
    fs::write(&path, serde_json::to_string(&changed).unwrap()).unwrap();
    let changed = read_model_file(&directory.path, Utf8Path::new("groups.hxm")).unwrap();
    assert_ne!(changed.file_hash(), baseline.file_hash());
    assert_ne!(
        changed.components()[0].interface_hash(),
        baseline.components()[0].interface_hash()
    );
    assert_eq!(changed.validate().unwrap_err().len(), 2);
}

#[test]
fn independent_singleton_snapshot_groups_are_inherited_at_scale() {
    let directory = TestDirectory::new();
    let groups: Vec<_> = (0..10_000)
        .map(|index| vec![format!("port_{index:05}")])
        .collect();
    let value = grouped_requirement_document(&groups);
    let component = load_component(&directory, &value);
    assert_eq!(component.required_port_groups().len(), 10_000);
    assert_eq!(
        component.required_port_groups(),
        component.components()[0].required_port_groups()
    );
    assert_eq!(component.validate(), Ok(()));
}

#[test]
fn independent_mixed_size_snapshot_groups_are_inherited_at_scale() {
    let directory = TestDirectory::new();
    let groups: Vec<_> = (0..5_000)
        .map(|index| vec![format!("single_{index:04}")])
        .chain(
            (0..5_000)
                .map(|index| vec![format!("pair_{index:04}_a"), format!("pair_{index:04}_b")]),
        )
        .collect();
    let value = grouped_requirement_document(&groups);
    let component = load_component(&directory, &value);
    assert_eq!(component.required_port_groups().len(), 10_000);
    assert_eq!(
        component.required_port_groups(),
        component.components()[0].required_port_groups()
    );
    assert_eq!(component.validate(), Ok(()));
}

#[test]
fn requirements_sharing_one_network_inherit_one_alias_group_at_scale() {
    let directory = TestDirectory::new();
    let groups: Vec<_> = (0..10_000)
        .map(|index| vec![format!("port_{index:05}")])
        .collect();
    let mut value = grouped_requirement_document(&groups);
    // Joins every exposed alias and every nested requirement into one network.
    let connection = |interface: usize, port: usize| {
        json!({
            "source_component":format!("interface_{interface}"),
            "source_port":format!("port_{interface:05}"),
            "destination_component":"heater","destination_port":format!("port_{port:05}"),"line":{"midpoints":[]}
        })
    };
    value["component"]["connections"] = json!(
        (0..groups.len())
            .map(|index| connection(0, index))
            .chain((1..groups.len()).map(|index| connection(index, 0)))
            .collect::<Vec<_>>()
    );
    let component = load_component(&directory, &value);
    assert_eq!(component.required_port_groups().len(), 1);
    assert_eq!(component.required_port_groups()[0].len(), 10_000);
    assert_eq!(component.validate(), Ok(()));
}

#[test]
fn requirements_with_disconnected_alternatives_share_inherited_aliases_at_scale() {
    let directory = TestDirectory::new();
    let groups: Vec<_> = (0..10_000)
        .map(|index| vec!["shared".to_owned(), format!("port_{index:05}")])
        .collect();
    for role in ["input", "input-multi"] {
        let mut value = grouped_requirement_document(&groups);
        for port in value["component"]["components"][0]["ports"]
            .as_array_mut()
            .unwrap()
        {
            port["type"] = json!(role);
        }
        for connection in value["component"]["connections"].as_array_mut().unwrap() {
            connection["destination_port"] = json!("shared");
        }
        let component = load_component(&directory, &value);
        assert_eq!(component.required_port_groups().len(), 1);
        assert_eq!(
            component.required_port_groups()[0],
            component
                .ports()
                .iter()
                .map(|port| port.id().clone())
                .collect::<Vec<_>>()
        );
        assert!(component.ports().iter().all(Port::required));
        assert_eq!(component.validate(), Ok(()));
        write_component_file(
            &component,
            &directory.path,
            Utf8Path::new("requirements.hxc"),
        )
        .unwrap();
        assert_eq!(
            read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None).unwrap(),
            component
        );
    }
}

#[test]
fn shared_alias_expansion_is_rejected_before_it_exhausts_memory() {
    let directory = TestDirectory::new();
    let groups: Vec<_> = (0..1_100)
        .map(|index| vec!["shared".to_owned(), format!("port_{index:05}")])
        .collect();
    let mut value = grouped_requirement_document(&groups);
    for index in 1..groups.len() {
        let id = format!("alias_{index:05}");
        let interface = format!("alias_interface_{index:05}");
        value["component"]["ports"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id":id,"display_name":id,"required":false,"type":"input","kind":"signal",
                "gui_metadata":{"location":{"x":0,"y":0}}
            }));
        value["component"]["interface_components"].as_array_mut().unwrap().push(json!({
            "id":interface,"port":id,"position":{"x":-300,"y":i32::try_from(index).unwrap() * 50},
            "rotation":0
        }));
        value["component"]["connections"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "source_component":interface,"source_port":id,"destination_component":"heater",
                "destination_port":"shared","line":{"midpoints":[]}
            }));
    }
    let path = directory
        .create_subdir("components")
        .join("requirements.hxc");
    fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
    let error =
        read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None).unwrap_err();
    assert_eq!(
        error.translate_data().message_key(),
        "files_required_port_expansion_limit"
    );
    assert_eq!(error.translate_data().message_params()["limit"], "1000000");
}

#[test]
fn overlapping_and_independent_groups_of_different_sizes_are_preserved() {
    let directory = TestDirectory::new();
    let groups: Vec<Vec<String>> =
        serde_json::from_value(json!([["p1", "p2"], ["p2", "p3", "p4"], ["p5"]])).unwrap();
    let component = load_component(&directory, &grouped_requirement_document(&groups));
    assert_eq!(component.validate(), Ok(()));
    assert_eq!(
        component.required_port_groups(),
        component.components()[0].required_port_groups()
    );
}

#[test]
fn repeated_snapshot_groups_are_diagnosed_and_inherited_once_at_scale() {
    let directory = TestDirectory::new();
    for keys in [vec!["p1"], vec!["p1", "p2"]] {
        let group: Vec<_> = keys.iter().map(|key| (*key).to_owned()).collect();
        let groups = vec![group; 10_000];
        let component = load_component(&directory, &grouped_requirement_document(&groups));
        assert_eq!(
            component.required_port_groups(),
            &[keys
                .iter()
                .map(|key| PortKey::new((*key).into()).unwrap())
                .collect::<Vec<_>>()]
        );
        let errors = component.validate().unwrap_err();
        assert_eq!(errors.len(), 1);
        let error = errors.first().unwrap();
        assert_eq!(error.occurrence_count(), 9_999);
        assert_eq!(
            error.translate_data().message_key(),
            "files_invalid_required_port_group"
        );
        assert_eq!(
            error.translate_data().message_params()["ports"],
            keys.join(", ")
        );
    }
}

#[test]
fn repeated_copies_and_every_subset_and_superset_group_are_rejected() {
    let directory = TestDirectory::new();
    for (groups, expected_occurrences) in [
        (json!([["p1"], ["p1"]]), 1),
        (json!([["p1"], ["p1"], ["p1"]]), 2),
        (json!([["p1", "p2"], ["p2", "p1"]]), 1),
        (json!([["p1"], ["p1", "p2"]]), 2),
        (json!([["p1"], ["p1"], ["p1", "p2"]]), 3),
        (json!([["p1"], ["p1", "p2"], ["p1", "p2"]]), 3),
        (json!([["p1"], ["p1"], ["p1", "p2"], ["p2", "p1"]]), 4),
        (json!([["p1"], ["p1", "p2"], ["p1", "p2", "p3"]]), 3),
    ] {
        let groups: Vec<Vec<String>> = serde_json::from_value(groups).unwrap();
        let component = load_component(&directory, &grouped_requirement_document(&groups));
        let errors = component.validate().unwrap_err();
        assert_eq!(
            errors
                .iter()
                .map(hrafnix_message::message::Message::occurrence_count)
                .sum::<u64>(),
            expected_occurrences,
            "{groups:?}"
        );
        assert!(errors.iter().all(
            |error| error.translate_data().message_key() == "files_invalid_required_port_group"
        ));
    }
}

#[test]
fn nested_groups_apply_only_the_contained_group_without_cascading_errors() {
    let directory = TestDirectory::new();
    let groups: Vec<Vec<String>> =
        serde_json::from_value(json!([["p1"], ["p1", "p2"], ["p1", "p2", "p3"]])).unwrap();
    let mut value = grouped_requirement_document(&groups);
    value["component"]["connections"] = json!([value["component"]["connections"][0]]);
    let component = load_component(&directory, &value);
    assert_eq!(
        component.required_port_groups(),
        &[vec![PortKey::new("p1".into()).unwrap()]]
    );
    let errors = component.validate().unwrap_err();
    assert_eq!(errors.len(), 3);
    assert!(
        errors.iter().all(
            |error| error.translate_data().message_key() == "files_invalid_required_port_group"
        )
    );
}

#[test]
fn exposed_multiports_do_not_inherit_requirements() {
    let directory = TestDirectory::new();
    let mut value = requirement_document();
    let component = &mut value["component"];
    component["ports"][0]["type"] = json!("power-c-multi");
    component["ports"][1]["type"] = json!("power-c");
    for port in component["ports"].as_array_mut().unwrap() {
        port["kind"] = json!("hydraulic");
    }
    let nested = &mut component["components"][0]["ports"][0];
    nested["type"] = json!("power-c-multi");
    nested["kind"] = json!("hydraulic");
    let component = load_component(&directory, &value);
    assert_eq!(
        component.required_port_groups(),
        &[vec![PortKey::new("alternative".into()).unwrap()]]
    );
    assert_eq!(
        component
            .ports()
            .iter()
            .map(|port| (port.id().as_str(), port.required()))
            .collect::<Vec<_>>(),
        [("setpoint", false), ("alternative", true)]
    );
    let errors = component.validate().unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.first().unwrap().translate_data().message_key(),
        "files_component_multi_port"
    );
}

#[test]
fn required_snapshot_fields_and_group_members_are_checked() {
    let directory = TestDirectory::new();
    let value = requirement_document();
    let component = load_component(&directory, &value);
    let original = parent_document(&component, &value);
    let path = directory.create_subdir("models").join("groups.hxm");
    for (field, invalid) in [("required", json!(null)), ("required", json!("true"))] {
        let mut value = original.clone();
        value["model"]["components"][0]["ports"][0][field] = invalid;
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        assert_eq!(
            read_model_file(&directory.path, Utf8Path::new("groups.hxm"))
                .unwrap_err()
                .translate_data()
                .message_key(),
            "files_json_data"
        );
    }
    for (field, invalid) in [("required", json!(false)), ("type", json!("output"))] {
        let mut value = original.clone();
        value["model"]["components"][0]["ports"][0][field] = invalid;
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let file = read_model_file(&directory.path, Utf8Path::new("groups.hxm")).unwrap();
        assert!(file.validate().unwrap_err().iter().any(
            |error| error.translate_data().message_key() == "files_invalid_required_port_group"
        ));
    }
    let mut missing = original.clone();
    missing["model"]["components"][0]
        .as_object_mut()
        .unwrap()
        .remove("required_port_groups");
    fs::write(&path, serde_json::to_string(&missing).unwrap()).unwrap();
    assert_eq!(
        read_model_file(&directory.path, Utf8Path::new("groups.hxm"))
            .unwrap_err()
            .translate_data()
            .message_key(),
        "files_json_data"
    );
    missing = original.clone();
    missing["model"]["components"][0]["ports"][0]
        .as_object_mut()
        .unwrap()
        .remove("required");
    fs::write(&path, serde_json::to_string(&missing).unwrap()).unwrap();
    assert_eq!(
        read_model_file(&directory.path, Utf8Path::new("groups.hxm"))
            .unwrap_err()
            .translate_data()
            .message_key(),
        "files_json_data"
    );
    for invalid in [json!(null), json!(true), json!(["setpoint"]), json!([[1]])] {
        let mut value = original.clone();
        value["model"]["components"][0]["required_port_groups"] = invalid;
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        assert_eq!(
            read_model_file(&directory.path, Utf8Path::new("groups.hxm"))
                .unwrap_err()
                .translate_data()
                .message_key(),
            "files_json_data"
        );
    }
}

#[test]
fn disconnected_required_leaf_ports_are_reported_but_saved_and_optional_ports_are_accepted() {
    let directory = TestDirectory::new();
    let mut value = requirement_document();
    value["component"]["connections"] = json!([]);
    set_component_ports_required(&mut value, &[false, false]);
    let required = load_component(&directory, &value);
    let errors = required.validate().unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.first().unwrap().translate_data().message_key(),
        "files_required_ports_unconnected"
    );
    write_component_file(
        &required,
        &directory.path,
        Utf8Path::new("requirements.hxc"),
    )
    .unwrap();
    let reloaded =
        read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None).unwrap();
    assert_eq!(reloaded, required);
    assert_eq!(reloaded.validate().unwrap_err(), errors);
    value["component"]["components"][0]["ports"][0]["required"] = json!(false);
    let optional = load_component(&directory, &value);
    assert_eq!(optional.validate(), Ok(()));
    assert_eq!(optional.required_port_groups(), Vec::<Vec<PortKey>>::new());
    assert!(optional.ports().iter().all(|port| !port.required()));
    assert_ne!(
        optional.components()[0].interface_hash(),
        required.components()[0].interface_hash()
    );
    assert_ne!(optional.file_hash(), required.file_hash());
    write_component_file(
        &optional,
        &directory.path,
        Utf8Path::new("requirements.hxc"),
    )
    .unwrap();
    value["component"]["components"][0]["ports"][0]["type"] = json!("unknown");
    value["component"]["components"][0]["ports"][0]["kind"] = json!("unknown");
    value["component"]["components"][0]["ports"][0]["required"] = json!(true);
    let unknown = load_component(&directory, &value);
    assert!(unknown.components()[0].ports()[0].required());
    let errors = unknown.validate().unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.first().unwrap().translate_data().message_key(),
        "files_unknown_port_type"
    );
}

#[test]
fn cyclic_interface_connections_do_not_satisfy_their_own_internal_requirement() {
    let directory = TestDirectory::new();
    let mut value = requirement_document();
    for port in value["component"]["ports"].as_array_mut().unwrap() {
        port["type"] = json!("bidirectional-signal");
        port["kind"] = json!("signal");
    }
    value["component"]["components"][0]["ports"][0]["type"] = json!("bidirectional-signal");
    value["component"]["components"][0]["ports"][0]["kind"] = json!("signal");
    value["component"]["connections"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "source_component":"inlet","source_port":"setpoint",
            "destination_component":"alternate","destination_port":"alternative","line":{"midpoints":[]}
        }));
    let component = load_component(&directory, &value);
    assert_eq!(component.validate(), Ok(()));
    assert!(component.ports().iter().all(Port::required));
    assert_eq!(component.required_port_groups().len(), 1);
    assert_eq!(component.required_port_groups()[0].len(), 2);
}

#[test]
fn redundant_or_duplicate_groups_are_rejected_without_partial_alias_links() {
    let directory = TestDirectory::new();
    let mut value = requirement_document();
    let inner = load_component(&directory, &value);
    let mut instance = parent_document(&inner, &value)["model"]["components"][0].clone();
    instance["required_port_groups"] = json!([["setpoint", "alternative"], ["alternative"]]);
    value["component"]["components"] = json!([instance]);
    value["component"]["connections"] = json!([{
        "source_component":"inlet","source_port":"setpoint",
        "destination_component":"composite","destination_port":"setpoint","line":{"midpoints":[]}
    }]);
    set_component_ports_required(&mut value, &[true, false]);
    let component = load_component(&directory, &value);
    // The contained `alternative` group implies the larger one, so `setpoint` is
    // not separately required and no alias link is created.
    assert_eq!(component.required_port_groups(), Vec::<Vec<PortKey>>::new());
    let errors = component.validate().unwrap_err();
    assert_eq!(
        errors
            .iter()
            .filter(
                |error| error.translate_data().message_key() == "files_invalid_required_port_group"
            )
            .count(),
        2
    );
    assert_eq!(
        errors
            .iter()
            .filter(
                |error| error.translate_data().message_key() == "files_required_ports_unconnected"
            )
            .count(),
        1
    );
}

#[test]
fn saved_component_port_flags_are_replaced_by_derived_requirements() {
    let directory = TestDirectory::new();
    for (connections_satisfied, saved, derived) in [
        (false, [true, false], [true, true]),
        (false, [false, false], [true, true]),
        (true, [true, true], [false, false]),
    ] {
        let mut value = requirement_document();
        if connections_satisfied {
            value["component"]["components"]
                .as_array_mut()
                .unwrap()
                .push(instances_json()[0].clone());
            value["component"]["connections"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "source_component":"temperature_sensor","source_port":"temperature",
                    "destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}
                }));
        }
        set_component_ports_required(&mut value, &saved);
        let component = load_component(&directory, &value);
        assert_eq!(
            component
                .ports()
                .iter()
                .map(Port::required)
                .collect::<Vec<_>>(),
            derived,
            "saved flags are replaced on read"
        );
        set_component_ports_required(&mut value, &derived);
        assert_eq!(component, load_component(&directory, &value));
        assert_eq!(component.validate(), Ok(()));
        write_component_file(
            &component,
            &directory.path,
            Utf8Path::new("requirements.hxc"),
        )
        .unwrap();
        assert_eq!(
            read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None).unwrap(),
            component
        );
    }
}

#[test]
fn known_builtin_snapshots_match_definition_requirements_and_versions() {
    let directory = TestDirectory::new();
    let path = directory.create_subdir("models").join("gain.hxm");
    let gain = |version: u32, required: [bool; 2], minimum: [u16; 2], groups: Value| {
        let mut instance = instances_json()[0].clone();
        instance["id"] = json!("gain");
        instance["source"] = json!({
            "type":"builtin","plugin":"signal","component_key":"gain","version":version
        });
        instance["metadata"]["minimum-version-major"] = json!(minimum[0]);
        instance["metadata"]["minimum-version-minor"] = json!(minimum[1]);
        instance["ports"] = json!([
            {"id":"input","display_name":"Input","required":required[0],"type":"input","kind":"signal","gui_metadata":{"location":{"x":0,"y":30}}},
            {"id":"output","display_name":"Output","required":required[1],"type":"output","kind":"signal","gui_metadata":{"location":{"x":120,"y":30}}}
        ]);
        instance["required_port_groups"] = groups;
        document("model", json!([instance]))
    };
    let read = |value: &Value| {
        fs::write(&path, serde_json::to_string(value).unwrap()).unwrap();
        read_model_file(&directory.path, Utf8Path::new("gain.hxm")).unwrap()
    };
    let current = read(&gain(1, [true, false], [0, 1], json!([])));
    for (required, minimum, groups) in [
        ([false, true], [9, 9], json!([["input"], ["output"]])),
        ([false, false], [0, 0], json!([])),
        ([true, true], [u16::MAX, 0], json!([["output"]])),
    ] {
        let stale = read(&gain(1, required, minimum, groups));
        let instance = &stale.components()[0];
        assert!(instance.ports()[0].required());
        assert!(!instance.ports()[1].required());
        assert_eq!(instance.required_port_groups(), Vec::<Vec<PortKey>>::new());
        assert_eq!(
            instance.metadata().minimum_version(),
            MinimumVersion::new(0, 1)
        );
        assert_eq!(
            stale.metadata().minimum_version(),
            current.metadata().minimum_version()
        );
        assert_eq!(stale, current);
        assert_eq!(stale.file_hash(), current.file_hash());
    }
    assert!(current.validate().unwrap_err().iter().any(
        |error| error.translate_data().message_key() == "files_required_ports_unconnected"
    ));
    let unknown = read(&gain(u32::MAX, [false, true], [0, 1], json!([["output"]])));
    let instance = &unknown.components()[0];
    assert!(!instance.ports()[0].required());
    assert!(instance.ports()[1].required());
    assert_eq!(instance.required_port_groups()[0][0].as_str(), "output");
    assert_eq!(
        instance.metadata().minimum_version(),
        MinimumVersion::new(0, 1)
    );
    // Unknown built-ins keep their saved requirement, so a newer one blocks the read.
    fs::write(
        &path,
        serde_json::to_string(&gain(u32::MAX, [false, true], [9, 9], json!([["output"]]))).unwrap(),
    )
    .unwrap();
    let error = read_model_file(&directory.path, Utf8Path::new("gain.hxm")).unwrap_err();
    assert_eq!(error.translate_data().message_params()["required"], "9.9");
}

#[test]
fn child_alternative_groups_do_not_bridge_signals_to_unrelated_components() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let mut composite = parent_document(&inner, &inner_value)["model"]["components"][0].clone();
    composite["position"] = json!({"x": 0, "y": 0});
    let mut sensor = instances_json()[0].clone();
    sensor["position"] = json!({"x": 200, "y": 0});
    let mut heater = instances_json()[1].clone();
    heater["position"] = json!({"x": 400, "y": 0});
    heater["ports"][0]["required"] = json!(true);

    let mut outer = document("component", json!([composite, sensor, heater]));
    outer["component"]["ports"] = json!([{
        "id":"shared_in","display_name":"Shared In","required":true,"type":"input","kind":"signal",
        "gui_metadata":{"location":{"x":0,"y":0}}
    }]);
    outer["component"]["interface_components"] = json!([{
        "id":"inlet","port":"shared_in","position":{"x":-200,"y":0},"rotation":0
    }]);
    outer["component"]["connections"] = json!([
        {
            "source_component":"temperature_sensor","source_port":"temperature",
            "destination_component":"composite","destination_port":"setpoint","line":{"midpoints":[]}
        },
        {
            "source_component":"inlet","source_port":"shared_in",
            "destination_component":"composite","destination_port":"alternative","line":{"midpoints":[]}
        },
        {
            "source_component":"inlet","source_port":"shared_in",
            "destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}
        }
    ]);
    let component = load_component(&directory, &outer);
    assert_eq!(component.validate(), Ok(()));
    assert_eq!(
        component
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec!["shared_in"]]
    );
}

#[test]
fn child_alternative_groups_do_not_weaken_stricter_exposed_requirements() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let mut composite = parent_document(&inner, &inner_value)["model"]["components"][0].clone();
    composite["position"] = json!({"x": 0, "y": 0});
    let mut heater = instances_json()[1].clone();
    heater["position"] = json!({"x": 200, "y": 0});
    heater["ports"][0]["required"] = json!(true);

    let mut outer = document("component", json!([composite, heater]));
    outer["component"]["ports"] = json!([
        {
            "id":"first_in","display_name":"First In","required":false,"type":"input","kind":"signal",
            "gui_metadata":{"location":{"x":0,"y":0}}
        },
        {
            "id":"second_in","display_name":"Second In","required":true,"type":"input","kind":"signal",
            "gui_metadata":{"location":{"x":0,"y":25}}
        }
    ]);
    outer["component"]["interface_components"] = json!([
        {"id":"inlet_one","port":"first_in","position":{"x":-200,"y":0},"rotation":0},
        {"id":"inlet_two","port":"second_in","position":{"x":-200,"y":200},"rotation":0}
    ]);
    outer["component"]["connections"] = json!([
        {
            "source_component":"inlet_one","source_port":"first_in",
            "destination_component":"composite","destination_port":"setpoint","line":{"midpoints":[]}
        },
        {
            "source_component":"inlet_two","source_port":"second_in",
            "destination_component":"composite","destination_port":"alternative","line":{"midpoints":[]}
        },
        {
            "source_component":"inlet_two","source_port":"second_in",
            "destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}
        }
    ]);
    let component = load_component(&directory, &outer);
    assert_eq!(component.validate(), Ok(()));
    assert_eq!(
        component
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec!["second_in"]]
    );
}

#[test]
fn overlapping_non_subset_derived_groups_round_trip_through_parent_snapshots() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let mut first = parent_document(&inner, &inner_value)["model"]["components"][0].clone();
    first["id"] = json!("first");
    first["position"] = json!({"x": 0, "y": 0});
    let mut second = first.clone();
    second["id"] = json!("second");
    second["position"] = json!({"x": 200, "y": 0});

    let mut outer = document("component", json!([first, second]));
    outer["component"]["ports"] = json!([
        {
            "id":"p1","display_name":"P1","required":true,"type":"input","kind":"signal",
            "gui_metadata":{"location":{"x":0,"y":0}}
        },
        {
            "id":"p2","display_name":"P2","required":true,"type":"input","kind":"signal",
            "gui_metadata":{"location":{"x":0,"y":20}}
        },
        {
            "id":"p3","display_name":"P3","required":true,"type":"input","kind":"signal",
            "gui_metadata":{"location":{"x":0,"y":40}}
        }
    ]);
    outer["component"]["interface_components"] = json!([
        {"id":"if1","port":"p1","position":{"x":-200,"y":0},"rotation":0},
        {"id":"if2","port":"p2","position":{"x":-200,"y":200},"rotation":0},
        {"id":"if3","port":"p3","position":{"x":-200,"y":400},"rotation":0}
    ]);
    outer["component"]["connections"] = json!([
        {
            "source_component":"if1","source_port":"p1",
            "destination_component":"first","destination_port":"setpoint","line":{"midpoints":[]}
        },
        {
            "source_component":"if2","source_port":"p2",
            "destination_component":"first","destination_port":"alternative","line":{"midpoints":[]}
        },
        {
            "source_component":"if2","source_port":"p2",
            "destination_component":"second","destination_port":"setpoint","line":{"midpoints":[]}
        },
        {
            "source_component":"if3","source_port":"p3",
            "destination_component":"second","destination_port":"alternative","line":{"midpoints":[]}
        }
    ]);
    let component = load_component(&directory, &outer);
    assert_eq!(component.validate(), Ok(()));
    assert_eq!(
        component
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec!["p1", "p2"], vec!["p2", "p3"]]
    );

    let path = directory.create_subdir("models").join("overlapping.hxm");
    let mut model = parent_document(&component, &outer);

    // Connecting the shared port `p2` alone satisfies both overlapping groups.
    model["model"]["connections"] = json!([{
        "source_component":"temperature_sensor","source_port":"temperature",
        "destination_component":"composite","destination_port":"p2","line":{"midpoints":[]}
    }]);
    fs::write(&path, serde_json::to_string(&model).unwrap()).unwrap();
    let loaded = read_model_file(&directory.path, Utf8Path::new("overlapping.hxm")).unwrap();
    assert_eq!(loaded.validate(), Ok(()));

    // Connecting `p1` and `p3` without `p2` also satisfies both groups.
    model["model"]["connections"] = json!([
        {
            "source_component":"temperature_sensor","source_port":"temperature",
            "destination_component":"composite","destination_port":"p1","line":{"midpoints":[]}
        },
        {
            "source_component":"temperature_sensor","source_port":"temperature",
            "destination_component":"composite","destination_port":"p3","line":{"midpoints":[]}
        }
    ]);
    fs::write(&path, serde_json::to_string(&model).unwrap()).unwrap();
    let loaded = read_model_file(&directory.path, Utf8Path::new("overlapping.hxm")).unwrap();
    assert_eq!(loaded.validate(), Ok(()));

    // Connecting only `p1` satisfies `["p1", "p2"]` but leaves `["p2", "p3"]` unsatisfied.
    model["model"]["connections"] = json!([{
        "source_component":"temperature_sensor","source_port":"temperature",
        "destination_component":"composite","destination_port":"p1","line":{"midpoints":[]}
    }]);
    fs::write(&path, serde_json::to_string(&model).unwrap()).unwrap();
    let loaded = read_model_file(&directory.path, Utf8Path::new("overlapping.hxm")).unwrap();
    let errors = loaded.validate().unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.first().unwrap().translate_data().message_key(),
        "files_required_ports_unconnected"
    );
    assert_eq!(
        errors.first().unwrap().translate_data().message_params()["ports"],
        "p2, p3"
    );
}

#[test]
fn reordered_snapshot_groups_hash_like_derived_order() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let original = parent_document(&inner, &inner_value);
    let path = directory.create_subdir("models").join("reordered.hxm");
    fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
    let baseline = read_model_file(&directory.path, Utf8Path::new("reordered.hxm")).unwrap();
    let mut value = original;
    value["model"]["components"][0]["required_port_groups"] = json!([["setpoint", "alternative"]]);
    fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
    let model = read_model_file(&directory.path, Utf8Path::new("reordered.hxm")).unwrap();
    let instance = &model.components()[0];
    assert_eq!(
        instance.required_port_groups(),
        inner.required_port_groups()
    );
    assert_eq!(
        instance.interface_hash(),
        baseline.components()[0].interface_hash()
    );
    assert_eq!(model.file_hash(), baseline.file_hash());
}

#[test]
fn loopback_wiring_on_one_instance_does_not_satisfy_its_requirements() {
    let directory = TestDirectory::new();
    let inner_value = requirement_document();
    let inner = load_component(&directory, &inner_value);
    let mut value = parent_document(&inner, &inner_value);
    let composite = &mut value["model"]["components"][0];
    let ports = composite["ports"].as_array_mut().unwrap();
    ports[0]["type"] = json!("power-c");
    ports[1]["type"] = json!("power-q");
    for port in ports {
        port["kind"] = json!("translational_mechanical");
    }
    composite["ports"][1]["required"] = json!(false);
    composite["required_port_groups"] = json!([["setpoint"]]);
    value["model"]["connections"] = json!([{
        "source_component":"composite","source_port":"alternative",
        "destination_component":"composite","destination_port":"setpoint","line":{"midpoints":[]}
    }]);
    let path = directory.create_subdir("models").join("loopback.hxm");
    fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
    let errors = read_model_file(&directory.path, Utf8Path::new("loopback.hxm"))
        .unwrap()
        .validate()
        .unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors.first().unwrap().translate_data().message_key(),
        "files_required_ports_unconnected"
    );
    assert_eq!(
        errors.first().unwrap().translate_data().message_params()["ports"],
        "setpoint"
    );
}

#[test]
fn known_builtin_snapshots_rebuild_ports_and_dimensions_from_the_registry() {
    let directory = TestDirectory::new();
    let path = directory.create_subdir("models").join("gain.hxm");
    let gain = |version: u32, dimensions: Value, ports: Value| {
        let mut instance = instances_json()[0].clone();
        instance["id"] = json!("gain");
        instance["source"] = json!({
            "type":"builtin","plugin":"signal","component_key":"gain","version":version
        });
        instance["gui_metadata"]["dimensions"] = dimensions;
        instance["ports"] = ports;
        document("model", json!([instance]))
    };
    let read = |value: &Value| {
        fs::write(&path, serde_json::to_string(value).unwrap()).unwrap();
        read_model_file(&directory.path, Utf8Path::new("gain.hxm")).unwrap()
    };
    let current = read(&gain(
        1,
        json!({"width": 32, "height": 32}),
        json!([
            {"id":"input","display_name":"Input","required":true,"type":"input","kind":"signal","gui_metadata":{"location":{"x":0,"y":16}}},
            {"id":"output","display_name":"Output","required":false,"type":"output","kind":"signal","gui_metadata":{"location":{"x":32,"y":16}}}
        ]),
    ));
    let instance = &current.components()[0];
    assert_eq!(
        instance
            .ports()
            .iter()
            .map(|port| (port.id().as_str(), port.display_name().as_str()))
            .collect::<Vec<_>>(),
        [("input", "Input"), ("output", "Output")]
    );
    let stale_ports = json!([
        {"id":"output","display_name":"Renamed","required":true,"type":"input","kind":"signal_nd","gui_metadata":{"location":{"x":5,"y":5}}},
        {"id":"extra","display_name":"Extra","required":true,"type":"power-c","kind":"hydraulic","gui_metadata":{"location":{"x":0,"y":0}}}
    ]);
    for (dimensions, ports) in [
        (json!({"width": 120, "height": 60}), json!([])),
        (json!({"width": 10, "height": 10}), stale_ports.clone()),
    ] {
        let stale = read(&gain(1, dimensions, ports));
        assert_eq!(stale, current);
        assert_eq!(stale.file_hash(), current.file_hash());
        assert_eq!(
            stale.components()[0].interface_hash(),
            current.components()[0].interface_hash()
        );
    }
    let unknown = read(&gain(
        u32::MAX,
        json!({"width": 10, "height": 10}),
        stale_ports,
    ));
    let instance = &unknown.components()[0];
    assert_eq!(instance.gui_metadata().dimensions().width(), 10);
    assert_eq!(
        instance
            .ports()
            .iter()
            .map(|port| port.id().as_str())
            .collect::<Vec<_>>(),
        ["output", "extra"]
    );
}

#[test]
fn known_builtin_snapshots_skip_validating_discarded_ports_and_groups() {
    let directory = TestDirectory::new();
    let path = directory.create_subdir("models").join("gain.hxm");
    let invalid_ports = json!([{
        "id":"Not a key","display_name":"Bad","required":true,"type":"power-c","kind":"signal",
        "gui_metadata":{"location":{"x":0,"y":0}}
    }]);
    let invalid_groups = json!([["Not a key"]]);
    let gain = |version: u32, ports: Option<&Value>, groups: Option<&Value>| {
        let mut instance = instances_json()[0].clone();
        instance["id"] = json!("gain");
        instance["source"] = json!({
            "type":"builtin","plugin":"signal","component_key":"gain","version":version
        });
        if let Some(ports) = ports {
            instance["ports"] = ports.clone();
        }
        if let Some(groups) = groups {
            instance["required_port_groups"] = groups.clone();
        }
        document("model", json!([instance]))
    };
    let read = |value: &Value| {
        fs::write(&path, serde_json::to_string(value).unwrap()).unwrap();
        read_model_file(&directory.path, Utf8Path::new("gain.hxm"))
    };
    let current = read(&gain(1, None, None)).unwrap();
    for (ports, groups) in [
        (Some(&invalid_ports), None),
        (None, Some(&invalid_groups)),
        (Some(&invalid_ports), Some(&invalid_groups)),
    ] {
        assert_eq!(read(&gain(1, ports, groups)).unwrap(), current);
        assert!(read(&gain(u32::MAX, ports, groups)).is_err());
    }
    let mut malformed = gain(1, None, None);
    malformed["model"]["components"][0]["required_port_groups"] = json!([[1]]);
    assert!(read(&malformed).is_err());
}

#[test]
fn requirements_reaching_only_differently_typed_exposed_ports_name_those_ports() {
    let directory = TestDirectory::new();
    let mut value = requirement_document();
    let component = &mut value["component"];
    component["components"][0]["ports"] = json!([
        {"id":"input","display_name":"Input","required":true,"type":"input","kind":"signal","gui_metadata":{"location":{"x":0,"y":10}}},
        {"id":"output","display_name":"Output","required":false,"type":"output","kind":"signal","gui_metadata":{"location":{"x":0,"y":40}}}
    ]);
    component["ports"] = json!([
        {"id":"result","display_name":"Result","required":false,"type":"output","kind":"signal","gui_metadata":{"location":{"x":0,"y":25}}}
    ]);
    component["interface_components"] = json!([
        {"id":"outlet","port":"result","position":{"x":-100,"y":25},"rotation":0}
    ]);
    component["connections"] = json!([
        {"source_component":"heater","source_port":"output","destination_component":"heater","destination_port":"input","line":{"midpoints":[]}},
        {"source_component":"heater","source_port":"output","destination_component":"outlet","destination_port":"result","line":{"midpoints":[]}}
    ]);
    let component = load_component(&directory, &value);
    assert_eq!(component.required_port_groups(), Vec::<Vec<PortKey>>::new());
    let errors = component.validate().unwrap_err();
    assert_eq!(errors.len(), 1);
    let data = errors.first().unwrap().translate_data();
    assert_eq!(
        data.message_key(),
        "files_required_ports_exposed_type_mismatch"
    );
    let params = data.message_params();
    assert_eq!(params["component"], "heater");
    assert_eq!(params["ports"], "input");
    assert_eq!(params["exposed"], "result");
}

#[test]
fn multiport_requirements_are_inherited_unless_an_attachment_is_internally_satisfied() {
    let directory = TestDirectory::new();
    for (single, multi, kind, source) in [
        ("input", "input-multi", "signal", "output"),
        ("power-c", "power-c-multi", "hydraulic", "power-q"),
        (
            "petri-net-c",
            "petri-net-c-multi",
            "petri_net",
            "petri-net-q",
        ),
    ] {
        let mut value = requirement_document();
        for port in value["component"]["ports"].as_array_mut().unwrap() {
            port["type"] = json!(single);
            port["kind"] = json!(kind);
        }
        let nested = &mut value["component"]["components"][0]["ports"][0];
        nested["type"] = json!(multi);
        nested["kind"] = json!(kind);
        let component = load_component(&directory, &value);
        assert_eq!(component.validate(), Ok(()));
        assert!(component.ports().iter().all(Port::required));
        assert_eq!(
            component
                .required_port_groups()
                .iter()
                .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            [vec!["alternative", "setpoint"]]
        );

        let mut sensor = instances_json()[0].clone();
        sensor["ports"][0]["type"] = json!(source);
        sensor["ports"][0]["kind"] = json!(kind);
        value["component"]["components"]
            .as_array_mut()
            .unwrap()
            .push(sensor);
        value["component"]["connections"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "source_component":"temperature_sensor","source_port":"temperature",
                "destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}
            }));
        set_component_ports_required(&mut value, &[false, false]);
        let satisfied = load_component(&directory, &value);
        assert_eq!(satisfied.validate(), Ok(()));
        assert_eq!(satisfied.required_port_groups(), Vec::<Vec<PortKey>>::new());

        value["component"]["connections"] = json!([]);
        let disconnected = load_component(&directory, &value);
        let errors = disconnected.validate().unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "files_required_ports_unconnected"
        );
    }
}

#[test]
fn multiport_attachments_do_not_bridge_an_internal_source_to_an_unrelated_required_sink() {
    let directory = TestDirectory::new();
    for collector_required in [false, true] {
        for reverse in [false, true] {
            let mut value = requirement_document();
            let mut collector = instances_json()[1].clone();
            collector["id"] = json!("collector");
            collector["position"] = json!({"x":500,"y":0});
            collector["ports"][0]["type"] = json!("input-multi");
            collector["ports"][0]["required"] = json!(collector_required);
            value["component"]["components"]
                .as_array_mut()
                .unwrap()
                .extend([collector, instances_json()[0].clone()]);
            value["component"]["ports"] = json!([value["component"]["ports"][0]]);
            value["component"]["interface_components"] =
                json!([value["component"]["interface_components"][0]]);
            let pairs = [
                ("inlet", "setpoint", "heater", "temperature_input"),
                ("inlet", "setpoint", "collector", "temperature_input"),
                (
                    "temperature_sensor",
                    "temperature",
                    "collector",
                    "temperature_input",
                ),
            ];
            value["component"]["connections"] = json!(
                pairs
                    .into_iter()
                    .map(|(source_component, source_port, destination_component, destination_port)| {
                        let (source_component, source_port, destination_component, destination_port) = if reverse {
                            (destination_component, destination_port, source_component, source_port)
                        } else {
                            (source_component, source_port, destination_component, destination_port)
                        };
                        json!({
                            "source_component":source_component,"source_port":source_port,
                            "destination_component":destination_component,"destination_port":destination_port,"line":{"midpoints":[]}
                        })
                    })
                    .collect::<Vec<_>>()
            );
            let component = load_component(&directory, &value);
            assert_eq!(component.validate(), Ok(()));
            assert_eq!(
                component.required_port_groups(),
                &[vec![PortKey::new("setpoint".into()).unwrap()]]
            );
            write_component_file(
                &component,
                &directory.path,
                Utf8Path::new("requirements.hxc"),
            )
            .unwrap();
            assert_eq!(
                read_component_file(&directory.path, Utf8Path::new("requirements.hxc"), None)
                    .unwrap(),
                component
            );

            value["component"]["ports"][0]["required"] = json!(false);
            assert_eq!(load_component(&directory, &value), component);
        }
    }
}

#[test]
fn multiport_attachments_do_not_expose_unconnected_loopback_requirements() {
    let directory = TestDirectory::new();
    for (single, multi, partner, kind) in [
        ("power-c", "power-c-multi", "power-q", "hydraulic"),
        (
            "petri-net-c",
            "petri-net-c-multi",
            "petri-net-q",
            "petri_net",
        ),
    ] {
        let mut value = requirement_document();
        for port in value["component"]["ports"].as_array_mut().unwrap() {
            port["type"] = json!(single);
            port["kind"] = json!(kind);
            port["required"] = json!(false);
        }
        let mut nested = value["component"]["components"][0]["ports"][0].clone();
        nested["type"] = json!(partner);
        nested["kind"] = json!(kind);
        let mut collector = nested.clone();
        collector["id"] = json!("collector");
        collector["type"] = json!(multi);
        collector["required"] = json!(false);
        value["component"]["components"][0]["ports"] = json!([nested, collector]);
        value["component"]["connections"] = json!([
            {"source_component":"heater","source_port":"temperature_input","destination_component":"heater","destination_port":"collector","line":{"midpoints":[]}},
            {"source_component":"inlet","source_port":"setpoint","destination_component":"heater","destination_port":"collector","line":{"midpoints":[]}},
            {"source_component":"alternate","source_port":"alternative","destination_component":"heater","destination_port":"collector","line":{"midpoints":[]}}
        ]);
        let component = load_component(&directory, &value);
        assert_eq!(component.required_port_groups(), Vec::<Vec<PortKey>>::new());
        let errors = component.validate().unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "files_required_ports_unconnected"
        );
    }
}

#[test]
fn multiport_to_multiport_connections_are_rejected_and_do_not_satisfy_requirements() {
    let directory = TestDirectory::new();
    let path = directory.create_subdir("models").join("multiports.hxm");
    for (first_multi, second_multi, kind) in [
        ("power-c-multi", "power-q-multi", "hydraulic"),
        ("petri-net-c-multi", "petri-net-q-multi", "petri_net"),
    ] {
        let mut first = instances_json()[1].clone();
        first["ports"][0]["type"] = json!(first_multi);
        first["ports"][0]["kind"] = json!(kind);
        first["ports"][0]["required"] = json!(true);
        let mut second = first.clone();
        second["id"] = json!("partner");
        second["ports"][0]["type"] = json!(second_multi);
        second["position"] = json!({"x":500,"y":0});
        let mut value = document("model", json!([first, second]));
        value["model"]["connections"] = json!([{
            "source_component":"heater","source_port":"temperature_input",
            "destination_component":"partner","destination_port":"temperature_input","line":{"midpoints":[]}
        }]);
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let model = read_model_file(&directory.path, Utf8Path::new("multiports.hxm")).unwrap();
        let errors = model.validate().unwrap_err();
        let keys: Vec<&str> = errors
            .iter()
            .map(|error| error.translate_data().message_key().as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "files_connection_incompatible_ports",
                "files_required_ports_unconnected",
                "files_required_ports_unconnected",
            ],
        );
    }
}

#[test]
fn power_read_does_not_satisfy_required_power_ports_or_suppress_inheritance() {
    let directory = TestDirectory::new();
    let path = directory.create_subdir("models").join("power_read.hxm");
    for power_role in ["power-c", "power-q", "power-c-multi", "power-q-multi"] {
        let mut power = instances_json()[1].clone();
        power["ports"][0]["type"] = json!(power_role);
        power["ports"][0]["kind"] = json!("hydraulic");
        power["ports"][0]["required"] = json!(true);
        let mut sensor = power.clone();
        sensor["id"] = json!("sensor");
        sensor["ports"][0]["type"] = json!("power-read");
        sensor["ports"][0]["required"] = json!(true);
        sensor["position"] = json!({"x":500,"y":0});
        let mut value = document("model", json!([power, sensor]));
        value["model"]["connections"] = json!([{
            "source_component":"heater","source_port":"temperature_input",
            "destination_component":"sensor","destination_port":"temperature_input","line":{"midpoints":[]}
        }]);
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let model = read_model_file(&directory.path, Utf8Path::new("power_read.hxm")).unwrap();
        let errors = model.validate().unwrap_err();
        let reported: Vec<(&str, Option<String>)> = errors
            .iter()
            .map(|error| {
                (
                    error.translate_data().message_key().as_str(),
                    error.object_path().map(ToString::to_string),
                )
            })
            .collect();
        // The sensor's required power-read port is satisfied by the power port,
        // while the power port itself remains unsatisfied without an opposite C/Q partner.
        assert_eq!(
            reported,
            vec![("files_required_ports_unconnected", Some("heater".into()))],
            "power_role={power_role}"
        );
    }

    // In a component file, wiring a power-read sensor alongside an exposed interface
    // still inherits the power port's requirement to the boundary.
    let mut value = requirement_document();
    let component = &mut value["component"];
    component["ports"].as_array_mut().unwrap().truncate(1);
    component["ports"][0]["type"] = json!("power-c");
    component["ports"][0]["kind"] = json!("hydraulic");
    component["interface_components"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    component["components"][0]["ports"][0]["type"] = json!("power-c");
    component["components"][0]["ports"][0]["kind"] = json!("hydraulic");
    let mut sensor = component["components"][0].clone();
    sensor["id"] = json!("sensor");
    sensor["ports"][0]["type"] = json!("power-read");
    sensor["ports"][0]["required"] = json!(true);
    sensor["position"] = json!({"x":500,"y":0});
    component["components"].as_array_mut().unwrap().push(sensor);
    component["connections"] = json!([
        {"source_component":"inlet","source_port":"setpoint","destination_component":"heater","destination_port":"temperature_input","line":{"midpoints":[]}},
        {"source_component":"heater","source_port":"temperature_input","destination_component":"sensor","destination_port":"temperature_input","line":{"midpoints":[]}}
    ]);
    let loaded = load_component(&directory, &value);
    assert_eq!(loaded.validate(), Ok(()));
    assert_eq!(
        loaded
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(PortKey::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec!["setpoint"]]
    );
}
