use super::{Component, Connection};
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_model_settings::{default_model_global_settings, reconcile_model_global_settings};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// A coherent immutable resolved model tree for simulation, without drawing data.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// Name shown in diagnostics.
    display_name: ShareableString,
    /// Frozen global settings.
    global_settings: GlobalObjectFrozen,
    /// Ordered nested resolved components.
    components: Vec<Component>,
    /// Ordered connections.
    connections: Vec<Connection>,
    /// Parameter definitions.
    parameter_definition: ParameterObjectDefinition,
    /// Variable definitions.
    variable_definition: VariableObjectDefinition,
    /// Declarative boolean constraints.
    constraint_definition: ConstraintObjectDefinition,
}

impl Model {
    /// Creates an immutable resolved model tree, reconciling `global_settings` onto Hrafnix's
    /// canonical schema.
    #[must_use]
    pub fn new(
        display_name: ShareableString,
        global_settings: &GlobalObjectFrozen,
        components: Vec<Component>,
        connections: Vec<Connection>,
        parameter_definition: ParameterObjectDefinition,
        variable_definition: VariableObjectDefinition,
        constraint_definition: ConstraintObjectDefinition,
    ) -> Self {
        Self {
            display_name,
            global_settings: reconcile_model_global_settings(global_settings),
            components,
            connections,
            parameter_definition,
            variable_definition,
            constraint_definition,
        }
    }

    /// Creates an empty model with canonical global settings and empty definitions.
    #[must_use]
    pub fn empty(display_name: ShareableString) -> Self {
        Self::new(
            display_name,
            default_model_global_settings(),
            Vec::new(),
            Vec::new(),
            ParameterObjectDefinition::builder().finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::builder().finish(),
        )
    }

    /// Returns the name shown in diagnostics.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns frozen global settings.
    #[must_use]
    pub const fn global_settings(&self) -> &GlobalObjectFrozen {
        &self.global_settings
    }

    /// Returns ordered nested resolved components.
    #[must_use]
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// Returns ordered connections.
    #[must_use]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// Returns parameter definitions.
    #[must_use]
    pub const fn parameter_definition(&self) -> &ParameterObjectDefinition {
        &self.parameter_definition
    }

    /// Returns variable definitions.
    #[must_use]
    pub const fn variable_definition(&self) -> &VariableObjectDefinition {
        &self.variable_definition
    }

    /// Returns declarative constraint definitions.
    #[must_use]
    pub const fn constraint_definition(&self) -> &ConstraintObjectDefinition {
        &self.constraint_definition
    }

    /// Interns nested values without changing the snapshot's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.display_name = store.launder(&self.display_name);
        self.global_settings.launder(store);
        self.parameter_definition.launder(store);
        self.variable_definition.launder(store);
        self.constraint_definition.launder(store);
        for component in &mut self.components {
            component.launder(store);
        }
        for connection in &mut self.connections {
            connection.launder(store);
        }
    }
}
