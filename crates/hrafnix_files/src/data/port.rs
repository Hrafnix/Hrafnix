use hrafnix_common::port::PortType;
use hrafnix_gui_common::constant::PortGuiMetadata;
use hrafnix_keys::PortKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// A functional connection exposed by a component.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_field_names)]
pub struct Port {
    /// Validated identifier of the port.
    id: PortKey,
    /// Saved name shown to users, independent of the port identifier.
    display_name: ShareableString,
    /// The connection role and its supported domain.
    port_type: PortType,
    /// Drawing metadata for the port.
    gui_metadata: PortGuiMetadata,
    /// Whether this port needs a connection, individually or through its alternative group.
    required: bool,
}

impl Port {
    /// Creates a port with its identifier, display name, connection type, and drawing metadata.
    #[must_use]
    pub(crate) const fn new(
        id: PortKey,
        display_name: ShareableString,
        port_type: PortType,
        gui_metadata: PortGuiMetadata,
        required: bool,
    ) -> Self {
        Self {
            id,
            display_name,
            port_type,
            gui_metadata,
            required,
        }
    }

    /// Returns the validated identifier of the port.
    #[must_use]
    pub const fn id(&self) -> &PortKey {
        &self.id
    }

    /// Returns the saved name shown to users.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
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

    /// Returns whether this port needs a connection.
    #[must_use]
    pub const fn required(&self) -> bool {
        self.required
    }

    /// Replaces the connection requirement, as derived from a component's wiring.
    pub(crate) const fn set_required(&mut self, required: bool) {
        self.required = required;
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.display_name = store.launder(&self.display_name);
    }
}
