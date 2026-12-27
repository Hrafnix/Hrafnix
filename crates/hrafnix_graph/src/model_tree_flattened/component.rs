use crate::model_tree::Port;
use hrafnix_expression_engine::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_keys::{BuiltinComponentKey, ComponentPath};
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;

/// A flattened built-in component instance with its evaluated parameters and variables.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Component {
    /// Instance identifiers from the model root down to this component.
    path: ComponentPath,
    /// Plugin, component identifier, and built-in version.
    key: BuiltinComponentKey,
    /// Ordered functional ports.
    ports: Vec<Port>,
    /// Evaluated parameter values.
    parameters: ParameterObjectComputedData,
    /// Evaluated variable values.
    variables: VariableObjectComputedData,
}

impl Component {
    /// Creates a flattened built-in component.
    #[must_use]
    pub(crate) const fn new(
        path: ComponentPath,
        key: BuiltinComponentKey,
        ports: Vec<Port>,
        parameters: ParameterObjectComputedData,
        variables: VariableObjectComputedData,
    ) -> Self {
        Self {
            path,
            key,
            ports,
            parameters,
            variables,
        }
    }

    /// Returns the component path from the model root down to this component.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn path(&self) -> &ComponentPath {
        &self.path
    }

    /// Returns the built-in component registry key.
    #[must_use]
    pub(crate) const fn key(&self) -> &BuiltinComponentKey {
        &self.key
    }

    /// Returns ordered functional ports.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns evaluated parameter values.
    #[must_use]
    pub(crate) const fn parameters(&self) -> &ParameterObjectComputedData {
        &self.parameters
    }

    /// Returns evaluated variable values.
    #[must_use]
    pub(crate) const fn variables(&self) -> &VariableObjectComputedData {
        &self.variables
    }

    /// Interns nested values without changing the component's contents.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
        self.path.launder(store);
        self.key.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
        self.parameters.launder(store);
        self.variables.launder(store);
    }
}
