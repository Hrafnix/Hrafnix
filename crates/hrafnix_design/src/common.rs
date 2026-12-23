use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, ConnectionEndpoint, ForegroundDecoration,
    InterfaceComponent, Metadata, Port,
};
use hrafnix_domain::editable;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Operations shared by foreground and background decorations during single-item edits.
pub(super) trait DecorationItem: Sized {
    /// Returns the decoration's document-unique identifier.
    fn id(&self) -> &ShareableString;

    /// Interns the decoration's strings in `store`.
    fn launder(&mut self, store: &SharedStringStore);

    /// Returns a copy with `new_id` applied.
    fn with_id(&self, new_id: ShareableString) -> Self;
}

impl DecorationItem for ForegroundDecoration {
    fn id(&self) -> &ShareableString {
        Self::id(self)
    }

    fn launder(&mut self, store: &SharedStringStore) {
        Self::launder(self, store);
    }

    fn with_id(&self, new_id: ShareableString) -> Self {
        let mut edited: editable::ForegroundDecoration = self.clone().into();
        edited.set_id(new_id);
        edited.into()
    }
}

impl DecorationItem for BackgroundDecoration {
    fn id(&self) -> &ShareableString {
        Self::id(self)
    }

    fn launder(&mut self, store: &SharedStringStore) {
        Self::launder(self, store);
    }

    fn with_id(&self, new_id: ShareableString) -> Self {
        let mut edited: editable::BackgroundDecoration = self.clone().into();
        edited.set_id(new_id);
        edited.into()
    }
}

/// Rejects identifiers already used by an instance, interface node, or decoration.
pub(super) fn ensure_component_id_available(
    foreground: &[ForegroundDecoration],
    background: &[BackgroundDecoration],
    components: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    id: &ComponentKey,
) -> Result<(), Message> {
    if components.iter().any(|component| component.id() == id)
        || interfaces.iter().any(|interface| interface.id() == id)
    {
        return Err(duplicate_component_id(id));
    }
    if foreground
        .iter()
        .any(|decoration| decoration.id().as_str() == id.as_str())
        || background
            .iter()
            .any(|decoration| decoration.id().as_str() == id.as_str())
    {
        return Err(duplicate_document_id(id.as_str()));
    }
    Ok(())
}

/// Rejects decoration identifiers already used by any decoration or document node.
pub(super) fn ensure_document_id_available(
    foreground: &[ForegroundDecoration],
    background: &[BackgroundDecoration],
    components: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    id: &str,
) -> Result<(), Message> {
    if foreground
        .iter()
        .any(|decoration| decoration.id().as_str() == id)
        || background
            .iter()
            .any(|decoration| decoration.id().as_str() == id)
        || components
            .iter()
            .any(|component| component.id().as_str() == id)
        || interfaces
            .iter()
            .any(|interface| interface.id().as_str() == id)
    {
        return Err(duplicate_document_id(id));
    }
    Ok(())
}

/// Removes connections attached to a port the instance no longer has.
pub(super) fn remove_dangling_connections(
    connections: &mut Vec<Connection>,
    instance: &ComponentInstance,
) {
    let has_port = |port: &PortKey| instance.ports().iter().any(|value| value.id() == port);
    connections.retain(|wire| {
        (wire.source_component() != instance.id() || has_port(wire.source_port()))
            && (wire.destination_component() != instance.id() || has_port(wire.destination_port()))
    });
}

/// Creates a missing-decoration diagnostic for the containing document.
pub(super) fn decoration_not_found(id: &str, message_key: &'static str) -> Message {
    MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, message_key)
        .with_param("id", id)
        .build()
}

/// Creates a diagnostic for a duplicate document object identifier.
fn duplicate_document_id(id: &str) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "files_duplicate_document_id",
    )
    .with_param("key", id)
    .build()
}

/// Resolves one decoration without selecting an ambiguous identifier.
pub(super) fn decoration_index<T: DecorationItem>(
    decorations: &[T],
    id: &str,
    missing_message_key: &'static str,
) -> Result<usize, Message> {
    let mut matches = decorations
        .iter()
        .enumerate()
        .filter(|(_, decoration)| decoration.id().as_str() == id);
    let (index, _) = matches
        .next()
        .ok_or_else(|| decoration_not_found(id, missing_message_key))?;
    if matches.next().is_some() {
        return Err(duplicate_document_id(id));
    }
    Ok(index)
}

/// Replaces one uniquely identified decoration in place after interning it.
pub(super) fn update_decoration<T: DecorationItem>(
    decorations: &mut [T],
    mut decoration: T,
    store: &SharedStringStore,
    missing_message_key: &'static str,
) -> Result<(), Message> {
    let index = decoration_index(decorations, decoration.id().as_str(), missing_message_key)?;
    let existing = decorations
        .get_mut(index)
        .ok_or_else(|| decoration_not_found(decoration.id().as_str(), missing_message_key))?;
    decoration.launder(store);
    *existing = decoration;
    Ok(())
}

/// Removes and returns one uniquely identified decoration, preserving list order.
pub(super) fn remove_decoration<T: DecorationItem>(
    decorations: &mut Vec<T>,
    id: &str,
    missing_message_key: &'static str,
) -> Result<T, Message> {
    let index = decoration_index(decorations, id, missing_message_key)?;
    Ok(decorations.remove(index))
}

/// Creates a missing-instance diagnostic for the containing document.
pub(super) fn component_not_found(id: &ComponentKey, message_key: &'static str) -> Message {
    MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, message_key)
        .with_param("id", id.as_str())
        .build()
}

/// Creates a missing-interface diagnostic.
pub(super) fn interface_component_not_found(id: &ComponentKey) -> Message {
    component_not_found(id, "design_component_interface_component_not_found")
}

/// Creates a missing-exposed-port diagnostic.
pub(super) fn port_not_found(id: &PortKey) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "design_component_port_not_found",
    )
    .with_param("id", id.as_str())
    .build()
}

/// Creates a diagnostic for an ambiguous internal component identifier.
fn duplicate_component_id(id: &ComponentKey) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "files_duplicate_component_id",
    )
    .with_param("key", id.as_str())
    .build()
}

/// Resolves one nested instance without selecting an ambiguous identifier.
pub(super) fn component_index(
    components: &[ComponentInstance],
    id: &ComponentKey,
    missing_message_key: &'static str,
) -> Result<usize, Message> {
    let mut matches = components
        .iter()
        .enumerate()
        .filter(|(_, component)| component.id() == id);
    let (index, _) = matches
        .next()
        .ok_or_else(|| component_not_found(id, missing_message_key))?;
    if matches.next().is_some() {
        return Err(duplicate_component_id(id));
    }
    Ok(index)
}

/// Resolves one interface node without selecting an ambiguous identifier.
pub(super) fn interface_component_index(
    interfaces: &[InterfaceComponent],
    id: &ComponentKey,
) -> Result<usize, Message> {
    let mut matches = interfaces
        .iter()
        .enumerate()
        .filter(|(_, interface)| interface.id() == id);
    let (index, _) = matches
        .next()
        .ok_or_else(|| interface_component_not_found(id))?;
    if matches.next().is_some() {
        return Err(duplicate_component_id(id));
    }
    Ok(index)
}

/// Resolves one exposed port without selecting an ambiguous identifier.
pub(super) fn port_index(ports: &[Port], id: &PortKey) -> Result<usize, Message> {
    let mut matches = ports.iter().enumerate().filter(|(_, port)| port.id() == id);
    let (index, _) = matches.next().ok_or_else(|| port_not_found(id))?;
    if matches.next().is_some() {
        return Err(duplicate_port_id(id));
    }
    Ok(index)
}

/// Rejects an already occupied exposed-port ID.
pub(super) fn ensure_port_id_available(ports: &[Port], id: &PortKey) -> Result<(), Message> {
    if ports.iter().any(|port| port.id() == id) {
        return Err(duplicate_port_id(id));
    }
    Ok(())
}

/// Builds a localized duplicate-port diagnostic.
fn duplicate_port_id(id: &PortKey) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "files_duplicate_port_id",
    )
    .with_param("key", id.as_str())
    .build()
}

/// Creates a diagnostic for an unknown port on an internal endpoint.
fn connection_port_not_found(component: &ComponentKey, port: &PortKey) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "files_connection_unknown_port",
    )
    .with_params(
        [
            ("component".into(), component.as_str().into()),
            ("port".into(), port.as_str().into()),
        ]
        .into(),
    )
    .build()
}

/// Checks that an endpoint identifies exactly one node and one of its ports.
pub(super) fn validate_connection_endpoint(
    components: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    exposed_ports: &[Port],
    component: &ComponentKey,
    port: &PortKey,
    missing_message_key: &'static str,
) -> Result<(), Message> {
    let mut instances = components.iter().filter(|value| value.id() == component);
    let mut interface_nodes = interfaces.iter().filter(|value| value.id() == component);
    let instance = instances.next();
    let interface = interface_nodes.next();
    if instances.next().is_some()
        || interface_nodes.next().is_some()
        || (instance.is_some() && interface.is_some())
    {
        return Err(duplicate_component_id(component));
    }
    let ports = if let Some(instance) = instance {
        instance.ports()
    } else if let Some(interface) = interface {
        if interface.port() != port {
            return Err(connection_port_not_found(component, port));
        }
        exposed_ports
    } else {
        return Err(component_not_found(component, missing_message_key));
    };
    let mut matches = ports.iter().filter(|value| value.id() == port);
    if matches.next().is_none() {
        return Err(connection_port_not_found(component, port));
    }
    if matches.next().is_some() {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "files_duplicate_port_id",
        )
        .with_param("key", port.as_str())
        .build());
    }
    Ok(())
}

/// Checks a connection's directed endpoint pair.
pub(super) fn connection_matches(
    connection: &Connection,
    source: &ConnectionEndpoint,
    destination: &ConnectionEndpoint,
) -> bool {
    connection.source_endpoint() == source && connection.destination_endpoint() == destination
}

/// Checks duplicate rules, interns a constant connection, and appends it.
pub(super) fn add_connection(
    connections: &mut Vec<Connection>,
    mut connection: Connection,
    store: &SharedStringStore,
) -> Result<(), Message> {
    ensure_connection_pair_available(
        connections.iter(),
        connection.source_endpoint(),
        connection.destination_endpoint(),
    )?;
    connection.launder(store);
    connections.push(connection);
    Ok(())
}

/// Rejects an existing connection between the two endpoints in either direction.
pub(super) fn ensure_connection_pair_available<'a>(
    mut connections: impl Iterator<Item = &'a Connection>,
    source: &ConnectionEndpoint,
    destination: &ConnectionEndpoint,
) -> Result<(), Message> {
    if connections.any(|value| {
        connection_matches(value, source, destination)
            || connection_matches(value, destination, source)
    }) {
        return Err(connection_endpoint_error(
            source,
            destination,
            "files_connection_duplicate",
        ));
    }
    Ok(())
}

/// Replaces the first directed match in place after checking the new pair.
pub(super) fn set_connection_endpoints(
    connections: &mut [Connection],
    original_source: &ConnectionEndpoint,
    original_destination: &ConnectionEndpoint,
    new_source: ConnectionEndpoint,
    new_destination: ConnectionEndpoint,
    missing_message_key: &'static str,
    store: &SharedStringStore,
) -> Result<(), Message> {
    let index = first_connection_index(
        connections,
        original_source,
        original_destination,
        missing_message_key,
    )?;
    ensure_connection_pair_available(
        connections
            .iter()
            .enumerate()
            .filter_map(|(other, connection)| (other != index).then_some(connection)),
        &new_source,
        &new_destination,
    )?;
    let connection = connections.get_mut(index).ok_or_else(|| {
        connection_endpoint_error(original_source, original_destination, missing_message_key)
    })?;
    let mut updated =
        Connection::from_endpoints(new_source, new_destination, connection.line().clone());
    updated.launder(store);
    *connection = updated;
    Ok(())
}

/// Replaces the first directed match in place with updated endpoints and route.
pub(super) fn update_connection(
    connections: &mut [Connection],
    original_source: &ConnectionEndpoint,
    original_destination: &ConnectionEndpoint,
    mut updated: Connection,
    missing_message_key: &'static str,
    store: &SharedStringStore,
) -> Result<(), Message> {
    let index = first_connection_index(
        connections,
        original_source,
        original_destination,
        missing_message_key,
    )?;
    if (original_source, original_destination)
        != (updated.source_endpoint(), updated.destination_endpoint())
    {
        ensure_connection_pair_available(
            connections
                .iter()
                .enumerate()
                .filter_map(|(other, connection)| (other != index).then_some(connection)),
            updated.source_endpoint(),
            updated.destination_endpoint(),
        )?;
    }
    let connection = connections.get_mut(index).ok_or_else(|| {
        connection_endpoint_error(original_source, original_destination, missing_message_key)
    })?;
    updated.launder(store);
    *connection = updated;
    Ok(())
}

/// Removes the first directed match, preserving the remaining entries' order.
pub(super) fn remove_connection(
    connections: &mut Vec<Connection>,
    source: &ConnectionEndpoint,
    destination: &ConnectionEndpoint,
    missing_message_key: &'static str,
) -> Result<Connection, Message> {
    let index = first_connection_index(connections, source, destination, missing_message_key)?;
    Ok(connections.remove(index))
}

/// Resolves the first connection matching the directed endpoints.
pub(super) fn first_connection_index(
    connections: &[Connection],
    source: &ConnectionEndpoint,
    destination: &ConnectionEndpoint,
    missing_message_key: &'static str,
) -> Result<usize, Message> {
    connections
        .iter()
        .position(|connection| connection_matches(connection, source, destination))
        .ok_or_else(|| connection_endpoint_error(source, destination, missing_message_key))
}

/// Rewrites both directed endpoints referencing the renamed internal node.
pub(super) fn rename_connection_node(
    connections: &mut [Connection],
    id: &ComponentKey,
    new_id: &ComponentKey,
) {
    for wire in connections {
        let rename_source = wire.source_component() == id;
        let rename_destination = wire.destination_component() == id;
        if rename_source || rename_destination {
            let mut edited: editable::Connection = wire.clone().into();
            if rename_source {
                edited.set_source_component(new_id.clone());
            }
            if rename_destination {
                edited.set_destination_component(new_id.clone());
            }
            *wire = edited.into();
        }
    }
}

/// Builds a localized diagnostic identifying a directed endpoint pair.
pub(super) fn connection_endpoint_error(
    source: &ConnectionEndpoint,
    destination: &ConnectionEndpoint,
    message_key: &'static str,
) -> Message {
    MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, message_key)
        .with_params(
            [
                (
                    "source_component".into(),
                    source.component().as_str().into(),
                ),
                ("source_port".into(), source.port().as_str().into()),
                (
                    "destination_component".into(),
                    destination.component().as_str().into(),
                ),
                (
                    "destination_port".into(),
                    destination.port().as_str().into(),
                ),
            ]
            .into(),
        )
        .build()
}

/// Edits and interns metadata while the owning data object holds its write lock.
pub(super) fn update_metadata(
    metadata: &mut Metadata,
    store: &SharedStringStore,
    update: impl FnOnce(&mut editable::Metadata),
) {
    let mut edited: editable::Metadata = metadata.clone().into();
    update(&mut edited);
    let mut snapshot: Metadata = edited.into();
    snapshot.launder(store);
    *metadata = snapshot;
}
