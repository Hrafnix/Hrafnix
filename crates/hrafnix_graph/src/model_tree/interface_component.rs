use hrafnix_keys::{ComponentKey, PortKey};
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;

/// A resolved internal connection point for an exposed user-component port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InterfaceComponent {
    /// Identifier shared with the nested-instance namespace.
    id: ComponentKey,
    /// Exposed port used by this internal connection point.
    port: PortKey,
}

impl InterfaceComponent {
    /// Creates a resolved interface component.
    #[must_use]
    pub(crate) const fn new(id: ComponentKey, port: PortKey) -> Self {
        Self { id, port }
    }

    /// Returns the internal component identifier.
    #[must_use]
    pub(crate) const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the exposed port identifier.
    #[must_use]
    pub(crate) const fn port(&self) -> &PortKey {
        &self.port
    }

    /// Interns both identifiers without changing their values.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.port.launder(store);
    }
}
