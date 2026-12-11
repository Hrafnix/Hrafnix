use super::PortGuiMetadata;
use crate::port::PortType;
use hrafnix_keys::PortKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Immutable functional port and its drawing metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_field_names)]
pub struct Port {
    /// Validated port identifier.
    id: PortKey,
    /// Name shown to users.
    display_name: ShareableString,
    /// Connection role and domain.
    port_type: PortType,
    /// Drawing location.
    gui_metadata: PortGuiMetadata,
    /// Whether a connection is required.
    required: bool,
}

impl Port {
    /// Creates an immutable port snapshot.
    #[must_use]
    pub const fn new(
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

    /// Returns the port identifier.
    #[must_use]
    pub const fn id(&self) -> &PortKey {
        &self.id
    }

    /// Returns the name shown to users.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns the connection role and domain.
    #[must_use]
    pub const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Returns drawing metadata.
    #[must_use]
    pub const fn gui_metadata(&self) -> &PortGuiMetadata {
        &self.gui_metadata
    }

    /// Returns whether a connection is required.
    #[must_use]
    pub const fn required(&self) -> bool {
        self.required
    }

    /// Interns this value's strings without changing its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.display_name = store.launder(&self.display_name);
    }
}

impl From<Port> for crate::editable::Port {
    fn from(port: Port) -> Self {
        Self::new(
            port.id,
            port.display_name,
            port.port_type,
            port.gui_metadata.into(),
            port.required,
        )
    }
}
