//! Exhaustive runtime smoke test verifying every registered built-in simulation
//! component initializes, steps, and finalizes cleanly with its declared ports.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use hrafnix_built_in_registry::registry;
use hrafnix_datastore::editable::ItemEditable;
use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
};
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, ComponentPath, PortKey};
mod common;

use common::evaluated_globals;
use hrafnix_simulation::{NoopOutputSink, SimulationEngine, SimulationOptions};
use hrafnix_simulation_types::{NodeKind, SimulationEndpoint, SimulationModel, SimulationNode};
use std::collections::BTreeMap;

#[test]
fn every_registered_builtin_component_initializes_and_steps_cleanly() {
    let engine = ExpressionEngine::new();
    let comp_path = ComponentPath::new(ComponentKey::new("dut".into()).unwrap());
    let mut tested = 0_usize;

    for definition in registry::definitions() {
        let key: BuiltinComponentKey = definition.key().into();
        let mut frozen_params =
            ParameterObjectFrozen::new(definition.parameters().into_definition());
        if key.plugin().as_str() == "signal" && key.component_key().as_str() == "additive_noise" {
            let mut editable = frozen_params.thaw();
            editable
                .edit_item("p_seed", |item| {
                    if let ItemEditable::Integer(seed) = item {
                        seed.set("42");
                    }
                    Ok(())
                })
                .unwrap();
            frozen_params = editable.freeze();
        }
        let vars = VariableObjectFrozen::new(definition.variables().into_definition());
        let (eval_params, p_msgs) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&frozen_params));
        assert!(p_msgs.is_empty(), "{key} parameter errors: {p_msgs:?}");
        let (eval_vars, v_msgs) =
            engine.evaluate_variables(&eval_params, &VariableObjectInputData::new(&vars));
        assert!(v_msgs.is_empty(), "{key} variable errors: {v_msgs:?}");

        let mut nodes = Vec::new();
        let mut src_paths = Vec::new();
        let drive_nonzero_signals =
            key.plugin().as_str() == "signal" && key.component_key().as_str() == "divide";
        for (idx, port_def) in definition.ports().iter().enumerate() {
            let port_key: PortKey = port_def.id().into();
            let port_type = port_def.port_type();
            let node_kind = NodeKind::from_port_type(port_type)
                .unwrap_or_else(|| panic!("{key} port {port_key} has unsupported type"));
            let is_multi = port_type.is_multi_port();
            if is_multi {
                for subport in 0..2 {
                    nodes.push(SimulationNode::new(
                        node_kind,
                        vec![SimulationEndpoint::new(
                            comp_path.clone(),
                            port_key.clone(),
                            Some(subport),
                            port_type,
                        )],
                    ));
                }
            } else if drive_nonzero_signals
                && matches!(port_type, hrafnix_domain::port::PortType::Input(_))
            {
                let src_path =
                    ComponentPath::new(ComponentKey::new(format!("src_{idx}").into()).unwrap());
                src_paths.push(src_path.clone());
                nodes.push(SimulationNode::new(
                    node_kind,
                    vec![
                        SimulationEndpoint::new(
                            src_path,
                            PortKey::new("output".into()).unwrap(),
                            None,
                            hrafnix_domain::port::PortType::Output(
                                hrafnix_domain::port::SignalKind::Scalar,
                            ),
                        ),
                        SimulationEndpoint::new(comp_path.clone(), port_key, None, port_type),
                    ],
                ));
            } else {
                nodes.push(SimulationNode::new(
                    node_kind,
                    vec![SimulationEndpoint::new(
                        comp_path.clone(),
                        port_key,
                        None,
                        port_type,
                    )],
                ));
            }
        }

        let bindings_by_comp = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);
        let empty_bindings = hrafnix_simulation_types::ComponentPortBindings::new();
        let dut_bindings = bindings_by_comp.get(&comp_path).unwrap_or(&empty_bindings);
        let component = registry::create_component(&key, &eval_params, &eval_vars, dut_bindings)
            .unwrap()
            .unwrap_or_else(|err| panic!("failed to create {key}: {err:?}"));

        let mut components = BTreeMap::new();
        components.insert(comp_path.clone(), component);
        for src_path in src_paths {
            let const_key: BuiltinComponentKey =
                hrafnix_keys::builtin_component_key!("signal", "constant", 1).into();
            let const_def = registry::get(&const_key).unwrap();
            let mut c_params = ParameterObjectFrozen::new(const_def.parameters().into_definition());
            let mut c_edit = c_params.thaw();
            c_edit
                .edit_item("p_value", |item| {
                    if let ItemEditable::Number(num) = item {
                        num.set("1.0");
                    }
                    Ok(())
                })
                .unwrap();
            c_params = c_edit.freeze();
            let c_vars = VariableObjectFrozen::new(const_def.variables().into_definition());
            let (c_eval_p, _) =
                engine.evaluate_parameters(&ParameterObjectInputData::new(&c_params));
            let (c_eval_v, _) =
                engine.evaluate_variables(&c_eval_p, &VariableObjectInputData::new(&c_vars));
            let src_bindings = bindings_by_comp.get(&src_path).unwrap_or(&empty_bindings);
            let src_comp =
                registry::create_component(&const_key, &c_eval_p, &c_eval_v, src_bindings)
                    .unwrap()
                    .unwrap();
            components.insert(src_path, src_comp);
        }

        let mut model = SimulationModel::new(
            format!("smoke_{key}").into(),
            evaluated_globals("0.0", "0.005", "0.001"),
            components,
            nodes,
            bindings_by_comp,
        );

        let mut sink = NoopOutputSink;
        let summary = SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink)
            .unwrap_or_else(|err| panic!("{key} failed during simulation: {err:?}"));
        assert_eq!(summary.steps_completed(), 5, "{key} step count mismatch");
        tested = tested.saturating_add(1);
    }

    assert_eq!(tested, 198, "expected all 198 built-in components");
}
