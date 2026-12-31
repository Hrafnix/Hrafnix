use camino::Utf8Path;
use hrafnix_domain::connections::{can_connect, interface_matches};
use hrafnix_domain::constant::{
    ComponentInstance, Connection, ConnectionEndpoint, InterfaceComponent, Port,
};
use hrafnix_domain::port::PortType;
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::data::component_instance::ComponentInstance as FileInstance;
use hrafnix_files::formats::component::read_component_file;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::SharedStringStore;
use std::collections::HashMap;
use std::hash::Hash;

/// Port types keyed by ID; `None` marks duplicate IDs.
type PortTypes = HashMap<PortKey, Option<PortType>>;

/// Port lookup for a uniquely identified node.
enum NodePorts {
    /// Use the original or replacement port types supplied by the caller.
    Refreshed,
    /// Look up the unchanged instance's ports.
    Nested(PortTypes),
    /// The interface's single bound port and its type, if uniquely declared.
    Interface(PortKey, Option<PortType>),
}

/// Shared instance and interface namespace; `None` marks duplicate node IDs.
type EndpointIndex = HashMap<ComponentKey, Option<NodePorts>>;

/// Returns the indices of incident wires with newly unresolved ports or new type conflicts.
pub(crate) fn connection_removals(
    instances: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    exposed_ports: &[Port],
    connections: &[Connection],
    original: &ComponentInstance,
    replacement: &ComponentInstance,
) -> Vec<usize> {
    let original_ports = index_ports(original.ports());
    let replacement_ports = index_ports(replacement.ports());
    let mut endpoints = None;
    connections
        .iter()
        .enumerate()
        .filter_map(|(index, wire)| {
            let source = wire.source_endpoint();
            let destination = wire.destination_endpoint();
            let mut incident = [source, destination]
                .into_iter()
                .filter(|endpoint| endpoint.component() == original.id())
                .peekable();
            incident.peek()?;
            if incident.any(|endpoint| {
                port_type(&original_ports, endpoint.port()).is_some()
                    && port_type(&replacement_ports, endpoint.port()).is_none()
            }) {
                return Some(index);
            }
            let endpoints = endpoints.get_or_insert_with(|| {
                index_endpoints(instances, interfaces, exposed_ports, original.id())
            });
            let compatible = |refreshed_ports| {
                compatible_endpoints(
                    resolve_endpoint(endpoints, refreshed_ports, source),
                    resolve_endpoint(endpoints, refreshed_ports, destination),
                )
            };
            (compatible(&original_ports) && !compatible(&replacement_ports)).then_some(index)
        })
        .collect()
}

/// Checks resolved port types, using exposed-interface rules when exactly one endpoint is exposed.
fn compatible_endpoints(
    source: Option<(PortType, bool)>,
    destination: Option<(PortType, bool)>,
) -> bool {
    match (source, destination) {
        (Some((source, true)), Some((destination, false))) => {
            interface_matches(source, destination)
        }
        (Some((source, false)), Some((destination, true))) => {
            interface_matches(destination, source)
        }
        (Some((source, _)), Some((destination, _))) => can_connect(source, destination),
        _ => false,
    }
}

/// Indexes the document's nodes and their ports once for the compatibility checks.
fn index_endpoints(
    instances: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    exposed_ports: &[Port],
    refreshed: &ComponentKey,
) -> EndpointIndex {
    let mut endpoints = HashMap::with_capacity(instances.len().saturating_add(interfaces.len()));
    for instance in instances {
        let ports = if instance.id() == refreshed {
            NodePorts::Refreshed
        } else {
            NodePorts::Nested(index_ports(instance.ports()))
        };
        insert_unique(&mut endpoints, instance.id().clone(), ports);
    }
    let exposed_ports = index_ports(exposed_ports);
    for interface in interfaces {
        let port = interface.port();
        let node = NodePorts::Interface(port.clone(), port_type(&exposed_ports, port));
        insert_unique(&mut endpoints, interface.id().clone(), node);
    }
    endpoints
}

/// Indexes port types without resolving duplicate port IDs.
fn index_ports(ports: &[Port]) -> PortTypes {
    let mut types = HashMap::with_capacity(ports.len());
    for port in ports {
        insert_unique(&mut types, port.id().clone(), port.port_type());
    }
    types
}

/// Marks repeated keys ambiguous, including keys that are already ambiguous.
fn insert_unique<K: Eq + Hash, V>(index: &mut HashMap<K, Option<V>>, key: K, value: V) {
    index
        .entry(key)
        .and_modify(|entry| *entry = None)
        .or_insert(Some(value));
}

/// Returns the type of a uniquely declared port.
fn port_type(ports: &PortTypes, port: &PortKey) -> Option<PortType> {
    ports.get(port).copied().flatten()
}

/// Resolves a unique endpoint and reports whether it is an exposed interface port.
fn resolve_endpoint(
    index: &EndpointIndex,
    refreshed_ports: &PortTypes,
    endpoint: &ConnectionEndpoint,
) -> Option<(PortType, bool)> {
    let port = endpoint.port();
    match index.get(endpoint.component())?.as_ref()? {
        NodePorts::Refreshed => Some((port_type(refreshed_ports, port)?, false)),
        NodePorts::Nested(ports) => Some((port_type(ports, port)?, false)),
        NodePorts::Interface(key, port_type) if key == port => Some(((*port_type)?, true)),
        NodePorts::Interface(..) => None,
    }
}

/// Installs the refreshed instance and extracts the selected wires in document order.
pub(crate) fn commit_refresh(
    instance: &mut ComponentInstance,
    wires: &mut Vec<Connection>,
    removals: Vec<usize>,
    mut replacement: ComponentInstance,
    store: &SharedStringStore,
) -> Vec<Connection> {
    let mut removals = removals.into_iter().peekable();
    let mut indices = 0..;
    let removed = wires
        .extract_if(.., |_| {
            indices
                .next()
                .is_some_and(|index| removals.next_if_eq(&index).is_some())
        })
        .collect();
    replacement.launder(store);
    *instance = replacement;
    removed
}

/// Resolves an instance's source definition and merges it into a copy of the stored instance.
pub(crate) fn refreshed_instance(
    root: &Utf8Path,
    original: &ComponentInstance,
) -> Result<ComponentInstance, Message> {
    match original.source() {
        ComponentSource::File { path } => {
            let definition = read_component_file(root, Utf8Path::new(path.as_str()), None)?;
            let mut file_instance = FileInstance::from(original);
            file_instance.merge_from_component_file(&definition);
            Ok(ComponentInstance::from(&file_instance))
        }
        ComponentSource::Builtin { key } => {
            if FileInstance::matches_registered_interface(original).is_none() {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "design_instance_builtin_source_missing",
                )
                .with_param("source", key.to_string())
                .build());
            }
            Ok(ComponentInstance::from(&FileInstance::from(original)))
        }
        ComponentSource::ExternalFile { package, path } => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "design_instance_external_source_unresolved",
        )
        .with_param(
            "source",
            format!("{}@{}: {path}", package.name().as_str(), package.version()),
        )
        .build()),
    }
}
