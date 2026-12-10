//! Required-port declarations on component snapshots.

use super::common::{TestDirectory, instances_json};
use super::component_instances::document;
use camino::Utf8Path;
use hrafnix_files::formats::model::read_model_file;
use serde_json::{Value, json};
use std::fs;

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
        {"id":"extra","display_name":"Extra","required":true,"type":"power","kind":"hydraulic","gui_metadata":{"location":{"x":0,"y":0}}}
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
        "id":"Not a key","display_name":"Bad","required":true,"type":"power","kind":"signal",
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
