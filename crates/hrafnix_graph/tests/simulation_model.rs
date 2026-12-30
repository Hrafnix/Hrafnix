//! Integration tests for loading executable simulation models from model file paths.

#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

mod common;

use camino::Utf8Path;
use common::{MODEL, ProjectDir, instance};
use hrafnix_files::cache::FileCache;
use hrafnix_files::data::parameter_override::ParameterOverrideValue;
use hrafnix_graph::{load_simulation_model, load_simulation_model_with_parameters};
use hrafnix_keys::{ComponentPath, ParameterKey, component_path};
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_simulation_types::{
    NodeData, PortData, SimulationComponent, SimulationContext, SimulationModel,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const SPRING_MASS_MODEL: &str = include_str!("../../hrafnix/tests/data/spring_mass.hxm");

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
        "pressure_sensor_1",
        json!({
            "type": "builtin",
            "plugin": "pneumatic",
            "component_key": "pressure_sensor",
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
        Some("pressure_sensor_1")
    );
}

fn write_parameterized_spring_mass(directory: &ProjectDir) {
    let mut document: Value = serde_json::from_str(SPRING_MASS_MODEL).unwrap();
    document["model"]["parameter_definition"] = json!([
        {
            "key": "p_spring_k",
            "type": "number_with_units",
            "description": "Spring stiffness",
            "default": "100.0",
            "constraint": {
                "type": "min",
                "min": 0.0,
                "inclusive": true
            },
            "preferred_unit": "linear_stiffness_newton_per_meter"
        },
        {
            "key": "p_max_k",
            "type": "number_with_units",
            "description": "Maximum spring stiffness",
            "default": "500.0",
            "constraint": {
                "type": "min",
                "min": 0.0,
                "inclusive": true
            },
            "preferred_unit": "linear_stiffness_newton_per_meter"
        }
    ]);
    document["model"]["constraint_definition"] = json!([
        {
            "expression": "p_spring_k <= p_max_k",
            "message": "stiffness_limit"
        }
    ]);
    let components = document["model"]["components"].as_array_mut().unwrap();
    let spring = components
        .iter_mut()
        .find(|component| component["id"] == "spring")
        .unwrap();
    let stiffness = spring["parameters"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|param| param["key"] == "p_stiffness")
        .unwrap();
    stiffness["value"] = json!("p_spring_k");

    std::fs::write(
        directory.0.join("models/spring_mass.hxm"),
        document.to_string(),
    )
    .unwrap();
}

fn initialized_spring_impedance(model: &mut SimulationModel) -> f64 {
    let spring_path: ComponentPath = component_path!("spring").into();
    let bindings = model.port_bindings()[&spring_path].clone();
    let mut node_data: Vec<NodeData> = model
        .nodes()
        .iter()
        .map(|node| NodeData::from_kind(node.kind()))
        .collect();
    let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
    let mut ports = PortData::new(&bindings, &mut node_data);
    let spring = if let Some(SimulationComponent::C(spring)) = model.component_mut(&spring_path) {
        Some(spring)
    } else {
        None
    }
    .unwrap();
    spring.initialize(&context, &mut ports).unwrap();
    let node_id = bindings.single_ports()[0].node_id();
    if let NodeData::TranslationalMechanical(data) = &node_data[node_id.index()] {
        Some(data.char_impedance)
    } else {
        None
    }
    .unwrap()
}

#[test]
fn load_simulation_model_with_parameters_applies_overrides_and_isolates_cache() {
    let directory = ProjectDir::new();
    write_parameterized_spring_mass(&directory);
    let cache = FileCache::new(SharedStringStore::new());

    let mut overrides = BTreeMap::new();
    overrides.insert(
        ParameterKey::new("p_spring_k".into()).unwrap(),
        ParameterOverrideValue::Number(250.0),
    );
    let (overridden, diagnostics) = load_simulation_model_with_parameters(
        cache.clone(),
        &directory.0,
        Utf8Path::new("spring_mass.hxm"),
        &overrides,
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    let mut overridden = overridden.unwrap();
    assert!(
        (initialized_spring_impedance(&mut overridden) - 0.25).abs() < 1e-12,
        "override should propagate to spring stiffness"
    );

    let (defaults, default_diagnostics) =
        load_simulation_model(cache, &directory.0, Utf8Path::new("spring_mass.hxm"));
    assert!(default_diagnostics.is_empty(), "{default_diagnostics:?}");
    let mut defaults = defaults.unwrap();
    assert!(
        (initialized_spring_impedance(&mut defaults) - 0.1).abs() < 1e-12,
        "reusing the cache must not retain overrides from an earlier load"
    );
}

#[test]
fn load_simulation_model_with_parameters_checks_model_constraints() {
    let directory = ProjectDir::new();
    write_parameterized_spring_mass(&directory);
    let cache = FileCache::new(SharedStringStore::new());

    let mut overrides = BTreeMap::new();
    overrides.insert(
        ParameterKey::new("p_spring_k".into()).unwrap(),
        ParameterOverrideValue::Number(600.0),
    );
    let (model, diagnostics) = load_simulation_model_with_parameters(
        cache,
        &directory.0,
        Utf8Path::new("spring_mass.hxm"),
        &overrides,
    );
    assert!(model.is_none());
    assert!(diagnostics.has_errors(), "{diagnostics:?}");
    assert!(
        diagnostics.iter().any(|msg| {
            msg.extra_detail()
                .map(hrafnix_shareable_string::ShareableString::as_str)
                == Some("stiffness_limit")
                || format!("{msg:?}").contains("stiffness_limit")
        }),
        "expected model constraint diagnostic, got: {diagnostics:?}"
    );
}
