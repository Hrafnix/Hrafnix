use super::Port;
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey};
use hrafnix_shareable_string::ShareableString;
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;

/// A resolved immutable built-in component node within a model tree.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BuiltInComponent {
    /// Identifier within the containing document.
    id: ComponentKey,
    /// Plugin, component identifier, and built-in version.
    key: BuiltinComponentKey,
    /// Name shown in diagnostics.
    display_name: ShareableString,
    /// Ordered functional ports.
    ports: Vec<Port>,
    /// Parameter definitions and frozen expressions.
    parameters: ParameterObjectFrozen,
}

impl BuiltInComponent {
    /// Creates an immutable resolved built-in component node.
    #[must_use]
    pub(crate) const fn new(
        id: ComponentKey,
        key: BuiltinComponentKey,
        display_name: ShareableString,
        ports: Vec<Port>,
        parameters: ParameterObjectFrozen,
    ) -> Self {
        Self {
            id,
            key,
            display_name,
            ports,
            parameters,
        }
    }

    /// Returns the component identifier within its parent document.
    #[must_use]
    pub(crate) const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the built-in component registry key.
    #[must_use]
    pub(crate) const fn key(&self) -> &BuiltinComponentKey {
        &self.key
    }

    /// Returns ordered functional ports.
    #[must_use]
    pub(crate) fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns frozen parameter definitions and expressions.
    #[must_use]
    pub(crate) const fn parameters(&self) -> &ParameterObjectFrozen {
        &self.parameters
    }

    /// Interns nested values without changing the component's contents.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.key.launder(store);
        self.display_name = store.launder(&self.display_name);
        for port in &mut self.ports {
            port.launder(store);
        }
        self.parameters.launder(store);
    }
}
