//! Pre-simulation node validation, component partitioning, and deterministic topological sorting.

use hrafnix_domain::port::{PortCausality, PortType};
use hrafnix_keys::ComponentPath;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_simulation_types::{
    ComponentPortBindings, NodeKind, SimulationComponentKind, SimulationModel, SimulationNode,
};
use std::collections::{BTreeMap, BTreeSet};

/// Validated, deterministically ordered execution schedule and port bindings for a
/// [`SimulationModel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionPlan {
    /// Topologically sorted directional signal components.
    signal_components: Vec<ComponentPath>,
    /// Loop-breaking signal components (a path-ordered prefix of `signal_components`) whose
    /// state is updated after every component completes a step.
    loop_breaking_components: Vec<ComponentPath>,
    /// Ordered TLM C-type components.
    c_components: Vec<ComponentPath>,
    /// Ordered TLM Q-type components.
    q_components: Vec<ComponentPath>,
    /// Ordered discrete Petri-net components.
    petri_net_components: Vec<ComponentPath>,
    /// Precomputed O(1) port-to-node bindings for each component.
    port_bindings: BTreeMap<ComponentPath, ComponentPortBindings>,
}

impl ExecutionPlan {
    /// Validates runtime node invariants, partitions components by simulation role, topologically
    /// sorts signal dependencies (rejecting algebraic loops), and precomputes port bindings.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] containing all discovered node-invariant or algebraic-loop
    /// errors.
    pub fn build(model: &SimulationModel) -> Result<Self, MessageCollector> {
        let mut diagnostics = MessageCollector::new();

        validate_nodes(model, &mut diagnostics);

        let mut signal_bucket = Vec::new();
        let mut c_bucket = Vec::new();
        let mut q_bucket = Vec::new();
        let mut petri_net_bucket = Vec::new();

        for (path, component) in model.components() {
            match component.kind() {
                SimulationComponentKind::Signal => signal_bucket.push(path.clone()),
                SimulationComponentKind::C => c_bucket.push(path.clone()),
                SimulationComponentKind::Q => q_bucket.push(path.clone()),
                SimulationComponentKind::PetriNet => petri_net_bucket.push(path.clone()),
            }
        }

        let (signal_components, loop_breaking_components) =
            sort_bucket(model, &signal_bucket, &mut diagnostics);
        let (c_components, _) = sort_bucket(model, &c_bucket, &mut diagnostics);
        let (q_components, _) = sort_bucket(model, &q_bucket, &mut diagnostics);
        let (petri_net_components, _) = sort_bucket(model, &petri_net_bucket, &mut diagnostics);

        if diagnostics.has_errors() {
            return Err(diagnostics);
        }

        // Components inserted through `components_mut()` after construction have no saved entry.
        let mut port_bindings = ComponentPortBindings::from_model(model);
        for path in model.components().keys() {
            port_bindings.entry(path.clone()).or_default();
        }

        Ok(Self {
            signal_components,
            loop_breaking_components,
            c_components,
            q_components,
            petri_net_components,
            port_bindings,
        })
    }

    /// Returns the topologically sorted signal components.
    #[must_use]
    pub fn signal_components(&self) -> &[ComponentPath] {
        &self.signal_components
    }

    /// Returns the path-ordered loop-breaking signal components that receive
    /// [`hrafnix_simulation_types::SimulationComponent::update_state`] after each step.
    #[must_use]
    pub fn loop_breaking_components(&self) -> &[ComponentPath] {
        &self.loop_breaking_components
    }

    /// Returns the ordered TLM C-type components.
    #[must_use]
    pub fn c_components(&self) -> &[ComponentPath] {
        &self.c_components
    }

    /// Returns the ordered TLM Q-type components.
    #[must_use]
    pub fn q_components(&self) -> &[ComponentPath] {
        &self.q_components
    }

    /// Returns the ordered discrete Petri-net components.
    #[must_use]
    pub fn petri_net_components(&self) -> &[ComponentPath] {
        &self.petri_net_components
    }

    /// Returns the precomputed port bindings keyed by component path.
    #[must_use]
    pub const fn port_bindings(&self) -> &BTreeMap<ComponentPath, ComponentPortBindings> {
        &self.port_bindings
    }
}

/// Validates that all node endpoints reference existing components, use port types supported by
/// the engine, and obey domain causality rules.
fn validate_nodes(model: &SimulationModel, diagnostics: &mut MessageCollector) {
    for (node_index, node) in model.nodes().iter().enumerate() {
        for endpoint in node.endpoints() {
            if matches!(endpoint.port_type(), PortType::BidirectionalSignal(_)) {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Component,
                        "simulation_bidirectional_signal_unsupported",
                    )
                    .with_object_path(object_path(endpoint.component()))
                    .with_param("port", endpoint.port().as_str())
                    .build(),
                );
            }
            if model.component(endpoint.component()).is_none() {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Component,
                        "simulation_node_unknown_component",
                    )
                    .with_object_path(object_path(endpoint.component()))
                    .with_param("port", endpoint.port().as_str())
                    .with_param("node", node_index.to_string())
                    .build(),
                );
            }
        }

        if !node.is_shared() {
            continue;
        }

        match node.kind() {
            NodeKind::Signal(_) => validate_shared_signal_node(node, node_index, diagnostics),
            NodeKind::Power(_) => {
                validate_shared_causal_node(
                    node,
                    node_index,
                    "simulation_power_node_invalid_causality",
                    diagnostics,
                );
            }
            NodeKind::PetriNet => {
                validate_shared_causal_node(
                    node,
                    node_index,
                    "simulation_petri_net_node_invalid_causality",
                    diagnostics,
                );
            }
        }
    }
}

/// Ensures a shared signal node has at most one directional output writer.
fn validate_shared_signal_node(
    node: &SimulationNode,
    node_index: usize,
    diagnostics: &mut MessageCollector,
) {
    let writers: Vec<_> = node
        .endpoints()
        .iter()
        .filter(|endpoint| matches!(endpoint.port_type(), PortType::Output(_)))
        .collect();

    if writers.len() > 1 {
        for writer in writers {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_signal_multiple_writers",
                )
                .with_object_path(object_path(writer.component()))
                .with_param("port", writer.port().as_str())
                .with_param("node", node_index.to_string())
                .build(),
            );
        }
    }
}

/// Ensures opposing causality on paired endpoints. Power nodes can also connect passive
/// observers to a single physical endpoint.
fn validate_shared_causal_node(
    node: &SimulationNode,
    node_index: usize,
    error_key: &'static str,
    diagnostics: &mut MessageCollector,
) {
    let mut c_count: usize = 0;
    let mut q_count: usize = 0;

    for endpoint in node.endpoints() {
        match endpoint.port_type().causality() {
            Some(PortCausality::C) => c_count = c_count.saturating_add(1),
            Some(PortCausality::Q) => q_count = q_count.saturating_add(1),
            None => {}
        }
    }

    let observed_single_power_port = matches!(node.kind(), NodeKind::Power(_))
        && matches!((c_count, q_count), (1, 0) | (0, 1))
        && node
            .endpoints()
            .iter()
            .all(|endpoint| NodeKind::from_port_type(endpoint.port_type()) == Some(node.kind()));

    if !observed_single_power_port && (c_count != 1 || q_count != 1) {
        let primary_path = node
            .endpoints()
            .first()
            .map(|endpoint| object_path(endpoint.component()));
        let mut builder =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, error_key)
                .with_param("c_count", c_count.to_string())
                .with_param("q_count", q_count.to_string())
                .with_param("node", node_index.to_string());
        if let Some(path) = primary_path {
            builder = builder.with_object_path(path);
        }
        diagnostics.push(builder.build());
    }
}

/// Deterministically topologically sorts `bucket` by directional signal dependencies using
/// Kahn's algorithm, returning the full execution order and the loop-breaking subset.
///
/// Components whose `breaks_algebraic_loop()` returns `true` (such as unit delays) write outputs
/// from internal state only, so they carry no same-step input dependencies. They are scheduled
/// first in component path order, which lets them break algebraic loops (including cycles made
/// only of loop breakers) independently of naming.
fn sort_bucket(
    model: &SimulationModel,
    bucket: &[ComponentPath],
    diagnostics: &mut MessageCollector,
) -> (Vec<ComponentPath>, Vec<ComponentPath>) {
    let (loop_breakers, direct_components): (Vec<ComponentPath>, Vec<ComponentPath>) =
        bucket.iter().cloned().partition(|path| {
            model
                .component(path)
                .is_some_and(hrafnix_simulation_types::SimulationComponent::breaks_algebraic_loop)
        });

    let mut sorted = Vec::with_capacity(bucket.len());
    sorted.extend(loop_breakers.iter().cloned());
    sorted.extend(sort_direct_components(
        model,
        &direct_components,
        diagnostics,
    ));
    (sorted, loop_breakers)
}

/// Deterministically topologically sorts direct (non-loop-breaking) components by directional
/// signal dependencies, reporting any algebraic loops.
fn sort_direct_components(
    model: &SimulationModel,
    direct_components: &[ComponentPath],
    diagnostics: &mut MessageCollector,
) -> Vec<ComponentPath> {
    if direct_components.is_empty() {
        return Vec::new();
    }

    let members: BTreeSet<&ComponentPath> = direct_components.iter().collect();
    let mut in_degree: BTreeMap<&ComponentPath, usize> =
        direct_components.iter().map(|path| (path, 0)).collect();
    let mut dependents: BTreeMap<&ComponentPath, BTreeSet<&ComponentPath>> = direct_components
        .iter()
        .map(|path| (path, BTreeSet::new()))
        .collect();

    for node in model.nodes() {
        if !matches!(node.kind(), NodeKind::Signal(_)) || !node.is_shared() {
            continue;
        }

        let Some(writer_endpoint) = node
            .endpoints()
            .iter()
            .find(|endpoint| matches!(endpoint.port_type(), PortType::Output(_)))
        else {
            continue;
        };

        let writer = writer_endpoint.component();
        if !members.contains(writer) {
            continue;
        }

        for endpoint in node.endpoints() {
            if !matches!(
                endpoint.port_type(),
                PortType::Input(_) | PortType::InputMulti(_)
            ) {
                continue;
            }
            let reader = endpoint.component();
            if !members.contains(reader) {
                continue;
            }
            if let Some(writer_dependents) = dependents.get_mut(writer)
                && writer_dependents.insert(reader)
                && let Some(degree) = in_degree.get_mut(reader)
            {
                *degree = degree.saturating_add(1);
            }
        }
    }

    let mut ready: BTreeSet<&ComponentPath> = in_degree
        .iter()
        .filter_map(|(&path, &degree)| (degree == 0).then_some(path))
        .collect();
    let mut sorted = Vec::with_capacity(direct_components.len());

    while let Some(current) = ready.pop_first() {
        sorted.push(current.clone());
        if let Some(children) = dependents.get(current) {
            for &child in children {
                if let Some(degree) = in_degree.get_mut(child) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 {
                        ready.insert(child);
                    }
                }
            }
        }
    }

    if sorted.len() < direct_components.len() {
        let remaining: Vec<&ComponentPath> = in_degree
            .iter()
            .filter_map(|(&path, &degree)| (degree > 0).then_some(path))
            .collect();
        for path in cyclic_components(&remaining, &dependents) {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_algebraic_loop",
                )
                .with_object_path(object_path(path))
                .build(),
            );
        }
    }

    sorted
}

/// Returns the path-ordered components of `remaining` that lie on a dependency cycle, using a
/// single linear-time strongly connected component pass (iterative Tarjan) over edges restricted
/// to `remaining`. Components merely downstream of an algebraic loop are excluded: only members
/// of multi-component SCCs and single components with a self-loop are reported.
fn cyclic_components<'a>(
    remaining: &[&'a ComponentPath],
    dependents: &BTreeMap<&'a ComponentPath, BTreeSet<&'a ComponentPath>>,
) -> Vec<&'a ComponentPath> {
    let index_of: BTreeMap<&ComponentPath, usize> = remaining
        .iter()
        .enumerate()
        .map(|(index, &path)| (path, index))
        .collect();
    let edges: Vec<Vec<usize>> = remaining
        .iter()
        .map(|path| {
            dependents
                .get(path)
                .into_iter()
                .flatten()
                .filter_map(|child| index_of.get(child).copied())
                .collect()
        })
        .collect();

    let mut states = vec![TarjanState::default(); remaining.len()];
    let mut scc_stack: Vec<usize> = Vec::new();
    let mut next_order: usize = 0;

    for root in 0..remaining.len() {
        if states.get(root).is_none_or(|state| state.order.is_some()) {
            continue;
        }
        // Each frame is (vertex, index of the next outgoing edge to visit).
        let mut call_stack: Vec<(usize, usize)> = Vec::new();
        visit(
            root,
            &mut states,
            &mut scc_stack,
            &mut call_stack,
            &mut next_order,
        );

        while let Some(&mut (vertex, ref mut edge_index)) = call_stack.last_mut() {
            let vertex_edges = edges.get(vertex).map_or(&[][..], Vec::as_slice);
            if let Some(&child) = vertex_edges.get(*edge_index) {
                *edge_index = edge_index.saturating_add(1);
                let Some(child_state) = states.get(child) else {
                    continue;
                };
                match child_state.order {
                    None => visit(
                        child,
                        &mut states,
                        &mut scc_stack,
                        &mut call_stack,
                        &mut next_order,
                    ),
                    Some(child_order) if child_state.on_stack => {
                        if let Some(state) = states.get_mut(vertex) {
                            state.low_link = state.low_link.min(child_order);
                        }
                    }
                    Some(_) => {}
                }
                continue;
            }

            call_stack.pop();
            let Some(&TarjanState {
                order, low_link, ..
            }) = states.get(vertex)
            else {
                continue;
            };
            if let Some(&(parent, _)) = call_stack.last()
                && let Some(parent_state) = states.get_mut(parent)
            {
                parent_state.low_link = parent_state.low_link.min(low_link);
            }
            if order != Some(low_link) {
                continue;
            }

            let mut members = Vec::new();
            while let Some(member) = scc_stack.pop() {
                if let Some(state) = states.get_mut(member) {
                    state.on_stack = false;
                }
                members.push(member);
                if member == vertex {
                    break;
                }
            }
            if members.len() > 1 || vertex_edges.contains(&vertex) {
                for member in members {
                    if let Some(state) = states.get_mut(member) {
                        state.cyclic = true;
                    }
                }
            }
        }
    }

    remaining
        .iter()
        .zip(states)
        .filter_map(|(&path, state)| state.cyclic.then_some(path))
        .collect()
}

/// Per-vertex bookkeeping for [`cyclic_components`].
#[derive(Debug, Clone, Copy, Default)]
struct TarjanState {
    /// Discovery order, or `None` while unvisited.
    order: Option<usize>,
    /// Smallest discovery order reachable through the vertex's DFS subtree on the stack.
    low_link: usize,
    /// Whether the vertex is on the SCC stack.
    on_stack: bool,
    /// Whether the vertex belongs to a dependency cycle.
    cyclic: bool,
}

/// Marks `vertex` discovered and pushes it onto the SCC and DFS stacks.
fn visit(
    vertex: usize,
    states: &mut [TarjanState],
    scc_stack: &mut Vec<usize>,
    call_stack: &mut Vec<(usize, usize)>,
    next_order: &mut usize,
) {
    if let Some(state) = states.get_mut(vertex) {
        state.order = Some(*next_order);
        state.low_link = *next_order;
        state.on_stack = true;
    }
    *next_order = next_order.saturating_add(1);
    scc_stack.push(vertex);
    call_stack.push((vertex, 0));
}

/// Builds a diagnostic object path from a component path.
pub(crate) fn object_path(path: &ComponentPath) -> Path {
    path.segments().iter().fold(
        Path::new(path.root().as_shareable_string().clone()),
        |acc, segment| acc.with_segment(segment.as_shareable_string().clone()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PowerKind, SignalKind};
    use hrafnix_expression_engine::prelude::ExpressionEngine;
    use hrafnix_keys::{ComponentKey, PortKey};
    use hrafnix_simulation_types::{
        CComponent, ComponentPortBindings, PetriNetComponent, PortData, QComponent,
        SignalComponent, SimulationComponent, SimulationContext, SimulationEndpoint,
    };

    #[derive(Debug)]
    struct DummySignal {
        breaks_loop: bool,
    }

    impl SignalComponent for DummySignal {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn breaks_algebraic_loop(&self) -> bool {
            self.breaks_loop
        }
    }

    #[derive(Debug)]
    struct DummyC;

    impl CComponent for DummyC {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }
    }

    #[derive(Debug)]
    struct DummyQ;

    impl QComponent for DummyQ {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }
    }

    #[derive(Debug)]
    struct DummyPetri;

    impl PetriNetComponent for DummyPetri {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }
    }

    fn path(name: &str) -> ComponentPath {
        ComponentPath::new(ComponentKey::new(name.into()).unwrap())
    }

    fn port(name: &str) -> PortKey {
        PortKey::new(name.into()).unwrap()
    }

    fn signal_node(src: &ComponentPath, dst: &ComponentPath) -> SimulationNode {
        SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![
                SimulationEndpoint::new(
                    src.clone(),
                    port("out"),
                    None,
                    PortType::Output(SignalKind::Scalar),
                ),
                SimulationEndpoint::new(
                    dst.clone(),
                    port("in"),
                    None,
                    PortType::Input(SignalKind::Scalar),
                ),
            ],
        )
    }

    fn build_model(
        components: Vec<(ComponentPath, SimulationComponent)>,
        nodes: Vec<SimulationNode>,
    ) -> SimulationModel {
        let engine = ExpressionEngine::new();
        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        SimulationModel::new(
            "Test".into(),
            engine.globals().clone(),
            components.into_iter().collect(),
            nodes,
            port_bindings,
        )
    }

    #[test]
    fn sorts_signal_chain_and_partitions_all_component_kinds() {
        // Deliberately name components in reverse alphabetical order relative to data flow:
        // source -> gain -> alpha_sink
        let source = path("source");
        let gain = path("gain");
        let alpha_sink = path("alpha_sink");
        let vol = path("vol");
        let orifice = path("orifice");
        let sensor = path("sensor");
        let petri = path("petri");

        let model = build_model(
            vec![
                (
                    alpha_sink.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    gain.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    source.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (vol.clone(), SimulationComponent::from_c(DummyC)),
                (orifice.clone(), SimulationComponent::from_q(DummyQ)),
                (
                    sensor.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    petri.clone(),
                    SimulationComponent::from_petri_net(DummyPetri),
                ),
            ],
            vec![
                signal_node(&source, &gain),
                signal_node(&gain, &alpha_sink),
                // C + Q + passive PowerRead observer is valid.
                SimulationNode::new(
                    NodeKind::Power(PowerKind::Hydraulic),
                    vec![
                        SimulationEndpoint::new(
                            vol.clone(),
                            port("p1"),
                            None,
                            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                        ),
                        SimulationEndpoint::new(
                            orifice.clone(),
                            port("p1"),
                            None,
                            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                        ),
                        SimulationEndpoint::new(
                            sensor,
                            port("p1"),
                            None,
                            PortType::PowerRead(PowerKind::Hydraulic),
                        ),
                    ],
                ),
            ],
        );

        let plan = ExecutionPlan::build(&model).unwrap();
        let signal_order = plan.signal_components();
        let pos_src = signal_order.iter().position(|p| *p == source).unwrap();
        let pos_gain = signal_order.iter().position(|p| *p == gain).unwrap();
        let pos_sink = signal_order.iter().position(|p| *p == alpha_sink).unwrap();
        assert!(pos_src < pos_gain && pos_gain < pos_sink);
        assert_eq!(plan.c_components(), &[vol]);
        assert_eq!(plan.q_components(), &[orifice]);
        assert_eq!(plan.petri_net_components(), &[petri]);
        assert_eq!(plan.port_bindings().len(), 7);
    }

    #[test]
    fn accepts_passive_observers_on_a_single_c_or_q_port() {
        for (causality, physical_component) in [
            (PortCausality::C, SimulationComponent::from_c(DummyC)),
            (PortCausality::Q, SimulationComponent::from_q(DummyQ)),
        ] {
            let observed = path("observed");
            let sensor = path("sensor");
            let kind = PowerKind::Hydraulic;
            let model = build_model(
                vec![
                    (observed.clone(), physical_component),
                    (
                        sensor.clone(),
                        SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                    ),
                ],
                vec![SimulationNode::new(
                    NodeKind::Power(kind),
                    vec![
                        SimulationEndpoint::new(
                            observed,
                            port("p1"),
                            None,
                            PortType::Power(kind, causality),
                        ),
                        SimulationEndpoint::new(
                            sensor,
                            port("p1"),
                            None,
                            PortType::PowerRead(kind),
                        ),
                    ],
                )],
            );
            ExecutionPlan::build(&model).unwrap();
        }
    }

    #[test]
    fn adds_empty_bindings_for_components_inserted_after_construction() {
        let late = path("late");
        let mut model = build_model(Vec::new(), Vec::new());
        model.components_mut().insert(
            late.clone(),
            SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
        );

        let plan = ExecutionPlan::build(&model).unwrap();
        assert_eq!(plan.signal_components(), std::slice::from_ref(&late));
        assert_eq!(
            plan.port_bindings().get(&late),
            Some(&ComponentPortBindings::new())
        );
    }

    #[test]
    fn detects_algebraic_loop_and_allows_unit_delay_to_break_it() {
        let a = path("a");
        let b = path("b");
        let downstream = path("downstream");

        // `downstream` reads the loop's output but is not part of the loop itself.
        let feedback = signal_node(&b, &a);
        let feedback = SimulationNode::new(feedback.kind(), {
            let mut endpoints = feedback.endpoints().to_vec();
            endpoints.push(SimulationEndpoint::new(
                downstream.clone(),
                port("in"),
                None,
                PortType::Input(SignalKind::Scalar),
            ));
            endpoints
        });
        let looping_model = build_model(
            vec![
                (
                    a.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    b.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    downstream,
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
            ],
            vec![signal_node(&a, &b), feedback],
        );

        let errors = ExecutionPlan::build(&looping_model).unwrap_err();
        let reported: Vec<String> = errors
            .iter()
            .map(|message| {
                assert_eq!(
                    message.translate_data().message_key().as_str(),
                    "simulation_algebraic_loop"
                );
                message.object_path().unwrap().to_string()
            })
            .collect();
        assert_eq!(reported, vec!["a", "b"]);

        // Making `b` a delay component breaks the cycle and schedules `b` before `a` so `b`
        // emits its previous-step/initial state before `a` evaluates.
        let broken_loop_model = build_model(
            vec![
                (
                    a.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    b.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: true }),
                ),
            ],
            vec![signal_node(&a, &b), signal_node(&b, &a)],
        );

        let plan = ExecutionPlan::build(&broken_loop_model).unwrap();
        assert_eq!(plan.signal_components(), &[b, a]);
    }

    #[test]
    fn schedules_delays_first_in_path_order_and_accepts_delay_only_cycles() {
        let source = path("source");
        let delay1 = path("delay1");
        let delay2 = path("delay2");

        for sink_name in ["alpha_sink", "zeta_sink"] {
            let sink = path(sink_name);
            let model = build_model(
                vec![
                    (
                        source.clone(),
                        SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                    ),
                    (
                        delay1.clone(),
                        SimulationComponent::from_signal(DummySignal { breaks_loop: true }),
                    ),
                    (
                        delay2.clone(),
                        SimulationComponent::from_signal(DummySignal { breaks_loop: true }),
                    ),
                    (
                        sink.clone(),
                        SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                    ),
                ],
                vec![
                    signal_node(&source, &delay1),
                    signal_node(&delay1, &delay2),
                    signal_node(&delay2, &sink),
                ],
            );

            let plan = ExecutionPlan::build(&model).unwrap();
            assert_eq!(
                plan.loop_breaking_components(),
                &[delay1.clone(), delay2.clone()]
            );
            assert_eq!(
                &plan.signal_components()[..2],
                plan.loop_breaking_components()
            );
        }

        let cycle_model = build_model(
            vec![
                (
                    delay1.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: true }),
                ),
                (
                    delay2.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: true }),
                ),
            ],
            vec![signal_node(&delay1, &delay2), signal_node(&delay2, &delay1)],
        );
        let plan = ExecutionPlan::build(&cycle_model).unwrap();
        assert_eq!(plan.signal_components(), &[delay1, delay2]);
    }

    #[test]
    fn detects_unknown_component_petri_net_causality_and_self_loop() {
        let missing = path("missing");
        let self_loop = path("self_loop");
        let p1 = path("p1");
        let p2 = path("p2");

        let model = build_model(
            vec![
                (
                    self_loop.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (p1.clone(), SimulationComponent::from_petri_net(DummyPetri)),
                (p2.clone(), SimulationComponent::from_petri_net(DummyPetri)),
            ],
            vec![
                SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        missing,
                        port("out"),
                        None,
                        PortType::Output(SignalKind::Scalar),
                    )],
                ),
                signal_node(&self_loop, &self_loop),
                SimulationNode::new(
                    NodeKind::PetriNet,
                    vec![
                        SimulationEndpoint::new(
                            p1,
                            port("pn"),
                            None,
                            PortType::PetriNet(PortCausality::Q),
                        ),
                        SimulationEndpoint::new(
                            p2,
                            port("pn"),
                            None,
                            PortType::PetriNet(PortCausality::Q),
                        ),
                    ],
                ),
            ],
        );

        let errors = ExecutionPlan::build(&model).unwrap_err();
        let keys: Vec<&str> = errors
            .iter()
            .map(|message| message.translate_data().message_key().as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "simulation_node_unknown_component",
                "simulation_petri_net_node_invalid_causality",
                "simulation_algebraic_loop",
            ]
        );
    }

    #[test]
    fn rejects_multiple_writers_invalid_power_causality_and_bidirectional_signals() {
        let s1 = path("s1");
        let s2 = path("s2");
        let c1 = path("c1");
        let c2 = path("c2");

        let model = build_model(
            vec![
                (
                    s1.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (
                    s2.clone(),
                    SimulationComponent::from_signal(DummySignal { breaks_loop: false }),
                ),
                (c1.clone(), SimulationComponent::from_c(DummyC)),
                (c2.clone(), SimulationComponent::from_c(DummyC)),
            ],
            vec![
                SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![
                        SimulationEndpoint::new(
                            s1.clone(),
                            port("out"),
                            None,
                            PortType::Output(SignalKind::Scalar),
                        ),
                        SimulationEndpoint::new(
                            s2,
                            port("out"),
                            None,
                            PortType::Output(SignalKind::Scalar),
                        ),
                    ],
                ),
                SimulationNode::new(
                    NodeKind::Power(PowerKind::Hydraulic),
                    vec![
                        SimulationEndpoint::new(
                            c1,
                            port("p1"),
                            None,
                            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                        ),
                        SimulationEndpoint::new(
                            c2,
                            port("p1"),
                            None,
                            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                        ),
                    ],
                ),
                SimulationNode::new(
                    NodeKind::Signal(SignalKind::Scalar),
                    vec![SimulationEndpoint::new(
                        s1,
                        port("bi"),
                        None,
                        PortType::BidirectionalSignal(SignalKind::Scalar),
                    )],
                ),
            ],
        );

        let errors = ExecutionPlan::build(&model).unwrap_err();
        let keys: Vec<&str> = errors
            .iter()
            .map(|message| message.translate_data().message_key().as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "simulation_signal_multiple_writers",
                "simulation_signal_multiple_writers",
                "simulation_power_node_invalid_causality",
                "simulation_bidirectional_signal_unsupported",
            ]
        );
    }
}
