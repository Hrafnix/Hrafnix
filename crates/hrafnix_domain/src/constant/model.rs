use super::{
    BackgroundDecoration, ComponentInstance, Connection, ForegroundDecoration, Metadata,
    Translations,
};
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_model_settings::{default_model_global_settings, reconcile_model_global_settings};
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

/// A coherent immutable model snapshot, independent of file codecs and locks.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// Descriptive metadata.
    metadata: Metadata,
    /// Foreground drawing values.
    foreground_decorations: Vec<ForegroundDecoration>,
    /// Background drawing values.
    background_decorations: Vec<BackgroundDecoration>,
    /// Frozen global settings.
    global_settings: GlobalObjectFrozen,
    /// Ordered nested instances.
    components: Vec<ComponentInstance>,
    /// Ordered connections.
    connections: Vec<Connection>,
    /// Source language and translations.
    translations: Translations,
    /// Parameter definitions.
    parameter_definition: ParameterObjectDefinition,
    /// Variable definitions.
    variable_definition: VariableObjectDefinition,
    /// Declarative boolean constraints.
    constraint_definition: ConstraintObjectDefinition,
}

impl Model {
    /// Creates an immutable snapshot, reconciling `global_settings` onto Hrafnix's canonical schema.
    /// File conversions derive versions and hashes again.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        metadata: Metadata,
        foreground_decorations: Vec<ForegroundDecoration>,
        background_decorations: Vec<BackgroundDecoration>,
        global_settings: &GlobalObjectFrozen,
        components: Vec<ComponentInstance>,
        connections: Vec<Connection>,
        translations: Translations,
        parameter_definition: ParameterObjectDefinition,
        variable_definition: VariableObjectDefinition,
        constraint_definition: ConstraintObjectDefinition,
    ) -> Self {
        Self {
            metadata,
            foreground_decorations,
            background_decorations,
            global_settings: reconcile_model_global_settings(global_settings),
            components,
            connections,
            translations,
            parameter_definition,
            variable_definition,
            constraint_definition,
        }
    }

    /// Creates an empty model with English source text, canonical global settings, and empty definitions.
    #[must_use]
    pub fn empty(metadata: Metadata) -> Self {
        Self::new(
            metadata,
            Vec::new(),
            Vec::new(),
            default_model_global_settings(),
            Vec::new(),
            Vec::new(),
            Translations::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::builder().finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::builder().finish(),
        )
    }

    /// Returns descriptive metadata.
    #[must_use]
    pub const fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    /// Returns foreground decorations.
    #[must_use]
    pub fn foreground_decorations(&self) -> &[ForegroundDecoration] {
        &self.foreground_decorations
    }

    /// Returns background decorations.
    #[must_use]
    pub fn background_decorations(&self) -> &[BackgroundDecoration] {
        &self.background_decorations
    }

    /// Returns frozen global settings.
    #[must_use]
    pub const fn global_settings(&self) -> &GlobalObjectFrozen {
        &self.global_settings
    }

    /// Returns ordered nested instances.
    #[must_use]
    pub fn components(&self) -> &[ComponentInstance] {
        &self.components
    }

    /// Returns ordered connections.
    #[must_use]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// Returns source-language and translation data.
    #[must_use]
    pub const fn translations(&self) -> &Translations {
        &self.translations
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
        self.metadata.launder(store);
        self.global_settings.launder(store);
        self.translations.launder(store);
        self.parameter_definition.launder(store);
        self.variable_definition.launder(store);
        self.constraint_definition.launder(store);
        for decoration in &mut self.foreground_decorations {
            decoration.launder(store);
        }
        for decoration in &mut self.background_decorations {
            decoration.launder(store);
        }
        for component in &mut self.components {
            component.launder(store);
        }
        for connection in &mut self.connections {
            connection.launder(store);
        }
    }
}
