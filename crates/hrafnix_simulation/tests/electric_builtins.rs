//! Integration tests exercising built-in electric TLM components and sensors.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::float_cmp
)]

use hrafnix_built_in_registry::registry;
use hrafnix_datastore::editable::ItemEditable;
use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
};
use hrafnix_keys::{
    BuiltinComponentKey, ComponentKey, ComponentPath, PortKey, builtin_component_key,
};
mod common;

use common::evaluated_globals;
use hrafnix_simulation::{SimulationEngine, SimulationOptions, ZarrOutputOptions, ZarrOutputSink};
use hrafnix_simulation_types::{
    NodeKind, SimulationComponent, SimulationEndpoint, SimulationModel, SimulationNode,
};
use std::collections::BTreeMap;
use zarrs::array::{Array, ArraySubset};

fn instantiate_with(
    key: &BuiltinComponentKey,
    overrides: &[(&str, &str)],
    ports: &hrafnix_simulation_types::ComponentPortBindings,
) -> SimulationComponent {
    let engine = ExpressionEngine::new();
    let definition = registry::get(key).unwrap();
    let mut frozen_params = ParameterObjectFrozen::new(definition.parameters().into_definition());
    if !overrides.is_empty() {
        let mut editable = frozen_params.thaw();
        for &(param_key, value) in overrides {
            editable
                .edit_item(param_key, |item| {
                    if let ItemEditable::Number(num) = item {
                        num.set(value);
                    } else if let ItemEditable::NumberWithUnits(num) = item {
                        num.set(value);
                    }
                    Ok(())
                })
                .unwrap();
        }
        frozen_params.merge_from(&editable.freeze());
    }
    let vars = VariableObjectFrozen::new(definition.variables().into_definition());
    let (eval_params, _) =
        engine.evaluate_parameters(&ParameterObjectInputData::new(&frozen_params));
    let (eval_vars, _) =
        engine.evaluate_variables(&eval_params, &VariableObjectInputData::new(&vars));
    registry::create_component(key, &eval_params, &eval_vars, ports)
        .unwrap()
        .unwrap()
}

fn path(name: &str) -> ComponentPath {
    ComponentPath::new(ComponentKey::new(name.into()).unwrap())
}

fn port(name: &str) -> PortKey {
    PortKey::new(name.into()).unwrap()
}

#[test]
fn electric_rlc_circuit_reaches_exact_dc_steady_state() {
    // Circuit: voltage_source (12 V) -> inductance (0.01 H) -> capacitance (0.001 F) -> resistor (G = 0.1 S, R = 10 Ohm) -> ground (0 V)
    // At DC steady state: L is a short (u_cap = 12 V), i_R = 12 V * 0.1 S = 1.2 A.
    let p_src = path("vsource");
    let p_inductor = path("inductor");
    let p_cap = path("capacitor");
    let p_res = path("resistor");
    let p_ground = path("ground");
    let p_voltage_sensor = path("vsensor");
    let p_current_sensor = path("isensor");

    let el_c = |c: &ComponentPath, p: &str| {
        SimulationEndpoint::new(
            c.clone(),
            port(p),
            None,
            PortType::Power(PowerKind::Electric, PortCausality::C),
        )
    };
    let el_q = |c: &ComponentPath, p: &str| {
        SimulationEndpoint::new(
            c.clone(),
            port(p),
            None,
            PortType::Power(PowerKind::Electric, PortCausality::Q),
        )
    };
    let el_read = |c: &ComponentPath| {
        SimulationEndpoint::new(
            c.clone(),
            port("electric"),
            None,
            PortType::PowerRead(PowerKind::Electric),
        )
    };
    let sig_out = |c: &ComponentPath| {
        SimulationEndpoint::new(
            c.clone(),
            port("output"),
            None,
            PortType::Output(SignalKind::Scalar),
        )
    };

    let nodes = vec![
        SimulationNode::new(
            NodeKind::Power(PowerKind::Electric),
            vec![el_c(&p_src, "electric"), el_q(&p_inductor, "a")],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::Electric),
            vec![el_q(&p_inductor, "b"), el_c(&p_cap, "a")],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::Electric),
            vec![
                el_c(&p_cap, "b"),
                el_q(&p_res, "a"),
                el_read(&p_voltage_sensor),
                el_read(&p_current_sensor),
            ],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::Electric),
            vec![el_q(&p_res, "b"), el_c(&p_ground, "electric")],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![sig_out(&p_voltage_sensor)],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![sig_out(&p_current_sensor)],
        ),
    ];
    let bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);

    let mut components = BTreeMap::new();
    components.insert(
        p_src.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "voltage_source", 1).into(),
            &[("p_voltage", "12.0")],
            &bindings[&p_src],
        ),
    );
    components.insert(
        p_inductor.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "inductance", 1).into(),
            &[("p_inductance", "0.01")],
            &bindings[&p_inductor],
        ),
    );
    components.insert(
        p_cap.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "capacitance", 1).into(),
            &[("p_capacitance", "0.001")],
            &bindings[&p_cap],
        ),
    );
    components.insert(
        p_res.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "resistor", 1).into(),
            &[("p_conductance", "0.1")],
            &bindings[&p_res],
        ),
    );
    components.insert(
        p_ground.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "ground", 1).into(),
            &[],
            &bindings[&p_ground],
        ),
    );
    components.insert(
        p_voltage_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "voltage_sensor", 1).into(),
            &[],
            &bindings[&p_voltage_sensor],
        ),
    );
    components.insert(
        p_current_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("electric", "current_sensor", 1).into(),
            &[],
            &bindings[&p_current_sensor],
        ),
    );

    let port_bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);
    let mut model = SimulationModel::new(
        "Electric RLC".into(),
        evaluated_globals("0.0", "0.5", "0.0002"),
        components,
        nodes,
        port_bindings,
    );
    let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
    let summary =
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
    assert_eq!(summary.steps_completed(), 2500);

    let read_last = |path: &str| -> f64 {
        let arr = Array::open(store.clone(), path).unwrap();
        let last = arr.shape()[0].saturating_sub(1);
        let subset = ArraySubset::new_with_start_shape(vec![last], vec![1]).unwrap();
        let values: Vec<f64> = arr.retrieve_array_subset(&subset).unwrap();
        values[0]
    };

    let u_cap = read_last("/components/capacitor/b/voltage");
    let i_res = read_last("/components/resistor/b/current");
    let sensed_u = read_last("/components/vsensor/output/value");
    let sensed_i = read_last("/components/isensor/output/value");

    assert!((u_cap - 12.0).abs() < 1.0e-3, "u_cap={u_cap}");
    assert!((i_res - 1.2).abs() < 1.0e-3, "i_res={i_res}");
    assert!((sensed_u - 12.0).abs() < 1.0e-3, "sensed_u={sensed_u}");
    assert!((sensed_i - (-1.2)).abs() < 1.0e-3, "sensed_i={sensed_i}");
}
