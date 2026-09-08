use hrafnix_common::port::PortType;
use hrafnix_keys::PortKey;
use hrafnix_shareable_string::SharedStringStore;

/// A functional connection exposed by a component.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_field_names)]
pub struct Port {
    /// Validated identifier of the port.
    id: PortKey,
    /// The connection role and its supported domain.
    port_type: PortType,
    /// Drawing metadata for the port.
    gui_metadata: PortGuiMetadata,
}

impl Port {
    /// Creates a new port with the given identifier, connection type, and drawing metadata.
    #[must_use]
    pub(crate) const fn new(
        id: PortKey,
        port_type: PortType,
        gui_metadata: PortGuiMetadata,
    ) -> Self {
        Self {
            id,
            port_type,
            gui_metadata,
        }
    }

    /// Returns the validated identifier of the port.
    #[must_use]
    pub const fn id(&self) -> &PortKey {
        &self.id
    }

    /// Returns the concrete connection type or its temporary unknown placeholder.
    #[must_use]
    pub const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Returns the port's drawing metadata.
    #[must_use]
    pub const fn gui_metadata(&self) -> &PortGuiMetadata {
        &self.gui_metadata
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
    }
}

/// Drawing metadata for a port on a component's icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortGuiMetadata {
    /// Location within the icon's drawing dimensions.
    location: PortLocation,
}

impl PortGuiMetadata {
    /// Creates port drawing metadata with the given icon-local location.
    #[must_use]
    pub(crate) const fn new(location: PortLocation) -> Self {
        Self { location }
    }

    /// Returns the location within the icon's drawing dimensions.
    #[must_use]
    pub const fn location(&self) -> PortLocation {
        self.location
    }
}

/// A nonnegative location in icon-local drawing coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortLocation {
    /// Horizontal coordinate, capped to the icon width when reading and writing.
    x: u16,
    /// Vertical coordinate, capped to the icon height when reading and writing.
    y: u16,
}

impl PortLocation {
    /// Creates a new port location with the given coordinates.
    #[must_use]
    pub(crate) const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }

    /// Returns the horizontal coordinate.
    #[must_use]
    pub const fn x(&self) -> u16 {
        self.x
    }

    /// Returns the vertical coordinate.
    #[must_use]
    pub const fn y(&self) -> u16 {
        self.y
    }
}
