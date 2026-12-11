use super::{Position, Rotation};
use hrafnix_keys::{ComponentKey, PortKey};

/// Detached editable connection point for an exposed component port.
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
    /// Creates a detached editable interface component.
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

    /// Sets the internal component identifier.
    pub fn set_id(&mut self, id: ComponentKey) {
        self.id = id;
    }

    /// Sets the exposed port identifier.
    pub fn set_port(&mut self, port: PortKey) {
        self.port = port;
    }

    /// Sets the position inside the containing component.
    pub const fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    /// Sets the clockwise orientation.
    pub const fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
    }
}

impl From<InterfaceComponent> for crate::constant::InterfaceComponent {
    fn from(interface: InterfaceComponent) -> Self {
        Self::new(
            interface.id,
            interface.port,
            interface.position.into(),
            interface.rotation.into(),
        )
    }
}
