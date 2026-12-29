//! Integration tests exercising built-in signal sources, math blocks, and `unit_delay`.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::float_arithmetic,
    clippy::float_cmp
)]

use hrafnix_built_in_registry::registry;
use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::port::{PortType, SignalKind};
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

fn instantiate_default(
    key: &BuiltinComponentKey,
    ports: &hrafnix_simulation_types::ComponentPortBindings,
) -> SimulationComponent {
    let engine = ExpressionEngine::new();
    let definition = registry::get(key).unwrap();
    let params = ParameterObjectFrozen::new(definition.parameters().into_definition());
    let vars = VariableObjectFrozen::new(definition.variables().into_definition());
    let (eval_params, _) = engine.evaluate_parameters(&ParameterObjectInputData::new(&params));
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
fn simulates_signal_sources_math_and_unit_delay_feedback_loop() {
    // Feedback accumulator: `const(1.0)` + `delay(0.0)` -> `add` -> `delay`, plus `gain(1.0)`,
    // `step`, `ramp`, `sine`, `time`, `dt`, `mul`, `div`, `sum`, `sub`.
    let p_const = path("const_one");
    let p_add = path("accum_add");
    let p_delay = path("accum_delay");
    let p_step = path("step_src");
    let p_ramp = path("ramp_src");
    let p_sine = path("sine_src");
    let p_time = path("time_src");
    let p_dt = path("dt_src");
    let p_gain = path("gain_blk");
    let p_mul = path("mul_blk");
    let p_div = path("div_blk");
    let p_sum = path("sum_blk");
    let p_diff = path("sub_blk");

    let out_ep = |c: &ComponentPath| {
        SimulationEndpoint::new(
            c.clone(),
            port("output"),
            None,
            PortType::Output(SignalKind::Scalar),
        )
    };
    let in_ep = |c: &ComponentPath, p: &str| {
        SimulationEndpoint::new(
            c.clone(),
            port(p),
            None,
            PortType::Input(SignalKind::Scalar),
        )
    };
    let multi_in_ep = |c: &ComponentPath, p: &str, idx: usize| {
        SimulationEndpoint::new(
            c.clone(),
            port(p),
            Some(idx),
            PortType::InputMulti(SignalKind::Scalar),
        )
    };

    let nodes = vec![
        // const_one.output -> accum_add.in1, gain.input, mul.in1, div.in2, sum.input[0], sub.insub[0]
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![
                out_ep(&p_const),
                in_ep(&p_add, "in1"),
                in_ep(&p_gain, "input"),
                in_ep(&p_mul, "in1"),
                in_ep(&p_div, "in2"),
                multi_in_ep(&p_sum, "input", 0),
                multi_in_ep(&p_diff, "insub", 0),
            ],
        ),
        // accum_delay.output -> accum_add.in2 (feedback loop broken by unit_delay!)
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![out_ep(&p_delay), in_ep(&p_add, "in2")],
        ),
        // accum_add.output -> accum_delay.input, mul.in2, div.in1, sum.input[1], sub.insum[0]
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![
                out_ep(&p_add),
                in_ep(&p_delay, "input"),
                in_ep(&p_mul, "in2"),
                in_ep(&p_div, "in1"),
                multi_in_ep(&p_sum, "input", 1),
                multi_in_ep(&p_diff, "insum", 0),
            ],
        ),
        // Standalone outputs for remaining blocks
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_step)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_ramp)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_sine)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_time)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_dt)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_gain)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_mul)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_div)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_sum)]),
        SimulationNode::new(NodeKind::Signal(SignalKind::Scalar), vec![out_ep(&p_diff)]),
    ];
    let bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);

    let mut components = BTreeMap::new();
    components.insert(
        p_const.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "constant", 1).into(),
            &bindings[&p_const],
        ),
    );
    components.insert(
        p_add.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "add", 1).into(),
            &bindings[&p_add],
        ),
    );
    components.insert(
        p_delay.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "unit_delay", 1).into(),
            &bindings[&p_delay],
        ),
    );
    components.insert(
        p_step.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "step", 1).into(),
            &bindings[&p_step],
        ),
    );
    components.insert(
        p_ramp.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "ramp", 1).into(),
            &bindings[&p_ramp],
        ),
    );
    components.insert(
        p_sine.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "sine_wave", 1).into(),
            &bindings[&p_sine],
        ),
    );
    components.insert(
        p_time.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "time", 1).into(),
            &bindings[&p_time],
        ),
    );
    components.insert(
        p_dt.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "timestep", 1).into(),
            &bindings[&p_dt],
        ),
    );
    components.insert(
        p_gain.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "gain", 1).into(),
            &bindings[&p_gain],
        ),
    );
    components.insert(
        p_mul.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "multiply", 1).into(),
            &bindings[&p_mul],
        ),
    );
    components.insert(
        p_div.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "divide", 1).into(),
            &bindings[&p_div],
        ),
    );
    components.insert(
        p_sum.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "sum", 1).into(),
            &bindings[&p_sum],
        ),
    );
    components.insert(
        p_diff.clone(),
        instantiate_default(
            &builtin_component_key!("signal", "subtract", 1).into(),
            &bindings[&p_diff],
        ),
    );

    let port_bindings = hrafnix_simulation_types::ComponentPortBindings::from_nodes(&nodes);
    // 5 steps of 0.5 s: t = 0.0, 0.5, 1.0, 1.5, 2.0, 2.5
    let mut model = SimulationModel::new(
        "Signal Builtins".into(),
        evaluated_globals("0.0", "2.5", "0.5"),
        components,
        nodes,
        port_bindings,
    );
    let (mut sink, store) = ZarrOutputSink::in_memory(ZarrOutputOptions::new());
    let summary =
        SimulationEngine::run(&mut model, &SimulationOptions::default(), &mut sink).unwrap();
    assert_eq!(summary.steps_completed(), 5);

    let read = |path: &str| -> Vec<f64> {
        let arr = Array::open(store.clone(), path).unwrap();
        let subset = ArraySubset::new_with_start_shape(vec![0], vec![6]).unwrap();
        arr.retrieve_array_subset(&subset).unwrap()
    };

    // Accumulator y[k] = 1 + y[k-1]: the delay latches its input after init and each step.
    assert_eq!(
        read("/components/accum_add/output/value"),
        vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    );
    // Step (default step_time=1.0, base=0.0, amp=1.0)
    assert_eq!(
        read("/components/step_src/output/value"),
        vec![0.0, 0.0, 1.0, 1.0, 1.0, 1.0]
    );
    // Ramp (default start=1.0, stop=2.0, base=0.0, amp=1.0)
    assert_eq!(
        read("/components/ramp_src/output/value"),
        vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0]
    );
    // Time & timestep
    assert_eq!(
        read("/components/time_src/output/value"),
        vec![0.0, 0.5, 1.0, 1.5, 2.0, 2.5]
    );
    assert_eq!(read("/components/dt_src/output/value"), vec![0.5; 6]);
    // Sum(1 + accum) and Sub(accum - 1)
    assert_eq!(
        read("/components/sum_blk/output/value"),
        vec![2.0, 3.0, 4.0, 5.0, 6.0, 7.0]
    );
    assert_eq!(
        read("/components/sub_blk/output/value"),
        vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0]
    );
    // Multiply(1 * accum) and Divide(accum / 1)
    assert_eq!(
        read("/components/mul_blk/output/value"),
        vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    );
    assert_eq!(
        read("/components/div_blk/output/value"),
        vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    );
}
