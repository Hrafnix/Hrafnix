use hrafnix_domain::constant::connection_line::ConnectionLine;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// A directed connection between two component ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Validated identifier of the source component.
    source_component: ComponentKey,
    /// Validated identifier of the source port.
    source_port: PortKey,
    /// Validated identifier of the destination component.
    destination_component: ComponentKey,
    /// Validated identifier of the destination port.
    destination_port: PortKey,
    /// Drawing path between the connected ports.
    line: ConnectionLine,
}

impl Connection {
    /// Creates a new directed connection between two component ports.
    #[must_use]
    pub(crate) const fn new(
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

    /// Returns the validated identifier of the source component.
    #[must_use]
    pub const fn source_component(&self) -> &ComponentKey {
        &self.source_component
    }

    /// Returns the validated identifier of the source port.
    #[must_use]
    pub const fn source_port(&self) -> &PortKey {
        &self.source_port
    }

    /// Returns the validated identifier of the destination component.
    #[must_use]
    pub const fn destination_component(&self) -> &ComponentKey {
        &self.destination_component
    }

    /// Returns the validated identifier of the destination port.
    #[must_use]
    pub const fn destination_port(&self) -> &PortKey {
        &self.destination_port
    }

    /// Returns the drawing path between the connected ports.
    #[must_use]
    pub const fn line(&self) -> &ConnectionLine {
        &self.line
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.source_component.launder(store);
        self.source_port.launder(store);
        self.destination_component.launder(store);
        self.destination_port.launder(store);
    }
}
