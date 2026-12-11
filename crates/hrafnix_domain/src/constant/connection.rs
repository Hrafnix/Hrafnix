use super::ConnectionLine;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// Immutable directed connection between component ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Source component identifier.
    from_component: ComponentKey,
    /// Source port identifier.
    from_port: PortKey,
    /// Destination component identifier.
    to_component: ComponentKey,
    /// Destination port identifier.
    to_port: PortKey,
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
        Self {
            from_component,
            from_port,
            to_component,
            to_port,
            line,
        }
    }

    /// Returns the source component identifier.
    #[must_use]
    pub const fn from_component(&self) -> &ComponentKey {
        &self.from_component
    }

    /// Returns the source port identifier.
    #[must_use]
    pub const fn from_port(&self) -> &PortKey {
        &self.from_port
    }

    /// Returns the destination component identifier.
    #[must_use]
    pub const fn to_component(&self) -> &ComponentKey {
        &self.to_component
    }

    /// Returns the destination port identifier.
    #[must_use]
    pub const fn to_port(&self) -> &PortKey {
        &self.to_port
    }

    /// Returns the drawing path.
    #[must_use]
    pub const fn line(&self) -> &ConnectionLine {
        &self.line
    }

    /// Interns this value's strings without changing its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.from_component.launder(store);
        self.from_port.launder(store);
        self.to_component.launder(store);
        self.to_port.launder(store);
    }
}

impl From<Connection> for crate::editable::Connection {
    fn from(connection: Connection) -> Self {
        Self::new(
            connection.from_component,
            connection.from_port,
            connection.to_component,
            connection.to_port,
            connection.line.into(),
        )
    }
}
