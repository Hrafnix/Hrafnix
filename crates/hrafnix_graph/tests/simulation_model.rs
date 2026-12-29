//! Integration tests for loading executable simulation models from model file paths.

#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

mod common;

use camino::Utf8Path;
use common::{MODEL, ProjectDir, instance};
use hrafnix_files::cache::FileCache;
use hrafnix_graph::load_simulation_model;
use hrafnix_shareable_string::SharedStringStore;
use serde_json::json;

#[test]
fn load_simulation_model_builds_empty_model_from_path() {
    let directory = ProjectDir::new();
    directory.write("models/empty.hxm", "model", MODEL, json!([]));
    let cache = FileCache::new(SharedStringStore::new());

    let (model, diagnostics) =
        load_simulation_model(cache, &directory.0, Utf8Path::new("empty.hxm"));

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let model = model.unwrap();
    assert!(model.components().is_empty());
    assert_eq!(model.nodes(), []);
}

#[test]
fn load_simulation_model_requires_project_file() {
    let directory = ProjectDir::new();
    directory.write("models/empty.hxm", "model", MODEL, json!([]));
    std::fs::remove_file(directory.0.join("hrafnix.toml")).unwrap();
    let cache = FileCache::new(SharedStringStore::new());

    let (model, diagnostics) =
        load_simulation_model(cache, &directory.0, Utf8Path::new("empty.hxm"));

    assert!(model.is_none());
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics
            .first()
            .unwrap()
            .translate_data()
            .message_key()
            .as_str(),
        "files_io_not_found"
    );
}

#[test]
fn load_simulation_model_reports_missing_model_file() {
    let directory = ProjectDir::new();
    let cache = FileCache::new(SharedStringStore::new());

    let (model, diagnostics) =
        load_simulation_model(cache, &directory.0, Utf8Path::new("missing.hxm"));

    assert!(model.is_none());
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics
            .first()
            .unwrap()
            .translate_data()
            .message_key()
            .as_str(),
        "files_io_not_found"
    );
}

#[test]
fn load_simulation_model_rejects_unwired_required_port_during_structure_verification() {
    let directory = ProjectDir::new();
    let builtin = instance(
        "gain_1",
        json!({
            "type": "builtin",
            "plugin": "signal",
            "component_key": "gain",
            "version": 1
        }),
    );
    directory.write("models/unwired.hxm", "model", MODEL, json!([builtin]));
    let cache = FileCache::new(SharedStringStore::new());

    let (model, diagnostics) =
        load_simulation_model(cache, &directory.0, Utf8Path::new("unwired.hxm"));

    assert!(model.is_none());
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics
            .first()
            .unwrap()
            .translate_data()
            .message_key()
            .as_str(),
        "files_required_ports_unconnected"
    );
}

#[test]
fn load_simulation_model_propagates_component_factory_errors() {
    let directory = ProjectDir::new();
    let builtin = instance(
        "constant_1",
        json!({
            "type": "builtin",
            "plugin": "signal",
            "component_key": "constant",
            "version": 1
        }),
    );
    directory.write("models/with_builtin.hxm", "model", MODEL, json!([builtin]));
    let cache = FileCache::new(SharedStringStore::new());

    let (model, diagnostics) =
        load_simulation_model(cache, &directory.0, Utf8Path::new("with_builtin.hxm"));

    assert!(model.is_none());
    assert_eq!(diagnostics.len(), 1);
    let message = diagnostics.first().unwrap();
    assert_eq!(
        message.translate_data().message_key().as_str(),
        "built_in_registry_simulation_not_implemented"
    );
    assert_eq!(
        message.object_path().map(ToString::to_string).as_deref(),
        Some("constant_1")
    );
}
