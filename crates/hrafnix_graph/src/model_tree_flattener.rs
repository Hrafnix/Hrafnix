use crate::diagnostics::builtin_unregistered_error;
use crate::model_tree::{Component, Connection, InterfaceComponent, Model, Port};
use crate::model_tree_flattened::{Component as FlatComponent, Endpoint, Model as FlatModel, Node};
use hrafnix_built_in_registry::registry;
use hrafnix_datastore::definition::{ConstraintObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_domain::connections::{can_connect, interface_matches};
use hrafnix_domain::constant::ConnectionEndpoint;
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
#[cfg(test)]
#[must_use]
pub(crate) fn flatten_model_tree(model: &Model) -> (Option<FlatModel>, MessageCollector) {
    flatten_model_tree_with_parameters(model, None)
}

/// Flattens `model` using optional overridden model parameter values instead of defaults.
#[must_use]
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub(crate) fn flatten_model_tree_with_parameters(
    model: &Model,
    model_parameters: Option<&ParameterObjectFrozen>,
) -> (Option<FlatModel>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();
    let Some((engine, parameters, variables)) = (if let Some(params) = model_parameters {
        hrafnix_validation::expression_validation::verify_model_document_expressions_with_parameters(
            params,
            model.variable_definition(),
            model.constraint_definition(),
            model.global_settings(),
            &mut diagnostics,
        )
    } else {
        verify_model_document_expressions(
            model.parameter_definition(),
            model.variable_definition(),
            model.constraint_definition(),
            model.global_settings(),
            &mut diagnostics,
        )
    }) else {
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use crate::model_tree::{
        BuiltInComponent, Component, Connection, InterfaceComponent, Model, Port, UserComponent,
    };
    use crate::model_tree_flattened::{Endpoint as FlatEndpoint, Node};
    use crate::model_tree_flattener::flatten_model_tree;
    use hrafnix_datastore::definition::{
        ConstraintDefinition, ConstraintObjectDefinition, NumberDefinition,
        ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_expression_engine::ComputedItem;
    use hrafnix_keys::{
        BuiltinComponentKey, ComponentKey, ComponentPath, PluginKey, PortKey, parameter_key,
        variable_key,
    };
    use hrafnix_model_settings::default_model_global_settings;
    use std::thread;

    fn key(name: &str) -> ComponentKey {
        ComponentKey::new(name.into()).unwrap()
    }

    fn port_key(name: &str) -> PortKey {
        PortKey::new(name.into()).unwrap()
    }

    fn sample_builtin(
        id: &str,
        ports: Vec<Port>,
        parameters: ParameterObjectDefinition,
    ) -> BuiltInComponent {
        BuiltInComponent::new(
            key(id),
            BuiltinComponentKey::new(PluginKey::new("signal".into()).unwrap(), key("gain"), 1),
            id.into(),
            ports,
            ParameterObjectFrozen::new(parameters),
        )
    }

    fn scalar_in(id: &str) -> Port {
        Port::new(port_key(id), PortType::Input(SignalKind::Scalar), false)
    }

    fn scalar_out(id: &str) -> Port {
        Port::new(port_key(id), PortType::Output(SignalKind::Scalar), false)
    }

    fn wire(first: (&str, &str), second: (&str, &str)) -> Connection {
        Connection::new(
            key(first.0),
            port_key(first.1),
            key(second.0),
            port_key(second.1),
        )
    }

    fn node(mut endpoints: Vec<FlatEndpoint>) -> Node {
        endpoints.sort_unstable();
        Node::new(endpoints)
    }

    fn wiring_model(components: Vec<Component>, connections: Vec<Connection>) -> Model {
        Model::new(
            "Wiring".into(),
            default_model_global_settings(),
            components,
            connections,
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        )
    }

    #[test]
    fn flattens_nested_user_components_evaluating_parameters_and_dissolving_boundaries() {
        let inner_leaf = sample_builtin(
            "leaf",
            vec![scalar_in("in"), scalar_out("out")],
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_leaf"),
                    NumberDefinition::new_with_default("Leaf", "v_sub * 2.0"),
                )
                .finish(),
        );
        let subsystem = UserComponent::new(
            key("sub"),
            "Subsystem".into(),
            ComponentSource::File {
                path: "sub.hxc".into(),
            },
            vec![scalar_in("sub_in"), scalar_out("sub_out")],
            vec![Component::BuiltIn(inner_leaf)],
            vec![
                InterfaceComponent::new(key("if_in"), port_key("sub_in")),
                InterfaceComponent::new(key("if_out"), port_key("sub_out")),
            ],
            vec![
                wire(("if_in", "sub_in"), ("leaf", "in")),
                wire(("leaf", "out"), ("if_out", "sub_out")),
            ],
            ParameterObjectFrozen::new(
                ParameterObjectDefinition::builder()
                    .with(
                        parameter_key!("p_sub"),
                        NumberDefinition::new_with_default("Sub", "p_root + 1.0"),
                    )
                    .finish(),
            ),
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_sub"),
                    NumberDefinition::new_with_default("SubVar", "p_sub * 3.0"),
                )
                .finish(),
            ConstraintObjectDefinition::default(),
        );

        let source = sample_builtin(
            "src",
            vec![scalar_out("out")],
            ParameterObjectDefinition::default(),
        );
        let sink = sample_builtin(
            "dst",
            vec![scalar_in("in")],
            ParameterObjectDefinition::default(),
        );

        let model = Model::new(
            "Root".into(),
            default_model_global_settings(),
            vec![
                Component::BuiltIn(source),
                Component::User(subsystem),
                Component::BuiltIn(sink),
            ],
            vec![
                Connection::new(key("src"), port_key("out"), key("sub"), port_key("sub_in")),
                Connection::new(key("sub"), port_key("sub_out"), key("dst"), port_key("in")),
            ],
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_root"),
                    NumberDefinition::new_with_default("Root", "4.0"),
                )
                .finish(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(
            diagnostics.is_empty(),
            "unexpected diagnostics: {diagnostics:?}"
        );
        let flat = flat.expect("model should flatten");

        assert_eq!(flat.display_name().as_str(), "Root");
        assert_eq!(flat.components().len(), 3);

        let src_path = ComponentPath::new(key("src"));
        let leaf_path = ComponentPath::from_parts(key("sub"), vec![key("leaf")]);
        let dst_path = ComponentPath::new(key("dst"));

        let leaf = flat
            .component(&leaf_path)
            .expect("nested leaf should exist");
        assert_eq!(
            leaf.parameters().get("p_leaf"),
            Some(&ComputedItem::Float(30.0))
        );

        let expected_nodes = vec![
            node(vec![
                FlatEndpoint::new(src_path, port_key("out"), None),
                FlatEndpoint::new(leaf_path.clone(), port_key("in"), None),
            ]),
            node(vec![
                FlatEndpoint::new(leaf_path, port_key("out"), None),
                FlatEndpoint::new(dst_path, port_key("in"), None),
            ]),
        ];
        assert_eq!(flat.nodes().len(), 2);
        for expected in &expected_nodes {
            assert!(
                flat.nodes().contains(expected),
                "missing expected node {expected:?} in {:?}",
                flat.nodes()
            );
        }
    }

    #[test]
    fn passthrough_user_component_shares_a_node_across_boundaries() {
        let passthrough = UserComponent::new(
            key("pass"),
            "Passthrough".into(),
            ComponentSource::File {
                path: "pass.hxc".into(),
            },
            vec![scalar_in("pass_in"), scalar_out("pass_out")],
            Vec::new(),
            vec![
                InterfaceComponent::new(key("if_in"), port_key("pass_in")),
                InterfaceComponent::new(key("if_out"), port_key("pass_out")),
            ],
            vec![wire(("if_in", "pass_in"), ("if_out", "pass_out"))],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let model = Model::new(
            "Passthrough Model".into(),
            default_model_global_settings(),
            vec![
                Component::BuiltIn(sample_builtin(
                    "src",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )),
                Component::User(passthrough),
                Component::BuiltIn(sample_builtin(
                    "dst",
                    vec![scalar_in("in")],
                    ParameterObjectDefinition::default(),
                )),
            ],
            vec![
                Connection::new(
                    key("src"),
                    port_key("out"),
                    key("pass"),
                    port_key("pass_in"),
                ),
                Connection::new(
                    key("pass"),
                    port_key("pass_out"),
                    key("dst"),
                    port_key("in"),
                ),
            ],
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(diagnostics.is_empty());
        let flat = flat.expect("passthrough model should flatten");

        assert_eq!(flat.components().len(), 2);
        assert_eq!(
            flat.nodes(),
            &[node(vec![
                FlatEndpoint::new(ComponentPath::new(key("src")), port_key("out"), None),
                FlatEndpoint::new(ComponentPath::new(key("dst")), port_key("in"), None),
            ])]
        );
    }

    #[test]
    fn reports_nested_object_path_and_returns_none_on_expression_or_constraint_error() {
        let bad_leaf = sample_builtin(
            "leaf",
            Vec::new(),
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_bad"),
                    NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
                )
                .finish(),
        );
        let inner = UserComponent::new(
            key("inner"),
            "Inner".into(),
            ComponentSource::File {
                path: "inner.hxc".into(),
            },
            Vec::new(),
            vec![Component::BuiltIn(bad_leaf)],
            Vec::new(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::builder()
                .with(ConstraintDefinition::new(
                    "1.0 > 2.0",
                    "inner constraint failed",
                ))
                .finish(),
        );
        let outer = UserComponent::new(
            key("outer"),
            "Outer".into(),
            ComponentSource::File {
                path: "outer.hxc".into(),
            },
            Vec::new(),
            vec![Component::User(inner)],
            Vec::new(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let model = Model::new(
            "Failing".into(),
            default_model_global_settings(),
            vec![Component::User(outer)],
            Vec::new(),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(flat.is_none());
        assert!(diagnostics.has_errors());

        let paths: Vec<String> = diagnostics
            .iter()
            .filter_map(|message| message.object_path().map(ToString::to_string))
            .collect();
        assert!(
            paths.iter().any(|path| path == "outer/inner/leaf"),
            "expected leaf error path outer/inner/leaf, got {paths:?}"
        );
        assert!(
            paths.iter().any(|path| path == "outer/inner"),
            "expected inner constraint error path outer/inner, got {paths:?}"
        );
    }

    #[test]
    fn flattens_deeply_nested_tree_without_stack_overflow() {
        const DEPTH: usize = 10_000;
        thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut node = Component::BuiltIn(sample_builtin(
                    "leaf",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                ));
                for _ in 0..DEPTH {
                    node = Component::User(UserComponent::new(
                        key("level"),
                        "Level".into(),
                        ComponentSource::File {
                            path: "level.hxc".into(),
                        },
                        Vec::new(),
                        vec![node],
                        Vec::new(),
                        Vec::new(),
                        ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                        VariableObjectDefinition::default(),
                        ConstraintObjectDefinition::default(),
                    ));
                }
                let model = Model::new(
                    "Deep".into(),
                    default_model_global_settings(),
                    vec![node],
                    Vec::new(),
                    ParameterObjectDefinition::default(),
                    VariableObjectDefinition::default(),
                    ConstraintObjectDefinition::default(),
                );

                let (flat, diagnostics) = flatten_model_tree(&model);
                assert!(diagnostics.is_empty());
                let flat = flat.expect("deep tree should flatten");
                assert_eq!(flat.components().len(), 1);
                let only_path = flat.components().keys().next().unwrap();
                assert_eq!(only_path.segments().len(), DEPTH);
                assert_eq!(only_path.last().as_str(), "leaf");
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn rejects_unregistered_builtin_at_its_nested_path() {
        let unknown = BuiltInComponent::new(
            key("ghost"),
            BuiltinComponentKey::new(
                PluginKey::new("signal".into()).unwrap(),
                key("not_registered"),
                1,
            ),
            "Ghost".into(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
        );
        let outer = UserComponent::new(
            key("outer"),
            "Outer".into(),
            ComponentSource::File {
                path: "outer.hxc".into(),
            },
            Vec::new(),
            vec![Component::BuiltIn(unknown)],
            Vec::new(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let model = Model::new(
            "Unregistered".into(),
            default_model_global_settings(),
            vec![Component::User(outer)],
            Vec::new(),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(flat.is_none());
        assert!(diagnostics.has_errors());
        assert!(
            diagnostics.iter().any(|message| message
                .object_path()
                .map(ToString::to_string)
                .as_deref()
                == Some("outer/ghost")),
            "expected error at outer/ghost, got {diagnostics:?}"
        );
    }

    #[test]
    fn keeps_distinct_multiport_attachments_on_the_same_signal_node() {
        let fan = UserComponent::new(
            key("fan"),
            "Fan".into(),
            ComponentSource::File {
                path: "fan.hxc".into(),
            },
            vec![scalar_in("a"), scalar_in("b")],
            vec![Component::BuiltIn(sample_builtin(
                "leaf",
                vec![Port::new(
                    port_key("in"),
                    PortType::InputMulti(SignalKind::Scalar),
                    false,
                )],
                ParameterObjectDefinition::default(),
            ))],
            vec![
                InterfaceComponent::new(key("if_a"), port_key("a")),
                InterfaceComponent::new(key("if_b"), port_key("b")),
            ],
            vec![
                wire(("if_a", "a"), ("leaf", "in")),
                wire(("if_b", "b"), ("leaf", "in")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let model = Model::new(
            "Fan Model".into(),
            default_model_global_settings(),
            vec![
                Component::BuiltIn(sample_builtin(
                    "src",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )),
                Component::User(fan),
            ],
            vec![
                Connection::new(key("src"), port_key("out"), key("fan"), port_key("a")),
                Connection::new(key("src"), port_key("out"), key("fan"), port_key("b")),
            ],
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(
            diagnostics.is_empty(),
            "unexpected diagnostics: {diagnostics:?}"
        );
        let flat = flat.expect("fan model should flatten");
        let leaf = ComponentPath::from_parts(key("fan"), vec![key("leaf")]);
        assert_eq!(
            flat.nodes(),
            &[node(vec![
                FlatEndpoint::new(ComponentPath::new(key("src")), port_key("out"), None),
                FlatEndpoint::new(leaf.clone(), port_key("in"), Some(0)),
                FlatEndpoint::new(leaf, port_key("in"), Some(1)),
            ])]
        );
    }

    #[test]
    fn collapses_deeply_nested_parallel_exposed_ports_without_exponential_blowup() {
        const DEPTH: usize = 32;

        let mut current = UserComponent::new(
            key("layer_0"),
            "Layer 0".into(),
            ComponentSource::File {
                path: "layer_0.hxc".into(),
            },
            vec![scalar_in("a"), scalar_in("b")],
            vec![Component::BuiltIn(sample_builtin(
                "leaf",
                vec![scalar_in("in")],
                ParameterObjectDefinition::default(),
            ))],
            vec![
                InterfaceComponent::new(key("if_a"), port_key("a")),
                InterfaceComponent::new(key("if_b"), port_key("b")),
            ],
            vec![
                wire(("if_a", "a"), ("leaf", "in")),
                wire(("if_b", "b"), ("leaf", "in")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );

        for level in 1..DEPTH {
            let child_key = key(&format!("layer_{}", level - 1));
            let name = format!("layer_{level}");
            current = UserComponent::new(
                key(&name),
                name.clone().into(),
                ComponentSource::File {
                    path: format!("{name}.hxc").into(),
                },
                vec![scalar_in("a"), scalar_in("b")],
                vec![Component::User(current)],
                vec![
                    InterfaceComponent::new(key("if_a"), port_key("a")),
                    InterfaceComponent::new(key("if_b"), port_key("b")),
                ],
                vec![
                    wire(("if_a", "a"), (child_key.as_str(), "a")),
                    wire(("if_a", "a"), (child_key.as_str(), "b")),
                    wire(("if_b", "b"), (child_key.as_str(), "a")),
                    wire(("if_b", "b"), (child_key.as_str(), "b")),
                ],
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
            );
        }

        let top_key = key(&format!("layer_{}", DEPTH - 1));
        let model = wiring_model(
            vec![
                Component::BuiltIn(sample_builtin(
                    "src",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )),
                Component::User(current),
            ],
            vec![
                wire(("src", "out"), (top_key.as_str(), "a")),
                wire(("src", "out"), (top_key.as_str(), "b")),
            ],
        );
        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let flat = flat.expect("deep fan model should flatten");

        let tail = (0..DEPTH - 1)
            .rev()
            .map(|level| key(&format!("layer_{level}")))
            .chain([key("leaf")])
            .collect();
        let leaf_path = ComponentPath::from_parts(top_key, tail);
        assert_eq!(
            flat.nodes(),
            &[node(vec![
                FlatEndpoint::new(ComponentPath::new(key("src")), port_key("out"), None),
                FlatEndpoint::new(leaf_path, port_key("in"), None),
            ])]
        );
    }

    #[test]
    fn independent_multiport_inputs_do_not_join_their_writers() {
        let model = |connections| {
            wiring_model(
                vec![
                    sample_builtin(
                        "first",
                        vec![scalar_out("out")],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                    sample_builtin(
                        "second",
                        vec![scalar_out("out")],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                    sample_builtin(
                        "sum",
                        vec![Port::new(
                            port_key("input"),
                            PortType::InputMulti(SignalKind::Scalar),
                            false,
                        )],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                ],
                connections,
            )
        };
        let first = || wire(("first", "out"), ("sum", "input"));
        let second = || wire(("sum", "input"), ("second", "out"));
        // Subports follow the connected peer, not the order of the original wires.
        for connections in [vec![first(), second()], vec![second(), first()]] {
            let (flat, diagnostics) = flatten_model_tree(&model(connections));
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
            let flat = flat.unwrap();
            assert_eq!(
                flat.nodes(),
                &[
                    node(vec![
                        FlatEndpoint::new(key("first").into(), port_key("out"), None),
                        FlatEndpoint::new(key("sum").into(), port_key("input"), Some(0)),
                    ]),
                    node(vec![
                        FlatEndpoint::new(key("second").into(), port_key("out"), None),
                        FlatEndpoint::new(key("sum").into(), port_key("input"), Some(1)),
                    ]),
                ]
            );
        }
    }

    #[test]
    fn a_wide_boundary_network_has_one_node_with_each_terminal_once() {
        const WIDTH: usize = 2_048;
        let port = || {
            Port::new(
                port_key("signal"),
                PortType::BidirectionalSignal(SignalKind::Scalar),
                false,
            )
        };
        let terminal = |id: &str| {
            sample_builtin(id, vec![port()], ParameterObjectDefinition::default()).into()
        };
        let mut inside = Vec::new();
        let mut outside = Vec::new();
        let mut inner_wires = Vec::new();
        let mut outer_wires = Vec::new();
        for index in 0..WIDTH {
            let inner = format!("inner_{index}");
            let outer = format!("outer_{index}");
            inside.push(terminal(&inner));
            outside.push(terminal(&outer));
            inner_wires.push(wire(("interface", "signal"), (&inner, "signal")));
            outer_wires.push(wire(("nested", "signal"), (&outer, "signal")));
        }
        outside.push(
            UserComponent::new(
                key("nested"),
                "Nested".into(),
                ComponentSource::File {
                    path: "nested.hxc".into(),
                },
                vec![port()],
                inside,
                vec![InterfaceComponent::new(
                    key("interface"),
                    port_key("signal"),
                )],
                inner_wires,
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
            )
            .into(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(outside, outer_wires));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let flat = flat.unwrap();
        assert_eq!(flat.nodes().len(), 1);
        assert_eq!(flat.nodes()[0].endpoints().len(), 2 * WIDTH);
        assert!(
            flat.nodes()[0]
                .endpoints()
                .windows(2)
                .all(|pair| pair[0] < pair[1]),
            "each terminal should appear exactly once"
        );
    }

    #[test]
    fn rejects_invalid_endpoints_even_without_file_validation() {
        let nested = UserComponent::new(
            key("nested"),
            "Nested".into(),
            ComponentSource::File {
                path: "nested.hxc".into(),
            },
            vec![scalar_out("actual")],
            vec![
                sample_builtin(
                    "source",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
            ],
            vec![InterfaceComponent::new(
                key("interface"),
                port_key("actual"),
            )],
            vec![
                wire(("missing", "out"), ("source", "bad_port")),
                wire(("source", "out"), ("interface", "out")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![nested.into()], vec![]));
        assert!(flat.is_none());
        let errors: Vec<_> = diagnostics
            .iter()
            .map(|message| {
                (
                    message.translate_data().message_key().as_str(),
                    message.object_path().unwrap().to_string(),
                )
            })
            .collect();
        for (key, path) in [
            ("files_connection_unknown_component", "nested/missing"),
            ("files_connection_unknown_port", "nested/source/bad_port"),
            ("files_connection_unknown_port", "nested/interface/out"),
        ] {
            assert!(errors.contains(&(key, path.to_owned())), "{errors:?}");
        }
    }

    #[test]
    fn rejects_multiple_writers_joined_through_a_subsystem() {
        let nested = UserComponent::new(
            key("nested"),
            "Nested".into(),
            ComponentSource::File {
                path: "nested.hxc".into(),
            },
            vec![scalar_in("input"), scalar_out("output")],
            vec![],
            vec![
                InterfaceComponent::new(key("if_in"), port_key("input")),
                InterfaceComponent::new(key("if_out"), port_key("output")),
            ],
            vec![wire(("if_in", "input"), ("if_out", "output"))],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let model = wiring_model(
            vec![
                sample_builtin(
                    "first",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
                sample_builtin(
                    "second",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
                sample_builtin(
                    "sink",
                    vec![scalar_in("in")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
                nested.into(),
            ],
            vec![
                wire(("first", "out"), ("nested", "input")),
                wire(("nested", "output"), ("sink", "in")),
                wire(("second", "out"), ("sink", "in")),
            ],
        );
        let (flat, diagnostics) = flatten_model_tree(&model);
        assert!(flat.is_none());
        assert_eq!(
            diagnostics.first().unwrap().translate_data().message_key(),
            "design_model_node_multiple_writers",
        );
    }

    #[test]
    fn validates_power_attachment_counts_and_rejects_direct_multiport_pairs() {
        use hrafnix_domain::port::PortCausality;
        let power_c = PortType::Power(PowerKind::Electric, PortCausality::C);
        let power_q = PortType::Power(PowerKind::Electric, PortCausality::Q);
        let multi_c = PortType::PowerMulti(PowerKind::Electric, PortCausality::C);
        let multi_q = PortType::PowerMulti(PowerKind::Electric, PortCausality::Q);
        let component = |id, kind| {
            sample_builtin(
                id,
                vec![Port::new(port_key("terminal"), kind, false)],
                ParameterObjectDefinition::default(),
            )
            .into()
        };
        let first_wire = || wire(("a", "terminal"), ("b", "terminal"));
        let second_wire = || wire(("b", "terminal"), ("c", "terminal"));

        let (flat, diagnostics) = flatten_model_tree(&wiring_model(
            vec![
                component("a", power_q),
                component("b", multi_c),
                component("c", power_q),
            ],
            vec![first_wire(), second_wire()],
        ));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let flat = flat.unwrap();
        assert_eq!(flat.nodes().len(), 2);
        assert_eq!(
            flat.nodes()
                .iter()
                .flat_map(Node::endpoints)
                .filter_map(FlatEndpoint::subport)
                .collect::<Vec<_>>(),
            vec![0, 1],
        );

        for (components, connections, key) in [
            (
                vec![
                    component("a", power_c),
                    component("b", power_q),
                    component("c", power_c),
                ],
                vec![first_wire(), second_wire()],
                "design_model_node_too_many_power_ports",
            ),
            (
                vec![component("a", multi_c), component("b", multi_q)],
                vec![first_wire()],
                "design_model_node_multiport_connection",
            ),
            (
                vec![component("a", power_c), component("b", power_c)],
                vec![first_wire()],
                "files_connection_incompatible_ports",
            ),
        ] {
            let (flat, diagnostics) = flatten_model_tree(&wiring_model(components, connections));
            assert!(flat.is_none());
            assert_eq!(
                diagnostics.first().unwrap().translate_data().message_key(),
                key
            );
        }
    }

    #[test]
    fn rejects_multiport_pairs_joined_through_user_component_boundaries() {
        use hrafnix_domain::port::PortCausality;
        for required in [false, true] {
            for (exposed, inner_multi, outer_multi) in [
                (
                    PortType::Power(PowerKind::Electric, PortCausality::C),
                    PortType::PowerMulti(PowerKind::Electric, PortCausality::C),
                    PortType::PowerMulti(PowerKind::Electric, PortCausality::Q),
                ),
                (
                    PortType::PetriNet(PortCausality::C),
                    PortType::PetriNetMulti(PortCausality::C),
                    PortType::PetriNetMulti(PortCausality::Q),
                ),
            ] {
                let wrapper = UserComponent::new(
                    key("wrap"),
                    "Wrapper".into(),
                    ComponentSource::File {
                        path: "wrap.hxc".into(),
                    },
                    vec![Port::new(port_key("terminal"), exposed, false)],
                    vec![Component::BuiltIn(sample_builtin(
                        "inner",
                        vec![Port::new(port_key("terminal"), inner_multi, required)],
                        ParameterObjectDefinition::default(),
                    ))],
                    vec![InterfaceComponent::new(key("if_t"), port_key("terminal"))],
                    vec![wire(("if_t", "terminal"), ("inner", "terminal"))],
                    ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                    VariableObjectDefinition::default(),
                    ConstraintObjectDefinition::default(),
                );
                let outer = sample_builtin(
                    "outer",
                    vec![Port::new(port_key("terminal"), outer_multi, required)],
                    ParameterObjectDefinition::default(),
                );
                let (flat, diagnostics) = flatten_model_tree(&wiring_model(
                    vec![wrapper.into(), outer.into()],
                    vec![wire(("wrap", "terminal"), ("outer", "terminal"))],
                ));
                assert!(flat.is_none());
                assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
                assert_eq!(
                    diagnostics.first().unwrap().translate_data().message_key(),
                    "design_model_node_multiport_connection",
                );
            }
        }
    }

    #[test]
    fn skips_undriven_signal_input_fanout_when_exposed_input_is_unconnected() {
        let fan = UserComponent::new(
            key("fan"),
            "Fan".into(),
            ComponentSource::File {
                path: "fan.hxc".into(),
            },
            vec![scalar_in("input")],
            vec![
                sample_builtin(
                    "first",
                    vec![scalar_in("in")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
                sample_builtin(
                    "second",
                    vec![scalar_in("in")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
            ],
            vec![InterfaceComponent::new(key("if_in"), port_key("input"))],
            vec![
                wire(("if_in", "input"), ("first", "in")),
                wire(("if_in", "input"), ("second", "in")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![fan.into()], vec![]));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let flat = flat.expect("unconnected optional input fan-out should flatten");
        assert!(flat.nodes().is_empty(), "{:?}", flat.nodes());
    }

    #[test]
    fn compacts_multiport_subports_after_pruning_an_unconnected_exposed_input() {
        let writer = |id| {
            sample_builtin(
                id,
                vec![scalar_out("out")],
                ParameterObjectDefinition::default(),
            )
            .into()
        };
        let wrapper = UserComponent::new(
            key("wrapper"),
            "Wrapper".into(),
            ComponentSource::File {
                path: "wrapper.hxc".into(),
            },
            vec![scalar_in("input")],
            vec![
                writer("zulu"),
                writer("alpha"),
                sample_builtin(
                    "sum",
                    vec![Port::new(
                        port_key("input"),
                        PortType::InputMulti(SignalKind::Scalar),
                        false,
                    )],
                    ParameterObjectDefinition::default(),
                )
                .into(),
            ],
            vec![InterfaceComponent::new(key("middle"), port_key("input"))],
            vec![
                wire(("zulu", "out"), ("sum", "input")),
                wire(("middle", "input"), ("sum", "input")),
                wire(("alpha", "out"), ("sum", "input")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![wrapper.into()], vec![]));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let flat = flat.unwrap();
        let path = |id| ComponentPath::from((key("wrapper"), key(id)));
        assert_eq!(
            flat.nodes(),
            &[
                node(vec![
                    FlatEndpoint::new(path("zulu"), port_key("out"), None),
                    FlatEndpoint::new(path("sum"), port_key("input"), Some(1)),
                ]),
                node(vec![
                    FlatEndpoint::new(path("alpha"), port_key("out"), None),
                    FlatEndpoint::new(path("sum"), port_key("input"), Some(0)),
                ]),
            ]
        );
    }

    #[test]
    fn rejects_duplicate_siblings_even_without_wires() {
        let child =
            || sample_builtin("duplicate", vec![], ParameterObjectDefinition::default()).into();
        let wrapper = UserComponent::new(
            key("wrapper"),
            "Wrapper".into(),
            ComponentSource::File {
                path: "wrapper.hxc".into(),
            },
            vec![],
            vec![child(), child()],
            vec![],
            vec![],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![wrapper.into()], vec![]));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        let message = diagnostics.first().unwrap();
        assert_eq!(
            message.translate_data().message_key(),
            "files_duplicate_component_id"
        );
        assert_eq!(
            message.object_path().unwrap().to_string(),
            "wrapper/duplicate"
        );
    }

    #[test]
    fn rejects_duplicate_exposed_port_aliases_before_joining_internal_wires() {
        let bus = || {
            Port::new(
                port_key("bus"),
                PortType::BidirectionalSignal(SignalKind::Scalar),
                false,
            )
        };
        let child =
            |id| sample_builtin(id, vec![bus()], ParameterObjectDefinition::default()).into();
        let wrapper = UserComponent::new(
            key("wrapper"),
            "Wrapper".into(),
            ComponentSource::File {
                path: "wrapper.hxc".into(),
            },
            vec![bus()],
            vec![child("alpha"), child("beta")],
            vec![
                InterfaceComponent::new(key("first"), port_key("bus")),
                InterfaceComponent::new(key("second"), port_key("bus")),
            ],
            vec![
                wire(("first", "bus"), ("alpha", "bus")),
                wire(("second", "bus"), ("beta", "bus")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![wrapper.into()], vec![]));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        let message = diagnostics.first().unwrap();
        assert_eq!(
            message.translate_data().message_key(),
            "files_duplicate_interface_component_port"
        );
        assert_eq!(message.object_path().unwrap().to_string(), "wrapper/bus");
    }

    #[test]
    fn rejects_duplicate_port_ids_in_either_declaration_order() {
        for ports in [
            vec![scalar_in("signal"), scalar_out("signal")],
            vec![scalar_out("signal"), scalar_in("signal")],
        ] {
            let writer = sample_builtin(
                "writer",
                vec![scalar_out("out")],
                ParameterObjectDefinition::default(),
            );
            let wrapper = UserComponent::new(
                key("wrapper"),
                "Wrapper".into(),
                ComponentSource::File {
                    path: "wrapper.hxc".into(),
                },
                ports,
                vec![writer.into()],
                vec![InterfaceComponent::new(
                    key("interface"),
                    port_key("signal"),
                )],
                vec![wire(("interface", "signal"), ("writer", "out"))],
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
            );
            let sink = sample_builtin(
                "sink",
                vec![scalar_in("in")],
                ParameterObjectDefinition::default(),
            );
            let (flat, diagnostics) = flatten_model_tree(&wiring_model(
                vec![wrapper.into(), sink.into()],
                vec![wire(("wrapper", "signal"), ("sink", "in"))],
            ));
            assert!(flat.is_none());
            assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
            let message = diagnostics.first().unwrap();
            assert_eq!(
                message.translate_data().message_key(),
                "files_duplicate_port_id"
            );
            assert_eq!(message.object_path().unwrap().to_string(), "wrapper/signal");
        }
    }

    #[test]
    fn wired_required_signal_inputs_need_a_flattened_writer() {
        for (kind, add_writer) in [
            (PortType::Input(SignalKind::Scalar), false),
            (PortType::InputMulti(SignalKind::Scalar), false),
            (PortType::InputMulti(SignalKind::Scalar), true),
        ] {
            let wrapper = UserComponent::new(
                key("wrapper"),
                "Wrapper".into(),
                ComponentSource::File {
                    path: "wrapper.hxc".into(),
                },
                vec![scalar_out("out")],
                vec![],
                vec![InterfaceComponent::new(key("if_out"), port_key("out"))],
                vec![],
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
            );
            let sink = sample_builtin(
                "sink",
                vec![Port::new(port_key("in"), kind, true)],
                ParameterObjectDefinition::default(),
            );
            let mut components = vec![wrapper.into(), sink.into()];
            let mut connections = vec![wire(("wrapper", "out"), ("sink", "in"))];
            if add_writer {
                components.push(
                    sample_builtin(
                        "writer",
                        vec![scalar_out("out")],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                );
                connections.push(wire(("writer", "out"), ("sink", "in")));
            }

            let (flat, diagnostics) = flatten_model_tree(&wiring_model(components, connections));
            if add_writer {
                assert!(diagnostics.is_empty(), "{diagnostics:?}");
                assert_eq!(flat.unwrap().nodes().len(), 1);
            } else {
                assert!(flat.is_none());
                assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
                let message = diagnostics.first().unwrap();
                assert_eq!(
                    message.translate_data().message_key(),
                    "design_model_node_undriven_required_input"
                );
                assert_eq!(message.object_path().unwrap().to_string(), "sink/in");
            }
        }
    }

    #[test]
    fn wired_required_physical_ports_need_a_flattened_peer() {
        let power_c = PortType::Power(PowerKind::Electric, PortCausality::C);
        let power_q = PortType::Power(PowerKind::Electric, PortCausality::Q);
        let observer = PortType::PowerRead(PowerKind::Electric);
        for (required, exposed, passive_port) in [
            (power_c, power_q, Some(observer)),
            (observer, power_c, None),
            (
                PortType::PetriNetMulti(PortCausality::C),
                PortType::PetriNet(PortCausality::Q),
                None,
            ),
        ] {
            for has_peer in [false, true] {
                let peer = || {
                    sample_builtin(
                        "peer",
                        vec![Port::new(port_key("p"), exposed, false)],
                        ParameterObjectDefinition::default(),
                    )
                    .into()
                };
                let wrapper = UserComponent::new(
                    key("wrapper"),
                    "Wrapper".into(),
                    ComponentSource::File {
                        path: "wrapper.hxc".into(),
                    },
                    vec![Port::new(port_key("p"), exposed, false)],
                    has_peer.then(peer).into_iter().collect(),
                    vec![InterfaceComponent::new(key("interface"), port_key("p"))],
                    has_peer
                        .then(|| wire(("interface", "p"), ("peer", "p")))
                        .into_iter()
                        .collect(),
                    ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                    VariableObjectDefinition::default(),
                    ConstraintObjectDefinition::default(),
                );
                let sink = sample_builtin(
                    "sink",
                    vec![Port::new(port_key("p"), required, true)],
                    ParameterObjectDefinition::default(),
                );
                let mut components = vec![sink.into(), wrapper.into()];
                let mut connections = vec![wire(("sink", "p"), ("wrapper", "p"))];
                if let Some(kind) = passive_port {
                    components.push(
                        sample_builtin(
                            "observer",
                            vec![Port::new(port_key("p"), kind, false)],
                            ParameterObjectDefinition::default(),
                        )
                        .into(),
                    );
                    connections.push(wire(("sink", "p"), ("observer", "p")));
                }
                let (flat, diagnostics) =
                    flatten_model_tree(&wiring_model(components, connections));
                if has_peer {
                    assert!(diagnostics.is_empty(), "{diagnostics:?}");
                    assert_eq!(flat.unwrap().nodes().len(), 1);
                } else {
                    assert!(flat.is_none(), "{required:?}");
                    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
                    let message = diagnostics.first().unwrap();
                    assert_eq!(
                        message.translate_data().message_key(),
                        "design_model_node_missing_required_peer"
                    );
                    assert_eq!(message.object_path().unwrap().to_string(), "sink/p");
                }
            }
        }
    }

    #[test]
    fn a_passthrough_cannot_make_a_components_own_output_satisfy_its_required_input() {
        let passthrough = UserComponent::new(
            key("passthrough"),
            "Passthrough".into(),
            ComponentSource::File {
                path: "passthrough.hxc".into(),
            },
            vec![scalar_in("in"), scalar_out("out")],
            vec![],
            vec![
                InterfaceComponent::new(key("if_in"), port_key("in")),
                InterfaceComponent::new(key("if_out"), port_key("out")),
            ],
            vec![wire(("if_in", "in"), ("if_out", "out"))],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let gain = sample_builtin(
            "gain",
            vec![
                Port::new(port_key("in"), PortType::Input(SignalKind::Scalar), true),
                scalar_out("out"),
            ],
            ParameterObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(
            vec![gain.into(), passthrough.into()],
            vec![
                wire(("gain", "out"), ("passthrough", "in")),
                wire(("passthrough", "out"), ("gain", "in")),
            ],
        ));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        let message = diagnostics.first().unwrap();
        assert_eq!(
            message.translate_data().message_key(),
            "design_model_node_undriven_required_input"
        );
        assert_eq!(message.object_path().unwrap().to_string(), "gain/in");
    }

    #[test]
    fn failed_writer_does_not_report_its_wired_required_input_as_unconnected() {
        let wrapper = |mut children: Vec<Component>, parameters: ParameterObjectDefinition| {
            children.push(
                sample_builtin(
                    "writer",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::default(),
                )
                .into(),
            );
            UserComponent::new(
                key("source"),
                "Source".into(),
                ComponentSource::File {
                    path: "source.hxc".into(),
                },
                vec![scalar_out("out")],
                children,
                vec![InterfaceComponent::new(key("if_out"), port_key("out"))],
                vec![wire(("writer", "out"), ("if_out", "out"))],
                ParameterObjectFrozen::new(parameters),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
            )
            .into()
        };
        let duplicate =
            || sample_builtin("duplicate", vec![], ParameterObjectDefinition::default());
        let sources: Vec<(&str, Component)> = vec![
            (
                "unregistered builtin",
                BuiltInComponent::new(
                    key("source"),
                    BuiltinComponentKey::new(
                        PluginKey::new("signal".into()).unwrap(),
                        key("not_registered"),
                        1,
                    ),
                    "Source".into(),
                    vec![scalar_out("out")],
                    ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                )
                .into(),
            ),
            (
                "builtin expression error",
                sample_builtin(
                    "source",
                    vec![scalar_out("out")],
                    ParameterObjectDefinition::builder()
                        .with(
                            parameter_key!("p_bad"),
                            NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
                        )
                        .finish(),
                )
                .into(),
            ),
            (
                "user expression error",
                wrapper(
                    vec![],
                    ParameterObjectDefinition::builder()
                        .with(
                            parameter_key!("p_bad"),
                            NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
                        )
                        .finish(),
                ),
            ),
            (
                "user duplicate ids",
                wrapper(
                    vec![duplicate().into(), duplicate().into()],
                    ParameterObjectDefinition::default(),
                ),
            ),
        ];
        for (case, source) in sources {
            let sink = sample_builtin(
                "sink",
                vec![Port::new(
                    port_key("in"),
                    PortType::Input(SignalKind::Scalar),
                    true,
                )],
                ParameterObjectDefinition::default(),
            );
            let (flat, diagnostics) = flatten_model_tree(&wiring_model(
                vec![source, sink.into()],
                vec![wire(("source", "out"), ("sink", "in"))],
            ));
            assert!(flat.is_none(), "{case}");
            assert!(diagnostics.has_errors(), "{case}");
            assert!(
                diagnostics.iter().all(|message| {
                    message.translate_data().message_key()
                        != "design_model_node_undriven_required_input"
                }),
                "{case}: {diagnostics:?}"
            );
        }
    }

    #[test]
    fn rejects_exposed_multiport_on_user_component() {
        use hrafnix_domain::port::PortCausality;
        let invalid = UserComponent::new(
            key("bad"),
            "Bad".into(),
            ComponentSource::File {
                path: "bad.hxc".into(),
            },
            vec![Port::new(
                port_key("terminal"),
                PortType::PowerMulti(PowerKind::Electric, PortCausality::C),
                false,
            )],
            vec![],
            vec![],
            vec![],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![invalid.into()], vec![]));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(
            diagnostics.first().unwrap().translate_data().message_key(),
            "files_component_multi_port",
        );
    }

    #[test]
    fn exposed_multiport_on_user_component_does_not_cascade_missing_peer_errors() {
        use hrafnix_domain::port::PortCausality;
        let inner_a = sample_builtin(
            "a",
            vec![Port::new(
                port_key("out"),
                PortType::Output(SignalKind::Scalar),
                false,
            )],
            ParameterObjectDefinition::default(),
        );
        let inner_b = sample_builtin(
            "b",
            vec![Port::new(
                port_key("in"),
                PortType::Input(SignalKind::Scalar),
                false,
            )],
            ParameterObjectDefinition::default(),
        );
        let inner_terminal = sample_builtin(
            "inner",
            vec![Port::new(
                port_key("terminal"),
                PortType::PowerMulti(PowerKind::Electric, PortCausality::C),
                true,
            )],
            ParameterObjectDefinition::default(),
        );
        let invalid = UserComponent::new(
            key("bad"),
            "Bad".into(),
            ComponentSource::File {
                path: "bad.hxc".into(),
            },
            vec![Port::new(
                port_key("terminal"),
                PortType::PowerMulti(PowerKind::Electric, PortCausality::C),
                false,
            )],
            vec![inner_a.into(), inner_b.into(), inner_terminal.into()],
            vec![InterfaceComponent::new(
                key("if_terminal"),
                port_key("terminal"),
            )],
            vec![
                wire(("a", "out"), ("b", "in")),
                wire(("a", "out"), ("missing", "in")),
                wire(("if_terminal", "terminal"), ("inner", "terminal")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let peer = sample_builtin(
            "peer",
            vec![Port::new(
                port_key("q"),
                PortType::Power(PowerKind::Electric, PortCausality::Q),
                true,
            )],
            ParameterObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(
            vec![invalid.into(), peer.into()],
            vec![wire(("peer", "q"), ("bad", "terminal"))],
        ));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(
            diagnostics.first().unwrap().translate_data().message_key(),
            "files_component_multi_port",
        );
    }

    #[test]
    fn rejects_more_than_two_petri_net_attachments_on_one_node() {
        use hrafnix_domain::port::PortCausality;
        let component = |id, kind| {
            sample_builtin(
                id,
                vec![Port::new(port_key("p"), kind, false)],
                ParameterObjectDefinition::default(),
            )
            .into()
        };
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(
            vec![
                component("a", PortType::PetriNet(PortCausality::Q)),
                component("b", PortType::PetriNetMulti(PortCausality::C)),
                component("c", PortType::PetriNet(PortCausality::Q)),
            ],
            vec![wire(("a", "p"), ("b", "p")), wire(("b", "p"), ("c", "p"))],
        ));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert_eq!(flat.unwrap().nodes().len(), 2);

        let (flat, diagnostics) = flatten_model_tree(&wiring_model(
            vec![
                component("a", PortType::PetriNet(PortCausality::C)),
                component("b", PortType::PetriNet(PortCausality::Q)),
                component("c", PortType::PetriNet(PortCausality::C)),
            ],
            vec![wire(("a", "p"), ("b", "p")), wire(("b", "p"), ("c", "p"))],
        ));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(
            diagnostics.first().unwrap().translate_data().message_key(),
            "design_model_node_too_many_petri_net_ports",
        );
    }

    #[test]
    fn power_read_observes_power_node_without_counting_toward_causality_limit() {
        use hrafnix_domain::port::PortCausality;
        let component = |id, kind| {
            sample_builtin(
                id,
                vec![Port::new(port_key("p"), kind, false)],
                ParameterObjectDefinition::default(),
            )
            .into()
        };
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(
            vec![
                component("c", PortType::Power(PowerKind::Electric, PortCausality::C)),
                component("q", PortType::Power(PowerKind::Electric, PortCausality::Q)),
                component("s", PortType::PowerRead(PowerKind::Electric)),
            ],
            vec![wire(("c", "p"), ("q", "p")), wire(("c", "p"), ("s", "p"))],
        ));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        let flat = flat.expect("power-read observer should share C/Q power node");
        assert_eq!(flat.nodes().len(), 1);
        assert_eq!(flat.nodes()[0].endpoints().len(), 3);
    }

    #[test]
    fn rejects_same_causality_power_ports_joined_through_unconnected_interface() {
        use hrafnix_domain::port::PortCausality;
        let power_c = PortType::Power(PowerKind::Electric, PortCausality::C);
        let wrapper = UserComponent::new(
            key("wrap"),
            "Wrapper".into(),
            ComponentSource::File {
                path: "wrap.hxc".into(),
            },
            vec![Port::new(port_key("p"), power_c, false)],
            vec![
                sample_builtin(
                    "first",
                    vec![Port::new(port_key("p"), power_c, true)],
                    ParameterObjectDefinition::default(),
                )
                .into(),
                sample_builtin(
                    "second",
                    vec![Port::new(port_key("p"), power_c, true)],
                    ParameterObjectDefinition::default(),
                )
                .into(),
            ],
            vec![InterfaceComponent::new(key("if_p"), port_key("p"))],
            vec![
                wire(("if_p", "p"), ("first", "p")),
                wire(("if_p", "p"), ("second", "p")),
            ],
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        let (flat, diagnostics) = flatten_model_tree(&wiring_model(vec![wrapper.into()], vec![]));
        assert!(flat.is_none());
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(
            diagnostics.first().unwrap().translate_data().message_key(),
            "files_connection_incompatible_ports",
        );
    }

    #[test]
    fn rejects_three_same_causality_required_ports_without_missing_peer_cascade() {
        use hrafnix_domain::port::PortCausality;
        for (port_type, expected_key) in [
            (
                PortType::Power(PowerKind::Electric, PortCausality::C),
                "design_model_node_too_many_power_ports",
            ),
            (
                PortType::PetriNet(PortCausality::C),
                "design_model_node_too_many_petri_net_ports",
            ),
        ] {
            let wrapper = UserComponent::new(
                key("wrap"),
                "Wrapper".into(),
                ComponentSource::File {
                    path: "wrap.hxc".into(),
                },
                vec![Port::new(port_key("p"), port_type, false)],
                vec![
                    sample_builtin(
                        "first",
                        vec![Port::new(port_key("p"), port_type, true)],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                    sample_builtin(
                        "second",
                        vec![Port::new(port_key("p"), port_type, true)],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                    sample_builtin(
                        "third",
                        vec![Port::new(port_key("p"), port_type, true)],
                        ParameterObjectDefinition::default(),
                    )
                    .into(),
                ],
                vec![InterfaceComponent::new(key("if_p"), port_key("p"))],
                vec![
                    wire(("if_p", "p"), ("first", "p")),
                    wire(("if_p", "p"), ("second", "p")),
                    wire(("if_p", "p"), ("third", "p")),
                ],
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
                VariableObjectDefinition::default(),
                ConstraintObjectDefinition::default(),
            );
            let (flat, diagnostics) =
                flatten_model_tree(&wiring_model(vec![wrapper.into()], vec![]));
            assert!(flat.is_none());
            assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
            assert_eq!(
                diagnostics.first().unwrap().translate_data().message_key(),
                expected_key,
            );
        }
    }
}
