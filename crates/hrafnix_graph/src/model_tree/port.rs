use hrafnix_domain::port::PortType;
use hrafnix_keys::PortKey;
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;

/// A resolved functional port without display or drawing data.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_field_names)]
pub(crate) struct Port {
    /// Validated port identifier.
    id: PortKey,
    /// Connection role and domain.
    port_type: PortType,
    /// Whether a connection is required.
    required: bool,
}

impl Port {
    /// Creates a resolved port.
    #[must_use]
    pub(crate) const fn new(id: PortKey, port_type: PortType, required: bool) -> Self {
        Self {
            id,
            port_type,
            required,
        }
    }

    /// Returns the port identifier.
    #[must_use]
    pub(crate) const fn id(&self) -> &PortKey {
        &self.id
    }

    /// Returns the connection role and domain.
    #[must_use]
    pub(crate) const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Returns whether a connection is required.
    #[must_use]
    pub(crate) const fn required(&self) -> bool {
        self.required
    }

    /// Interns the identifier without changing its value.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
    }
}
