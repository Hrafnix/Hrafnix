use hrafnix_common::port::PortType;
use hrafnix_gui_common::constant::PortGuiMetadata;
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
