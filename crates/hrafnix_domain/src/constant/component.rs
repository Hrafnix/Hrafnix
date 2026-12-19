use super::{
    BackgroundDecoration, ComponentInstance, Connection, ForegroundDecoration, GuiMetadata,
    InterfaceComponent, Metadata, Port, Translations,
};
use crate::source::ComponentSource;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

/// A coherent immutable user-component snapshot, independent of codecs and locks.
///
/// Required-port flags/groups and minimum versions are derived by file conversion,
/// rather than maintained as independent writable state.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    /// Descriptive metadata.
    metadata: Metadata,
    /// Unresolved definition provenance.
    source: ComponentSource,
    /// External drawing metadata.
    gui_metadata: GuiMetadata,
    /// Exposed functional ports.
    ports: Vec<Port>,
    /// Foreground decorations.
    foreground_decorations: Vec<ForegroundDecoration>,
    /// Background decorations.
    background_decorations: Vec<BackgroundDecoration>,
    /// Nested instances.
    components: Vec<ComponentInstance>,
    /// Exposed-port internal connection points.
    interface_components: Vec<InterfaceComponent>,
    /// Internal connections.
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

impl Component {
    /// Creates an immutable snapshot without performing whole-document validation.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        metadata: Metadata,
        source: ComponentSource,
        gui_metadata: GuiMetadata,
        ports: Vec<Port>,
        foreground_decorations: Vec<ForegroundDecoration>,
        background_decorations: Vec<BackgroundDecoration>,
        components: Vec<ComponentInstance>,
        interface_components: Vec<InterfaceComponent>,
        connections: Vec<Connection>,
        translations: Translations,
        parameter_definition: ParameterObjectDefinition,
        variable_definition: VariableObjectDefinition,
        constraint_definition: ConstraintObjectDefinition,
    ) -> Self {
        Self {
            metadata,
            source,
            gui_metadata,
            ports,
            foreground_decorations,
            background_decorations,
            components,
            interface_components,
            connections,
            translations,
            parameter_definition,
            variable_definition,
            constraint_definition,
        }
    }

    /// Creates an empty definition with English source text and empty definitions.
    #[must_use]
    pub fn empty(metadata: Metadata, source: ComponentSource, gui_metadata: GuiMetadata) -> Self {
        Self::new(
            metadata,
            source,
            gui_metadata,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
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

    /// Returns unresolved definition provenance.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns external drawing metadata.
    #[must_use]
    pub const fn gui_metadata(&self) -> &GuiMetadata {
        &self.gui_metadata
    }

    /// Returns exposed functional ports.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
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

    /// Returns ordered nested instances.
    #[must_use]
    pub fn components(&self) -> &[ComponentInstance] {
        &self.components
    }

    /// Returns internal exposed-port connection points.
    #[must_use]
    pub fn interface_components(&self) -> &[InterfaceComponent] {
        &self.interface_components
    }

    /// Returns ordered internal connections.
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
        self.source.launder(store);
        self.translations.launder(store);
        self.parameter_definition.launder(store);
        self.variable_definition.launder(store);
        self.constraint_definition.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
        for decoration in &mut self.foreground_decorations {
            decoration.launder(store);
        }
        for decoration in &mut self.background_decorations {
            decoration.launder(store);
        }
        for component in &mut self.components {
            component.launder(store);
        }
        for interface in &mut self.interface_components {
            interface.launder(store);
        }
        for connection in &mut self.connections {
            connection.launder(store);
        }
    }
}
