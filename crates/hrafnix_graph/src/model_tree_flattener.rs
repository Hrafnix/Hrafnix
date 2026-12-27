use crate::diagnostics::builtin_unregistered_error;
use hrafnix_built_in_registry::registry;
use hrafnix_datastore::definition::{ConstraintObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_domain::connections::{can_connect, interface_matches};
use hrafnix_domain::constant::ConnectionEndpoint;
use hrafnix_domain::model_tree::{Component, Connection, InterfaceComponent, Model, Port};
use hrafnix_domain::model_tree_flattened::{
    Component as FlatComponent, Endpoint, Model as FlatModel, Node,
};
use hrafnix_domain::port::{PortCausality, PortType};
use hrafnix_domain::source::ComponentSource;
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_keys::{ComponentKey, ComponentPath, PortKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_validation::expression_validation::{
    verify_child_expressions, verify_model_document_expressions,
};
use std::collections::{BTreeMap, BTreeSet};

/// Flattens a resolved model tree into evaluated built-in components and shared simulation nodes.
///
/// Parameters are evaluated top-down: each instance's parameter expressions are evaluated
/// against its parent's evaluated parameters, variables, and the model's global settings,
/// and its constraints are checked against the result. Exposed ports alias the same attachment
/// on both sides of a component boundary. Each connected network becomes one simulation node;
/// multiports retain one distinct attachment per original wire.
///
/// Traversal and network discovery are iterative. No pairwise edges are generated.
///
/// Invalid wires, including direct multiport-to-multiport connections, are rejected. A node may
/// have at most one signal writer, two power attachments, and two Petri-net attachments. Wiring
/// checks reject wired required ports with no compatible built-in peer on another instance, but
/// do not replace file structure validation (for example, checks for unwired ports or canvas issues).
///
/// Returns no model on expression, constraint, registry, or wiring errors.
#[must_use]
pub fn flatten_model_tree(model: &Model) -> (Option<FlatModel>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();
    let Some((engine, parameters, variables)) = verify_model_document_expressions(
        model.parameter_definition(),
        model.variable_definition(),
        model.constraint_definition(),
        model.global_settings(),
        &mut diagnostics,
    ) else {
        return (None, diagnostics);
    };

    let mut components = BTreeMap::new();
    let mut topology = Topology::default();
    let mut stack = vec![Frame::new(
        0,
        (parameters, variables),
        model.components(),
        model.connections(),
        &[],
        &[],
    )];
    let mut next_instance = 1_usize;
    let mut path = Vec::new();

    while let Some(frame) = stack.last_mut() {
        if frame.child_instances.is_empty() && !frame.validate_ids(&path, &mut diagnostics) {
            topology.mark_failed(frame.instance);
            stack.pop();
            path.pop();
            continue;
        }
        if let Some(child) = frame.children.get(frame.child_instances.len()) {
            let instance = next_instance;
            next_instance = next_instance.saturating_add(1);
            frame.child_instances.push(instance);
            if let Some(user_frame) = visit_child(
                &engine,
                frame,
                child,
                instance,
                &path,
                &mut topology,
                &mut components,
                &mut diagnostics,
            ) {
                path.push(child.id());
                stack.push(user_frame);
            }
            continue;
        }

        let Some(finished) = stack.pop() else {
            break;
        };
        finished.connect(&path, &mut topology, &mut diagnostics);
        path.pop();
    }

    let nodes = topology.into_nodes(&mut diagnostics);
    if diagnostics.has_errors() {
        return (None, diagnostics);
    }
    let flat_model = FlatModel::new(
        model.display_name().clone(),
        engine.globals().clone(),
        components,
        nodes,
    );
    (Some(flat_model), diagnostics)
}

/// Evaluates the next child of `frame`, recording a built-in component directly.
///
/// Returns the frame to traverse next when the child is a user component that evaluated.
#[allow(clippy::too_many_arguments)]
fn visit_child<'a>(
    engine: &ExpressionEngine,
    frame: &Frame<'a>,
    child: &'a Component,
    instance: usize,
    ancestors: &[&ComponentKey],
    topology: &mut Topology<'a>,
    components: &mut BTreeMap<ComponentPath, FlatComponent>,
    diagnostics: &mut MessageCollector,
) -> Option<Frame<'a>> {
    match child {
        Component::BuiltIn(builtin) => {
            let source = ComponentSource::Builtin {
                key: builtin.key().clone(),
            };
            let Some(definition) = registry::get(builtin.key()) else {
                let diagnostic_path = document_item(ancestors, child.id().as_str());
                diagnostics.push(builtin_unregistered_error(builtin.key(), &diagnostic_path));
                topology.mark_failed(instance);
                return None;
            };
            let variable_definition = definition.variables().into_definition();
            let constraint_definition = ConstraintObjectDefinition::default();
            let Some((parameters, variables)) = verify_scoped_child_expressions(
                engine,
                frame,
                ancestors,
                child.id(),
                &source,
                builtin.parameters(),
                &variable_definition,
                &constraint_definition,
                diagnostics,
            ) else {
                topology.mark_failed(instance);
                return None;
            };

            let path = match ancestors.split_first() {
                None => ComponentPath::new(child.id().clone()),
                Some((&root, nested)) => ComponentPath::from_parts(
                    root.clone(),
                    nested
                        .iter()
                        .copied()
                        .chain(std::iter::once(child.id()))
                        .cloned()
                        .collect(),
                ),
            };
            topology.add_terminal(instance, path.clone());
            components.insert(
                path.clone(),
                FlatComponent::new(
                    path,
                    builtin.key().clone(),
                    builtin.ports().to_vec(),
                    parameters,
                    variables,
                ),
            );
            None
        }
        Component::User(user) => {
            let mut has_multi_port = false;
            for port in user.ports() {
                if port.port_type().is_multi_port() {
                    has_multi_port = true;
                    topology.mark_failed(instance);
                    diagnostics.push(
                        error("files_component_multi_port")
                            .with_param("port", port.id().as_str())
                            .with_param("type", port.port_type().as_str())
                            .with_object_path(
                                document_item(ancestors, child.id().as_str())
                                    .with_segment(port.id().as_str()),
                            )
                            .build(),
                    );
                }
            }
            let Some((parameters, variables)) = verify_scoped_child_expressions(
                engine,
                frame,
                ancestors,
                child.id(),
                user.source(),
                user.parameters(),
                user.variable_definition(),
                user.constraint_definition(),
                diagnostics,
            ) else {
                topology.mark_failed(instance);
                return None;
            };
            // Its boundary cannot alias nested attachments, so its contents would only cascade.
            if has_multi_port {
                return None;
            }

            Some(Frame::new(
                instance,
                (parameters, variables),
                user.components(),
                user.connections(),
                user.interface_components(),
                user.ports(),
            ))
        }
    }
}

/// Qualifies expression diagnostics only when evaluation emits messages.
#[allow(clippy::too_many_arguments)]
fn verify_scoped_child_expressions(
    engine: &ExpressionEngine,
    frame: &Frame<'_>,
    ancestors: &[&ComponentKey],
    id: &ComponentKey,
    source: &ComponentSource,
    parameters: &ParameterObjectFrozen,
    variables: &VariableObjectDefinition,
    constraints: &ConstraintObjectDefinition,
    diagnostics: &mut MessageCollector,
) -> Option<(ParameterObjectComputedData, VariableObjectComputedData)> {
    let mut messages = MessageCollector::new();
    let result = verify_child_expressions(
        engine,
        &frame.parameters,
        &frame.variables,
        &Path::new(id.as_shareable_string().clone()),
        source,
        parameters,
        variables,
        constraints,
        &mut messages,
    );
    if !messages.is_empty() {
        if let Some(prefix) = document_path(ancestors) {
            diagnostics.extend_with_object_path_prefix(&prefix, messages);
        } else {
            diagnostics.extend(messages);
        }
    }
    result
}

/// Builds a diagnostic object path from a component path.
fn object_path(path: &ComponentPath) -> Path {
    key_path(path.root(), path.segments())
}

/// Traversal state for the model root or one user component.
struct Frame<'a> {
    /// Unique instance index; the same index identifies the boundary from the parent document.
    instance: usize,
    /// This document's evaluated parameters.
    parameters: ParameterObjectComputedData,
    /// This document's evaluated variables.
    variables: VariableObjectComputedData,
    /// This document's child components.
    children: &'a [Component],
    /// This document's connections.
    connections: &'a [Connection],
    /// Aliases for this document's exposed ports.
    interfaces: &'a [InterfaceComponent],
    /// Port declarations shared with the instance in the parent document.
    ports: &'a [Port],
    /// Unique instance indices of the visited children, in document order.
    child_instances: Vec<usize>,
}

impl<'a> Frame<'a> {
    /// Creates traversal state for a document whose own expressions have been evaluated.
    fn new(
        instance: usize,
        (parameters, variables): (ParameterObjectComputedData, VariableObjectComputedData),
        children: &'a [Component],
        connections: &'a [Connection],
        interfaces: &'a [InterfaceComponent],
        ports: &'a [Port],
    ) -> Self {
        Self {
            instance,
            parameters,
            variables,
            children,
            connections,
            interfaces,
            ports,
            child_instances: Vec::with_capacity(children.len()),
        }
    }

    /// Rejects duplicate component IDs, port IDs, and exposed-port aliases before resolving wires.
    fn validate_ids(&self, path: &[&ComponentKey], diagnostics: &mut MessageCollector) -> bool {
        let mut ids = BTreeSet::new();
        let mut valid = true;
        for id in self
            .children
            .iter()
            .map(Component::id)
            .chain(self.interfaces.iter().map(InterfaceComponent::id))
        {
            if !ids.insert(id) {
                diagnostics.push(
                    error("files_duplicate_component_id")
                        .with_param("key", id.as_str())
                        .with_object_path(document_item(path, id.as_str()))
                        .build(),
                );
                valid = false;
            }
        }
        for child in self.children {
            let mut ports = BTreeSet::new();
            for port in child.ports().iter().map(Port::id) {
                if !ports.insert(port) {
                    diagnostics.push(
                        error("files_duplicate_port_id")
                            .with_param("key", port.as_str())
                            .with_object_path(
                                document_item(path, child.id().as_str())
                                    .with_segment(port.as_str()),
                            )
                            .build(),
                    );
                    valid = false;
                }
            }
        }
        let mut exposed_ports = BTreeSet::new();
        for port in self.interfaces.iter().map(InterfaceComponent::port) {
            if !exposed_ports.insert(port) {
                diagnostics.push(
                    error("files_duplicate_interface_component_port")
                        .with_param("key", port.as_str())
                        .with_object_path(document_item(path, port.as_str()))
                        .build(),
                );
                valid = false;
            }
        }
        valid
    }

    /// Adds original wires, using the same attachment for both sides of a boundary port.
    fn connect(
        self,
        path: &[&ComponentKey],
        topology: &mut Topology<'a>,
        diagnostics: &mut MessageCollector,
    ) {
        if self.connections.is_empty() {
            return;
        }
        let ports = DocumentPorts::new(
            self.instance,
            self.ports,
            self.interfaces,
            self.child_instances.into_iter().zip(self.children),
        );
        topology.connect(&ports, self.connections, path, diagnostics);
    }
}

/// A port as seen from one document, with its instance index in the whole tree.
#[derive(Clone, Copy)]
struct LocalPort {
    /// Global instance index; an interface uses the containing document's instance.
    instance: usize,
    /// Type as declared in this document.
    kind: PortType,
    /// Whether this port requires a connection.
    required: bool,
    /// Whether this end is on the inside of a component boundary.
    interface: bool,
}

/// Declared endpoints in a document, including its interface aliases.
struct DocumentPorts<'a>(BTreeMap<&'a ComponentKey, BTreeMap<&'a PortKey, LocalPort>>);

impl<'a> DocumentPorts<'a> {
    /// Indexes child ports and resolves interface aliases to the enclosing instance's ports.
    fn new(
        instance: usize,
        ports: &'a [Port],
        interfaces: &'a [InterfaceComponent],
        children: impl Iterator<Item = (usize, &'a Component)>,
    ) -> Self {
        let mut endpoints: BTreeMap<_, _> = children
            .map(|(instance, child)| {
                let ports: BTreeMap<_, _> = child
                    .ports()
                    .iter()
                    .map(|port| {
                        (
                            port.id(),
                            LocalPort {
                                instance,
                                kind: port.port_type(),
                                required: port.required(),
                                interface: false,
                            },
                        )
                    })
                    .collect();
                (child.id(), ports)
            })
            .collect();
        let exposed: BTreeMap<_, _> = ports
            .iter()
            .map(|port| (port.id(), port.port_type()))
            .collect();
        for interface in interfaces {
            let ports = endpoints.entry(interface.id()).or_default();
            if let Some(&kind) = exposed.get(interface.port()) {
                ports.insert(
                    interface.port(),
                    LocalPort {
                        instance,
                        kind,
                        required: false,
                        interface: true,
                    },
                );
            }
        }
        Self(endpoints)
    }

    /// Looks up a wire endpoint and diagnoses missing components and ports.
    fn resolve(
        &self,
        endpoint: &ConnectionEndpoint,
        document: &[&ComponentKey],
        diagnostics: &mut MessageCollector,
    ) -> Option<LocalPort> {
        let component = endpoint.component().as_str();
        let port = endpoint.port().as_str();
        let Some(ports) = self.0.get(endpoint.component()) else {
            diagnostics.push(
                error("files_connection_unknown_component")
                    .with_param("component", component)
                    .with_object_path(document_item(document, component))
                    .build(),
            );
            return None;
        };
        let Some(&declared) = ports.get(endpoint.port()) else {
            diagnostics.push(
                error("files_connection_unknown_port")
                    .with_param("component", component)
                    .with_param("port", port)
                    .with_object_path(document_item(document, component).with_segment(port))
                    .build(),
            );
            return None;
        };
        Some(declared)
    }
}

/// A single port is one attachment. A multiport gets a different attachment per original wire.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Attachment<'a> {
    /// Global instance index.
    instance: usize,
    /// Declared port identifier.
    port: &'a PortKey,
    /// Multiport wire index in peer order, before pruning.
    subport: Option<usize>,
}

impl<'a> Attachment<'a> {
    /// Identifies an attachment consistently regardless of the side of an interface.
    const fn new(port: &'a PortKey, local: LocalPort, subport: Option<usize>) -> Self {
        Self {
            instance: local.instance,
            port,
            subport,
        }
    }
}

/// Connectivity for one attachment.
struct Vertex<'a> {
    /// Port role used when checking the completed network.
    kind: PortType,
    /// Whether this port requires a connection.
    required: bool,
    /// Attachments connected by original wires.
    neighbors: Vec<Attachment<'a>>,
}

/// An undirected graph of original wires. Boundary vertices are aliases, not terminal ports.
#[derive(Default)]
struct Topology<'a> {
    /// Only built-in instances survive as simulation node endpoints.
    terminals: BTreeMap<usize, ComponentPath>,
    /// Instances that failed to flatten; their contribution to a network is unknown.
    failed: BTreeSet<usize>,
    /// Attachment adjacency lists, removed as networks are discovered.
    vertices: BTreeMap<Attachment<'a>, Vertex<'a>>,
}

impl<'a> Topology<'a> {
    /// Registers a built-in instance and its flat component path.
    fn add_terminal(&mut self, instance: usize, path: ComponentPath) {
        self.terminals.insert(instance, path);
    }

    /// Records an instance whose wires still resolve but whose contents were not flattened.
    fn mark_failed(&mut self, instance: usize) {
        self.failed.insert(instance);
    }

    /// Checks one document's wires and links their attachments.
    fn connect(
        &mut self,
        ports: &DocumentPorts<'_>,
        connections: &'a [Connection],
        document: &[&ComponentKey],
        diagnostics: &mut MessageCollector,
    ) {
        let mut seen = BTreeSet::new();
        let mut valid = Vec::with_capacity(connections.len());
        let mut multiport_peers: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for wire in connections {
            let (source, destination) = (wire.source(), wire.destination());
            let first = ports.resolve(source, document, diagnostics);
            let second = ports.resolve(destination, document, diagnostics);
            let (Some(first), Some(second)) = (first, second) else {
                continue;
            };
            let from = (source.component(), source.port());
            let to = (destination.component(), destination.port());
            let pair = if from <= to { (from, to) } else { (to, from) };
            if from == to {
                diagnostics.push(
                    error("files_connection_self")
                        .with_param("component", from.0.as_str())
                        .with_param("port", from.1.as_str())
                        .with_object_path(document_item(document, from.0.as_str()))
                        .build(),
                );
                continue;
            }
            let compatible = match (first.interface, second.interface) {
                (true, false) => interface_matches(first.kind, second.kind),
                (false, true) => interface_matches(second.kind, first.kind),
                _ => can_connect(first.kind, second.kind),
            };
            let direct_multiport_pair = match (first.kind, second.kind) {
                (
                    PortType::PowerMulti(first_kind, first_causality),
                    PortType::PowerMulti(second_kind, second_causality),
                ) => first_kind == second_kind && first_causality != second_causality,
                (
                    PortType::PetriNetMulti(first_causality),
                    PortType::PetriNetMulti(second_causality),
                ) => first_causality != second_causality,
                _ => false,
            };
            let key = if direct_multiport_pair {
                Some("design_model_node_multiport_connection")
            } else if !compatible {
                Some("files_connection_incompatible_ports")
            } else if !seen.insert(pair) {
                Some("files_connection_duplicate")
            } else {
                None
            };
            if let Some(key) = key {
                diagnostics.push(
                    error(key)
                        .with_param("source_component", from.0.as_str())
                        .with_param("source_port", from.1.as_str())
                        .with_param("destination_component", to.0.as_str())
                        .with_param("destination_port", to.1.as_str())
                        .with_object_path(document_item(document, from.0.as_str()))
                        .build(),
                );
                continue;
            }
            for (end, local, peer) in [(from, first, to), (to, second, from)] {
                if local.kind.is_multi_port() {
                    multiport_peers.entry(end).or_default().push(peer);
                }
            }
            valid.push((from, first, to, second));
        }
        for peers in multiport_peers.values_mut() {
            peers.sort_unstable();
        }
        // Duplicate wires are rejected, so each peer identifies one multiport subport.
        let subport = |end, local: LocalPort, peer| {
            local
                .kind
                .is_multi_port()
                .then(|| multiport_peers.get(&end)?.binary_search(&peer).ok())
                .flatten()
        };
        for (from, first, to, second) in valid {
            let source = Attachment::new(from.1, first, subport(from, first, to));
            let destination = Attachment::new(to.1, second, subport(to, second, from));
            self.link(source, first, destination);
            self.link(destination, second, source);
        }
    }

    /// Adds one direction of a physical wire to an adjacency list.
    fn link(&mut self, from: Attachment<'a>, port: LocalPort, to: Attachment<'a>) {
        self.vertices
            .entry(from)
            .or_insert_with(|| Vertex {
                kind: port.kind,
                required: port.required,
                neighbors: Vec::new(),
            })
            .neighbors
            .push(to);
    }

    /// Visits each attachment and original wire once, emitting only built-in attachments.
    fn into_nodes(mut self, diagnostics: &mut MessageCollector) -> Vec<Node> {
        let mut networks = Vec::new();
        let mut pruned_subports: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let mut pending = Vec::new();
        let mut wired_required_ports = BTreeMap::new();
        let mut node_required_ports = Vec::new();
        // Each entry stores a port type, its first owning instance, and whether it has another owner.
        let mut peer_types: Vec<(PortType, usize, bool)> = Vec::new();
        while let Some(start) = self.vertices.pop_first() {
            pending.push(start);
            let mut endpoints = Vec::new();
            let (mut writers, mut power_c, mut power_q, mut petri_net_c, mut petri_net_q) =
                (0_u8, 0_u8, 0_u8, 0_u8, 0_u8);
            let mut has_signal_input = false;
            let mut has_power_read = false;
            let mut first_multiport: Option<(&ComponentPath, &PortKey)> = None;
            let mut multiport_reported = false;
            let (mut first_c, mut first_q) = (None, None);
            let mut same_causality_pair = None;
            let mut touches_failed = false;
            let mut wiring_error_reported = false;
            while let Some((attachment, vertex)) = pending.pop() {
                touches_failed |= self.failed.contains(&attachment.instance);
                if let Some(path) = self.terminals.get(&attachment.instance) {
                    if vertex.required {
                        node_required_ports
                            .push(((attachment.instance, attachment.port), vertex.kind));
                    }
                    // Passive observers can require a peer but cannot satisfy one.
                    if !matches!(vertex.kind, PortType::PowerRead(_)) {
                        if let Some((_, owner, multiple_owners)) = peer_types
                            .iter_mut()
                            .find(|(kind, ..)| *kind == vertex.kind)
                        {
                            *multiple_owners |= *owner != attachment.instance;
                        } else {
                            peer_types.push((vertex.kind, attachment.instance, false));
                        }
                    }
                    let key = match vertex.kind {
                        PortType::Output(_) => {
                            writers = writers.saturating_add(1);
                            (writers == 2).then_some("design_model_node_multiple_writers")
                        }
                        PortType::Input(_) | PortType::InputMulti(_) => {
                            has_signal_input = true;
                            None
                        }
                        PortType::Power(_, causality) | PortType::PowerMulti(_, causality) => {
                            match causality {
                                PortCausality::C => {
                                    power_c = power_c.saturating_add(1);
                                }
                                PortCausality::Q => {
                                    power_q = power_q.saturating_add(1);
                                }
                            }
                            (power_c.saturating_add(power_q) == 3)
                                .then_some("design_model_node_too_many_power_ports")
                        }
                        PortType::PetriNet(causality) | PortType::PetriNetMulti(causality) => {
                            match causality {
                                PortCausality::C => {
                                    petri_net_c = petri_net_c.saturating_add(1);
                                }
                                PortCausality::Q => {
                                    petri_net_q = petri_net_q.saturating_add(1);
                                }
                            }
                            (petri_net_c.saturating_add(petri_net_q) == 3)
                                .then_some("design_model_node_too_many_petri_net_ports")
                        }
                        PortType::PowerRead(_) => {
                            has_power_read = true;
                            None
                        }
                        PortType::BidirectionalSignal(_) | PortType::Unknown => None,
                    };
                    if let Some(key) = key {
                        wiring_error_reported = true;
                        diagnostics.push(
                            error(key)
                                .with_object_path(
                                    object_path(path).with_segment(attachment.port.as_str()),
                                )
                                .build(),
                        );
                    }
                    if let Some(causality) = vertex.kind.causality() {
                        let slot = match causality {
                            PortCausality::C => &mut first_c,
                            PortCausality::Q => &mut first_q,
                        };
                        if let Some(first) = *slot {
                            same_causality_pair.get_or_insert((first, (path, attachment.port)));
                        } else {
                            *slot = Some((path, attachment.port));
                        }
                    }
                    if matches!(
                        vertex.kind,
                        PortType::PowerMulti(_, _) | PortType::PetriNetMulti(_)
                    ) {
                        if let Some((first_path, first_port)) = first_multiport {
                            if !multiport_reported {
                                multiport_reported = true;
                                wiring_error_reported = true;
                                diagnostics.push(
                                    error("design_model_node_multiport_connection")
                                        .with_param("source_component", first_path.to_string())
                                        .with_param("source_port", first_port.as_str())
                                        .with_param("destination_component", path.to_string())
                                        .with_param("destination_port", attachment.port.as_str())
                                        .with_object_path(
                                            object_path(path)
                                                .with_segment(attachment.port.as_str()),
                                        )
                                        .build(),
                                );
                            }
                        } else {
                            first_multiport = Some((path, attachment.port));
                        }
                    }
                    endpoints.push((path, attachment));
                }
                for neighbor in vertex.neighbors {
                    if let Some(vertex) = self.vertices.remove(&neighbor) {
                        pending.push((neighbor, vertex));
                    }
                }
            }
            if power_c.saturating_add(power_q) <= 2
                && petri_net_c.saturating_add(petri_net_q) <= 2
                && let Some(((first_path, first_port), (second_path, second_port))) =
                    same_causality_pair
            {
                wiring_error_reported = true;
                diagnostics.push(
                    error("files_connection_incompatible_ports")
                        .with_param("source_component", first_path.to_string())
                        .with_param("source_port", first_port.as_str())
                        .with_param("destination_component", second_path.to_string())
                        .with_param("destination_port", second_port.as_str())
                        .with_object_path(
                            object_path(second_path).with_segment(second_port.as_str()),
                        )
                        .build(),
                );
            }
            for (port @ (instance, _), kind) in node_required_ports.drain(..) {
                // A multiport only needs one satisfied attachment. A failed instance may
                // supply the missing peer and already has its own error; an incompatible
                // node has already been reported.
                let (_, satisfied) = wired_required_ports.entry(port).or_insert((kind, false));
                *satisfied |= touches_failed
                    || wiring_error_reported
                    || peer_types
                        .iter()
                        .any(|&(peer_kind, owner, multiple_owners)| {
                            (owner != instance || multiple_owners) && can_connect(kind, peer_kind)
                        });
            }
            peer_types.clear();
            if endpoints.len() >= 2
                && !(has_signal_input && writers == 0)
                && !(has_power_read && power_c == 0 && power_q == 0)
            {
                networks.push(endpoints);
            } else {
                for (_, attachment) in endpoints {
                    if let Some(subport) = attachment.subport {
                        pruned_subports
                            .entry((attachment.instance, attachment.port))
                            .or_default()
                            .push(subport);
                    }
                }
            }
        }
        for ((instance, port), (kind, satisfied)) in wired_required_ports {
            if !satisfied && let Some(path) = self.terminals.get(&instance) {
                let key = if matches!(kind, PortType::Input(_) | PortType::InputMulti(_)) {
                    "design_model_node_undriven_required_input"
                } else {
                    "design_model_node_missing_required_peer"
                };
                diagnostics.push(
                    error(key)
                        .with_param("component", path.to_string())
                        .with_param("port", port.as_str())
                        .with_object_path(object_path(path).with_segment(port.as_str()))
                        .build(),
                );
            }
        }
        for indices in pruned_subports.values_mut() {
            indices.sort_unstable();
        }
        networks
            .into_iter()
            .map(|network| {
                let mut endpoints: Vec<_> = network
                    .into_iter()
                    .map(|(path, attachment)| {
                        let subport = attachment.subport.map(|index| {
                            // Only distinct earlier indices count, preserving peer order.
                            let skipped = pruned_subports
                                .get(&(attachment.instance, attachment.port))
                                .map_or(0, |indices| indices.partition_point(|&i| i < index));
                            index.strict_sub(skipped)
                        });
                        Endpoint::new(path.clone(), attachment.port.clone(), subport)
                    })
                    .collect();
                endpoints.sort_unstable();
                Node::new(endpoints)
            })
            .collect()
    }
}

/// Creates a localized simulation wiring error.
fn error(key: &'static str) -> MessageBuilder {
    MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, key)
}

/// Qualifies a document-local object identifier with its instance path.
fn document_item(document: &[&ComponentKey], item: &str) -> Path {
    match document_path(document) {
        Some(path) => path.with_segment(item),
        None => Path::new(item),
    }
}

/// Materializes the traversal path for a diagnostic.
fn document_path(document: &[&ComponentKey]) -> Option<Path> {
    let (root, nested) = document.split_first()?;
    Some(key_path(root, nested.iter().copied()))
}

/// Joins a root key and nested keys into a diagnostic object path.
fn key_path<'k>(root: &ComponentKey, nested: impl IntoIterator<Item = &'k ComponentKey>) -> Path {
    nested.into_iter().fold(
        Path::new(root.as_shareable_string().clone()),
        |path, key| path.with_segment(key.as_shareable_string().clone()),
    )
}
