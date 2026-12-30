//! Integration tests exercising built-in hydraulic TLM components and sensors.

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
fn hydraulic_source_orifices_volume_tank_and_sensors_reach_steady_state() {
    // Circuit: pressure_source (2 MPa) -> laminar_orifice -> volume -> turbulent_orifice -> tank (0.1 MPa)
    //          plus pressure_sensor and flow_sensor observing the volume's right node.
    let p_src = path("source");
    let p_lam = path("laminar");
    let p_vol = path("volume");
    let p_turb = path("turbulent");
    let p_tank = path("tank");
    let p_pressure_sensor = path("psensor");
    let p_flow_sensor = path("qsensor");

    let hyd_c = |c: &ComponentPath, p: &str| {
        SimulationEndpoint::new(
            c.clone(),
            port(p),
            None,
            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
        )
    };
    let hyd_q = |c: &ComponentPath, p: &str| {
        SimulationEndpoint::new(
            c.clone(),
            port(p),
            None,
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
        )
    };
    let hyd_read = |c: &ComponentPath| {
        SimulationEndpoint::new(
            c.clone(),
            port("hydraulic"),
            None,
            PortType::PowerRead(PowerKind::Hydraulic),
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
        // source.hydraulic (C) <-> laminar.a (Q)
        SimulationNode::new(
            NodeKind::Power(PowerKind::Hydraulic),
            vec![hyd_c(&p_src, "hydraulic"), hyd_q(&p_lam, "a")],
        ),
        // laminar.b (Q) <-> volume.a (C)
        SimulationNode::new(
            NodeKind::Power(PowerKind::Hydraulic),
            vec![hyd_q(&p_lam, "b"), hyd_c(&p_vol, "a")],
        ),
        // volume.b (C) <-> turbulent.a (Q) + sensors (PowerRead)
        SimulationNode::new(
            NodeKind::Power(PowerKind::Hydraulic),
            vec![
                hyd_c(&p_vol, "b"),
                hyd_q(&p_turb, "a"),
                hyd_read(&p_pressure_sensor),
                hyd_read(&p_flow_sensor),
            ],
        ),
        // turbulent.b (Q) <-> tank.hydraulic (C)
        SimulationNode::new(
            NodeKind::Power(PowerKind::Hydraulic),
            vec![hyd_q(&p_turb, "b"), hyd_c(&p_tank, "hydraulic")],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![sig_out(&p_pressure_sensor)],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![sig_out(&p_flow_sensor)],
        ),
    ];
    let bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);

    let mut components = BTreeMap::new();
    components.insert(
        p_src.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "pressure_source", 1).into(),
            &[("p_pressure", "2000000.0")],
            &bindings[&p_src],
        ),
    );
    components.insert(
        p_lam.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "laminar_orifice", 1).into(),
            &[("p_pressure_flow_coefficient", "1.0e-9")],
            &bindings[&p_lam],
        ),
    );
    components.insert(
        p_vol.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "volume", 1).into(),
            &[("p_volume", "0.0001")],
            &bindings[&p_vol],
        ),
    );
    components.insert(
        p_turb.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "turbulent_orifice", 1).into(),
            &[("p_area", "0.000002")],
            &bindings[&p_turb],
        ),
    );
    components.insert(
        p_tank.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "tank", 1).into(),
            &[("p_pressure", "100000.0")],
            &bindings[&p_tank],
        ),
    );
    components.insert(
        p_pressure_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "pressure_sensor", 1).into(),
            &[],
            &bindings[&p_pressure_sensor],
        ),
    );
    components.insert(
        p_flow_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("hydraulic", "flow_sensor", 1).into(),
            &[],
            &bindings[&p_flow_sensor],
        ),
    );

    let port_bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);
    let mut model = SimulationModel::new(
        "Hydraulic Circuit".into(),
        evaluated_globals("0.0", "0.2", "0.0005"),
        components,
        nodes,
        port_bindings,
    );
    let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
    let summary =
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
    assert_eq!(summary.steps_completed(), 400);

    let read_last = |path: &str| -> f64 {
        let arr = Array::open(store.clone(), path).unwrap();
        let last = arr.shape()[0].saturating_sub(1);
        let subset = ArraySubset::new_with_start_shape(vec![last], vec![1]).unwrap();
        let values: Vec<f64> = arr.retrieve_array_subset(&subset).unwrap();
        values[0]
    };

    let p_vol_a = read_last("/components/volume/a/pressure");
    let p_vol_b = read_last("/components/volume/b/pressure");
    let q_in = read_last("/components/laminar/b/flow");
    let q_out = read_last("/components/turbulent/b/flow");
    let sensed_p = read_last("/components/psensor/output/value");
    let sensed_q = read_last("/components/qsensor/output/value");

    // Pressure sits strictly between tank (0.1 MPa) and source (2.0 MPa), and equal across volume.
    assert!(
        p_vol_a > 100_000.0 && p_vol_a < 2_000_000.0,
        "p_vol_a={p_vol_a}"
    );
    assert!(
        (p_vol_a - p_vol_b).abs() < 100.0,
        "p_vol_a={p_vol_a}, p_vol_b={p_vol_b}"
    );
    // Steady-state flow conservation: inflow through laminar orifice == outflow through turbulent orifice.
    assert!(q_in > 0.0 && q_out > 0.0);
    assert!(
        ((q_in - q_out) / q_in).abs() < 1.0e-3,
        "flow mismatch: q_in={q_in}, q_out={q_out}"
    );
    // Sensors track the hydraulic node values (1-step signal phase lag is tiny at steady state).
    assert!((sensed_p - p_vol_b).abs() < 100.0);
    assert!((sensed_q - (-q_out)).abs() < 1.0e-6);
}
