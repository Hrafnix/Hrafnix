use super::{Position, Rotation};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// Immutable internal connection point for an exposed component port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceComponent {
    /// Identifier shared with the nested-instance namespace.
    id: ComponentKey,
    /// Exposed port used by this internal connection point.
    port: PortKey,
    /// Position inside the containing component.
    position: Position,
    /// Clockwise orientation.
    rotation: Rotation,
}

impl InterfaceComponent {
    /// Creates an immutable interface-component snapshot.
    #[must_use]
    pub const fn new(
        id: ComponentKey,
        port: PortKey,
        position: Position,
        rotation: Rotation,
    ) -> Self {
        Self {
            id,
            port,
            position,
            rotation,
        }
    }

    /// Returns the internal component identifier.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the exposed port identifier.
    #[must_use]
    pub const fn port(&self) -> &PortKey {
        &self.port
    }

    /// Returns the position inside the containing component.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the clockwise orientation.
    #[must_use]
    pub const fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Interns endpoint identifiers without changing their values.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.port.launder(store);
    }
}

impl From<InterfaceComponent> for crate::editable::InterfaceComponent {
    fn from(interface: InterfaceComponent) -> Self {
        Self::new(
            interface.id,
            interface.port,
            interface.position.into(),
            interface.rotation.into(),
        )
    }
}
