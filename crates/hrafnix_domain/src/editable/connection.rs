use super::ConnectionLine;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// Editable directed connection between component ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Source component identifier.
    source_component: ComponentKey,
    /// Source port identifier.
    source_port: PortKey,
    /// Destination component identifier.
    destination_component: ComponentKey,
    /// Destination port identifier.
    destination_port: PortKey,
    /// Drawing path.
    line: ConnectionLine,
}

impl From<Connection> for crate::constant::Connection {
    fn from(connection: Connection) -> Self {
        Self::new(
            connection.source_component,
            connection.source_port,
            connection.destination_component,
            connection.destination_port,
            connection.line.into(),
        )
    }
}

impl Connection {
    /// Creates an editable directed connection.
    #[must_use]
    pub const fn new(
        source_component: ComponentKey,
        source_port: PortKey,
        destination_component: ComponentKey,
        destination_port: PortKey,
        line: ConnectionLine,
    ) -> Self {
        Self {
            source_component,
            source_port,
            destination_component,
            destination_port,
            line,
        }
    }

    /// Returns the source component identifier.
    #[must_use]
    pub const fn source_component(&self) -> &ComponentKey {
        &self.source_component
    }

    /// Returns the source port identifier.
    #[must_use]
    pub const fn source_port(&self) -> &PortKey {
        &self.source_port
    }

    /// Returns the destination component identifier.
    #[must_use]
    pub const fn destination_component(&self) -> &ComponentKey {
        &self.destination_component
    }

    /// Returns the destination port identifier.
    #[must_use]
    pub const fn destination_port(&self) -> &PortKey {
        &self.destination_port
    }

    /// Returns the drawing path.
    #[must_use]
    pub const fn line(&self) -> &ConnectionLine {
        &self.line
    }

    /// Sets the source component identifier.
    pub fn set_source_component(&mut self, source_component: ComponentKey) {
        self.source_component = source_component;
    }

    /// Sets the source port identifier.
    pub fn set_source_port(&mut self, source_port: PortKey) {
        self.source_port = source_port;
    }

    /// Sets the destination component identifier.
    pub fn set_destination_component(&mut self, destination_component: ComponentKey) {
        self.destination_component = destination_component;
    }

    /// Sets the destination port identifier.
    pub fn set_destination_port(&mut self, destination_port: PortKey) {
        self.destination_port = destination_port;
    }

    /// Returns mutable access to the drawing path.
    pub const fn line_mut(&mut self) -> &mut ConnectionLine {
        &mut self.line
    }

    /// Interns this value's strings while preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.source_component.launder(store);
        self.source_port.launder(store);
        self.destination_component.launder(store);
        self.destination_port.launder(store);
    }
}
