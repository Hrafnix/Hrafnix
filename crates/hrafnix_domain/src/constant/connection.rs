use super::ConnectionLine;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// An immutable reference to a port on a specific node in a design document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionEndpoint {
    /// Identifier of the instance or interface node.
    component: ComponentKey,
    /// Identifier of the port on that node.
    port: PortKey,
}

impl ConnectionEndpoint {
    /// Creates an endpoint from its node and port identifiers.
    #[must_use]
    pub const fn new(component: ComponentKey, port: PortKey) -> Self {
        Self { component, port }
    }

    /// Returns the node identifier.
    #[must_use]
    pub const fn component(&self) -> &ComponentKey {
        &self.component
    }

    /// Returns the port identifier.
    #[must_use]
    pub const fn port(&self) -> &PortKey {
        &self.port
    }

    /// Interns both identifiers without changing their values.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.component.launder(store);
        self.port.launder(store);
    }
}

/// Immutable directed connection between component ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Source endpoint.
    source: ConnectionEndpoint,
    /// Destination endpoint.
    destination: ConnectionEndpoint,
    /// Drawing path.
    line: ConnectionLine,
}

impl Connection {
    /// Creates an immutable directed connection.
    #[must_use]
    pub const fn new(
        source_component: ComponentKey,
        source_port: PortKey,
        destination_component: ComponentKey,
        destination_port: PortKey,
        line: ConnectionLine,
    ) -> Self {
        Self::from_endpoints(
            ConnectionEndpoint::new(source_component, source_port),
            ConnectionEndpoint::new(destination_component, destination_port),
            line,
        )
    }

    /// Creates an immutable directed connection from two endpoints.
    #[must_use]
    pub const fn from_endpoints(
        source: ConnectionEndpoint,
        destination: ConnectionEndpoint,
        line: ConnectionLine,
    ) -> Self {
        Self {
            source,
            destination,
            line,
        }
    }

    /// Returns the source endpoint.
    #[must_use]
    pub const fn source_endpoint(&self) -> &ConnectionEndpoint {
        &self.source
    }

    /// Returns the destination endpoint.
    #[must_use]
    pub const fn destination_endpoint(&self) -> &ConnectionEndpoint {
        &self.destination
    }

    /// Returns the source component identifier.
    #[must_use]
    pub const fn source_component(&self) -> &ComponentKey {
        self.source.component()
    }

    /// Returns the source port identifier.
    #[must_use]
    pub const fn source_port(&self) -> &PortKey {
        self.source.port()
    }

    /// Returns the destination component identifier.
    #[must_use]
    pub const fn destination_component(&self) -> &ComponentKey {
        self.destination.component()
    }

    /// Returns the destination port identifier.
    #[must_use]
    pub const fn destination_port(&self) -> &PortKey {
        self.destination.port()
    }

    /// Returns the drawing path.
    #[must_use]
    pub const fn line(&self) -> &ConnectionLine {
        &self.line
    }

    /// Interns this value's strings without changing its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.source.launder(store);
        self.destination.launder(store);
    }
}

impl From<Connection> for crate::editable::Connection {
    fn from(connection: Connection) -> Self {
        Self::new(
            connection.source.component,
            connection.source.port,
            connection.destination.component,
            connection.destination.port,
            connection.line.into(),
        )
    }
}
