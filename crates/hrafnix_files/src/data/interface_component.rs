use hrafnix_gui_common::constant::{position::Position, rotation::Rotation};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// An internal connection point for a port exposed by the containing component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceComponent {
    /// Identifier in the same namespace as nested component instances.
    id: ComponentKey,
    /// Exposed port, also used as this component's internal connection port.
    port: PortKey,
    /// Position in the containing component's drawing.
    position: Position,
    /// Clockwise orientation of the internal connection point.
    rotation: Rotation,
}

impl InterfaceComponent {
    /// Creates an internal connection point for an exposed port.
    #[must_use]
    pub(crate) const fn new(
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

    /// Returns the identifier used by internal connection endpoints.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the exposed port identifier used by internal connection endpoints.
    #[must_use]
    pub const fn port(&self) -> &PortKey {
        &self.port
    }

    /// Returns the position in the containing component's drawing.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the clockwise orientation of the internal connection point.
    #[must_use]
    pub const fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.port.launder(store);
    }
}
