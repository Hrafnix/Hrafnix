use camino::Utf8Path;
use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, ForegroundDecoration, InterfaceComponent,
    Metadata, Port,
};
use hrafnix_domain::editable;
use hrafnix_domain::port::PortType;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use parking_lot::RwLock;

/// Rejects a fork that retains the source document's destination filename.
pub(super) fn ensure_fork_destination(
    source: &Utf8Path,
    destination: &Utf8Path,
) -> Result<(), Message> {
    if source == destination {
        return Err(Message::error_with_param(
            MessageCategory::File,
            "design_fork_same_destination",
            "path",
            destination.as_str(),
        ));
    }
    Ok(())
}

/// Creates the one known document directory, reporting standard localized I/O errors.
pub(super) fn create_document_directory(path: &Utf8Path) -> Result<(), Message> {
    std::fs::create_dir_all(path).map_err(|error| {
        Message::new_with_params(
            MessageLevel::Error,
            MessageCategory::File,
            "files_io_error".into(),
            [("path".into(), path.as_str().into())].into(),
            Some(error.to_string().into()),
        )
    })
}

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
        (wire.from_component() != instance.id() || has_port(wire.from_port()))
            && (wire.to_component() != instance.id() || has_port(wire.to_port()))
    });
}

/// Creates a missing-decoration diagnostic for the containing document.
pub(super) fn decoration_not_found(id: &str, message_key: &'static str) -> Message {
    Message::error_with_param(MessageCategory::Component, message_key, "id", id)
}

/// Creates a diagnostic for a duplicate document object identifier.
fn duplicate_document_id(id: &str) -> Message {
    Message::error_with_param(
        MessageCategory::Component,
        "files_duplicate_document_id",
        "key",
        id,
    )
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
    Message::error_with_param(MessageCategory::Component, message_key, "id", id.as_str())
}

/// Creates a missing-interface diagnostic.
pub(super) fn interface_component_not_found(id: &ComponentKey) -> Message {
    component_not_found(id, "component_interface_component_not_found")
}

/// Creates a missing-exposed-port diagnostic.
pub(super) fn port_not_found(id: &PortKey) -> Message {
    Message::error_with_param(
        MessageCategory::Component,
        "component_port_not_found",
        "id",
        id.as_str(),
    )
}

/// Creates an invalid-index diagnostic for the containing document.
pub(super) fn connection_index_out_of_bounds(index: usize, message_key: &'static str) -> Message {
    Message::error_with_param(
        MessageCategory::Component,
        message_key,
        "index",
        index.to_string(),
    )
}

/// Creates a diagnostic for an ambiguous internal component identifier.
fn duplicate_component_id(id: &ComponentKey) -> Message {
    Message::error_with_param(
        MessageCategory::Component,
        "files_duplicate_component_id",
        "key",
        id.as_str(),
    )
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
    Message::error_with_param(
        MessageCategory::Component,
        "files_duplicate_port_id",
        "key",
        id.as_str(),
    )
}

/// Creates a diagnostic for an unknown port on an internal endpoint.
fn connection_port_not_found(component: &ComponentKey, port: &PortKey) -> Message {
    Message::new_with_params(
        MessageLevel::Error,
        MessageCategory::Component,
        "files_connection_unknown_port".into(),
        [
            ("component".into(), component.as_str().into()),
            ("port".into(), port.as_str().into()),
        ]
        .into(),
        None,
    )
}

/// Resolves a saved port type across the shared instance/interface namespace.
pub(super) fn connection_port_type(
    components: &[ComponentInstance],
    interfaces: &[InterfaceComponent],
    exposed_ports: &[Port],
    component: &ComponentKey,
    port: &PortKey,
    missing_message_key: &'static str,
) -> Result<PortType, Message> {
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
    let value = matches
        .next()
        .ok_or_else(|| connection_port_not_found(component, port))?;
    if matches.next().is_some() {
        return Err(Message::error_with_param(
            MessageCategory::Component,
            "files_duplicate_port_id",
            "key",
            port.as_str(),
        ));
    }
    Ok(value.port_type())
}

/// Checks a connection's directed endpoint pair.
pub(super) fn connection_matches(
    connection: &Connection,
    from: (&ComponentKey, &PortKey),
    to: (&ComponentKey, &PortKey),
) -> bool {
    (connection.from_component(), connection.from_port()) == from
        && (connection.to_component(), connection.to_port()) == to
}

/// Checks duplicate rules, interns a constant connection, and appends it.
pub(super) fn add_connection(
    connections: &mut Vec<Connection>,
    mut connection: Connection,
    from_type: PortType,
    to_type: PortType,
    store: &SharedStringStore,
) -> Result<usize, Message> {
    let from = (connection.from_component(), connection.from_port());
    let to = (connection.to_component(), connection.to_port());
    if !matches!(from_type, PortType::InputMulti(_))
        && !matches!(to_type, PortType::InputMulti(_))
        && connections
            .iter()
            .any(|value| connection_matches(value, from, to) || connection_matches(value, to, from))
    {
        return Err(Message::new_with_params(
            MessageLevel::Error,
            MessageCategory::Component,
            "files_connection_duplicate".into(),
            [
                (
                    "from_component".into(),
                    connection.from_component().as_str().into(),
                ),
                ("from_port".into(), connection.from_port().as_str().into()),
                (
                    "to_component".into(),
                    connection.to_component().as_str().into(),
                ),
                ("to_port".into(), connection.to_port().as_str().into()),
            ]
            .into(),
            None,
        ));
    }
    connection.launder(store);
    let index = connections.len();
    connections.push(connection);
    Ok(index)
}

/// Removes the first directed match, preserving the remaining entries' order.
pub(super) fn remove_connection(
    connections: &mut Vec<Connection>,
    from_component: &ComponentKey,
    from_port: &PortKey,
    to_component: &ComponentKey,
    to_port: &PortKey,
    missing_message_key: &'static str,
) -> Result<Connection, Message> {
    let index = first_connection_index(
        connections,
        (from_component, from_port),
        (to_component, to_port),
        missing_message_key,
    )?;
    Ok(connections.remove(index))
}

/// Resolves the first connection matching the directed endpoints.
pub(super) fn first_connection_index(
    connections: &[Connection],
    from: (&ComponentKey, &PortKey),
    to: (&ComponentKey, &PortKey),
    missing_message_key: &'static str,
) -> Result<usize, Message> {
    connections
        .iter()
        .position(|connection| connection_matches(connection, from, to))
        .ok_or_else(|| connection_endpoint_error(from, to, missing_message_key))
}

/// Rewrites both directed endpoints referencing the renamed internal node.
pub(super) fn rename_connection_node(
    connections: &mut [Connection],
    id: &ComponentKey,
    new_id: &ComponentKey,
) {
    for wire in connections {
        let rename_from = wire.from_component() == id;
        let rename_to = wire.to_component() == id;
        if rename_from || rename_to {
            let mut edited: editable::Connection = wire.clone().into();
            if rename_from {
                edited.set_from_component(new_id.clone());
            }
            if rename_to {
                edited.set_to_component(new_id.clone());
            }
            *wire = edited.into();
        }
    }
}

/// Builds a localized diagnostic identifying a directed endpoint pair.
pub(super) fn connection_endpoint_error(
    from: (&ComponentKey, &PortKey),
    to: (&ComponentKey, &PortKey),
    message_key: &'static str,
) -> Message {
    Message::new_with_params(
        MessageLevel::Error,
        MessageCategory::Component,
        message_key.into(),
        [
            ("from_component".into(), from.0.as_str().into()),
            ("from_port".into(), from.1.as_str().into()),
            ("to_component".into(), to.0.as_str().into()),
            ("to_port".into(), to.1.as_str().into()),
        ]
        .into(),
        None,
    )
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

/// Updates a field while the caller serializes document edits.
pub(super) fn edit<T, R>(field: &RwLock<T>, update: impl FnOnce(&mut T) -> R) -> R {
    update(&mut field.write())
}
