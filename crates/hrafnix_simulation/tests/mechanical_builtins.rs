//! Integration tests exercising mechanical sources, sensors, and rotational TLM components.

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
fn force_source_accelerates_mass_and_sensors_match_analytical_kinematics() {
    // F = 10 N pushing on mass.a (m = 2 kg) -> a = 5 m/s^2.
    // At t = 0.2 s: v = 1.0 m/s, x = 0.1 m, f = 10.0 N.
    let p_fsrc = path("fsource");
    let p_mass = path("mass");
    let p_pos_sensor = path("pos_sensor");
    let p_vel_sensor = path("vel_sensor");
    let p_frc_sensor = path("frc_sensor");

    let nodes = vec![
        // fsource.mechanical (C) <-> mass.a (Q) + frc_sensor (PowerRead)
        SimulationNode::new(
            NodeKind::Power(PowerKind::TranslationalMechanical),
            vec![
                SimulationEndpoint::new(
                    p_fsrc.clone(),
                    port("mechanical"),
                    None,
                    PortType::Power(PowerKind::TranslationalMechanical, PortCausality::C),
                ),
                SimulationEndpoint::new(
                    p_mass.clone(),
                    port("a"),
                    None,
                    PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
                ),
                SimulationEndpoint::new(
                    p_frc_sensor.clone(),
                    port("mechanical"),
                    None,
                    PortType::PowerRead(PowerKind::TranslationalMechanical),
                ),
            ],
        ),
        // mass.b (Q, unconnected power) observed by pos_sensor + vel_sensor
        SimulationNode::new(
            NodeKind::Power(PowerKind::TranslationalMechanical),
            vec![SimulationEndpoint::new(
                p_mass.clone(),
                port("b"),
                None,
                PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
            )],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::TranslationalMechanical),
            vec![SimulationEndpoint::new(
                p_pos_sensor.clone(),
                port("mechanical"),
                None,
                PortType::PowerRead(PowerKind::TranslationalMechanical),
            )],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::TranslationalMechanical),
            vec![SimulationEndpoint::new(
                p_vel_sensor.clone(),
                port("mechanical"),
                None,
                PortType::PowerRead(PowerKind::TranslationalMechanical),
            )],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                p_pos_sensor.clone(),
                port("output"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                p_vel_sensor.clone(),
                port("output"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        ),
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                p_frc_sensor.clone(),
                port("output"),
                None,
                PortType::Output(SignalKind::Scalar),
            )],
        ),
    ];
    let bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);

    let mut components = BTreeMap::new();
    components.insert(
        p_fsrc.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "force_source", 1).into(),
            &[("p_force", "10.0")],
            &bindings[&p_fsrc],
        ),
    );
    components.insert(
        p_mass.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "mass", 1).into(),
            &[("p_mass", "2.0")],
            &bindings[&p_mass],
        ),
    );
    components.insert(
        p_pos_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "position_sensor", 1).into(),
            &[],
            &bindings[&p_pos_sensor],
        ),
    );
    components.insert(
        p_vel_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "speed_sensor", 1).into(),
            &[],
            &bindings[&p_vel_sensor],
        ),
    );
    components.insert(
        p_frc_sensor.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "force_sensor", 1).into(),
            &[],
            &bindings[&p_frc_sensor],
        ),
    );

    let port_bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);
    let mut model = SimulationModel::new(
        "Force Mass".into(),
        evaluated_globals("0.0", "0.2", "0.001"),
        components,
        nodes,
        port_bindings,
    );
    let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
    let summary =
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
    assert_eq!(summary.steps_completed(), 200);

    let read_last = |p: &str| -> f64 {
        let arr = Array::open(store.clone(), p).unwrap();
        let last = arr.shape()[0].saturating_sub(1);
        let subset = ArraySubset::new_with_start_shape(vec![last], vec![1]).unwrap();
        let vals: Vec<f64> = arr.retrieve_array_subset(&subset).unwrap();
        vals[0]
    };

    assert!((read_last("/components/mass/b/velocity") - 1.0).abs() < 1e-6);
    assert!((read_last("/components/mass/b/position") - 0.1).abs() < 1e-6);
    assert!((read_last("/components/frc_sensor/output/value") - 10.0).abs() < 1e-6);
}

#[test]
fn velocity_source_and_rotational_components_step_cleanly() {
    let p_vsrc = path("vsource");
    let p_spring = path("spring");
    let p_support = path("support");
    let p_rot_spring = path("tspring");
    let p_inertia = path("inertia");

    let nodes = vec![
        SimulationNode::new(
            NodeKind::Power(PowerKind::TranslationalMechanical),
            vec![
                SimulationEndpoint::new(
                    p_vsrc.clone(),
                    port("mechanical"),
                    None,
                    PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
                ),
                SimulationEndpoint::new(
                    p_spring.clone(),
                    port("a"),
                    None,
                    PortType::Power(PowerKind::TranslationalMechanical, PortCausality::C),
                ),
            ],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::TranslationalMechanical),
            vec![
                SimulationEndpoint::new(
                    p_spring.clone(),
                    port("b"),
                    None,
                    PortType::Power(PowerKind::TranslationalMechanical, PortCausality::C),
                ),
                SimulationEndpoint::new(
                    p_support.clone(),
                    port("mechanical"),
                    None,
                    PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
                ),
            ],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::RotationalMechanical),
            vec![
                SimulationEndpoint::new(
                    p_rot_spring.clone(),
                    port("a"),
                    None,
                    PortType::Power(PowerKind::RotationalMechanical, PortCausality::C),
                ),
                SimulationEndpoint::new(
                    p_inertia.clone(),
                    port("a"),
                    None,
                    PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
                ),
            ],
        ),
        SimulationNode::new(
            NodeKind::Power(PowerKind::RotationalMechanical),
            vec![
                SimulationEndpoint::new(
                    p_rot_spring.clone(),
                    port("b"),
                    None,
                    PortType::Power(PowerKind::RotationalMechanical, PortCausality::C),
                ),
                SimulationEndpoint::new(
                    p_inertia.clone(),
                    port("b"),
                    None,
                    PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
                ),
            ],
        ),
    ];
    let bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);

    let mut components = BTreeMap::new();
    components.insert(
        p_vsrc.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "velocity_source", 1).into(),
            &[("p_velocity", "0.5")],
            &bindings[&p_vsrc],
        ),
    );
    components.insert(
        p_spring.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "linear_spring", 1).into(),
            &[("p_stiffness", "100.0")],
            &bindings[&p_spring],
        ),
    );
    components.insert(
        p_support.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "fixed_support", 1).into(),
            &[],
            &bindings[&p_support],
        ),
    );
    components.insert(
        p_rot_spring.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "torsional_spring", 1).into(),
            &[("p_stiffness", "50.0")],
            &bindings[&p_rot_spring],
        ),
    );
    components.insert(
        p_inertia.clone(),
        instantiate_with(
            &builtin_component_key!("mechanical", "rotational_inertia", 1).into(),
            &[
                ("p_moment_of_inertia", "0.2"),
                ("p_viscous_friction", "1.0"),
            ],
            &bindings[&p_inertia],
        ),
    );

    let port_bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);
    let mut model = SimulationModel::new(
        "Velocity and Rotational".into(),
        evaluated_globals("0.0", "0.2", "0.001"),
        components,
        nodes,
        port_bindings,
    );
    let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
    let summary =
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
    assert_eq!(summary.steps_completed(), 200);

    let arr = Array::open(store, "/components/vsource/mechanical/position").unwrap();
    let subset = ArraySubset::new_with_start_shape(vec![200], vec![1]).unwrap();
    let pos: Vec<f64> = arr.retrieve_array_subset(&subset).unwrap();
    assert!((pos[0] - 0.1).abs() < 1e-6);
}
