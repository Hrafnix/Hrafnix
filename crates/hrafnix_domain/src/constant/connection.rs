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
    from: ConnectionEndpoint,
    /// Destination endpoint.
    to: ConnectionEndpoint,
    /// Drawing path.
    line: ConnectionLine,
}

impl Connection {
    /// Creates an immutable directed connection.
    #[must_use]
    pub const fn new(
        from_component: ComponentKey,
        from_port: PortKey,
        to_component: ComponentKey,
        to_port: PortKey,
        line: ConnectionLine,
    ) -> Self {
        Self::from_endpoints(
            ConnectionEndpoint::new(from_component, from_port),
            ConnectionEndpoint::new(to_component, to_port),
            line,
        )
    }

    /// Creates an immutable directed connection from two endpoints.
    #[must_use]
    pub const fn from_endpoints(
        from: ConnectionEndpoint,
        to: ConnectionEndpoint,
        line: ConnectionLine,
    ) -> Self {
        Self { from, to, line }
    }

    /// Returns the source endpoint.
    #[must_use]
    pub const fn from_endpoint(&self) -> &ConnectionEndpoint {
        &self.from
    }

    /// Returns the destination endpoint.
    #[must_use]
    pub const fn to_endpoint(&self) -> &ConnectionEndpoint {
        &self.to
    }

    /// Returns the source component identifier.
    #[must_use]
    pub const fn from_component(&self) -> &ComponentKey {
        self.from.component()
    }

    /// Returns the source port identifier.
    #[must_use]
    pub const fn from_port(&self) -> &PortKey {
        self.from.port()
    }

    /// Returns the destination component identifier.
    #[must_use]
    pub const fn to_component(&self) -> &ComponentKey {
        self.to.component()
    }

    /// Returns the destination port identifier.
    #[must_use]
    pub const fn to_port(&self) -> &PortKey {
        self.to.port()
    }

    /// Returns the drawing path.
    #[must_use]
    pub const fn line(&self) -> &ConnectionLine {
        &self.line
    }

    /// Interns this value's strings without changing its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.from.launder(store);
        self.to.launder(store);
    }
}

impl From<Connection> for crate::editable::Connection {
    fn from(connection: Connection) -> Self {
        Self::new(
            connection.from.component,
            connection.from.port,
            connection.to.component,
            connection.to.port,
            connection.line.into(),
        )
    }
}
