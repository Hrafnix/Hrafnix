use super::{GuiMetadata, Metadata, Port, Position, Rotation};
use crate::source::ComponentSource;
use hrafnix_datastore::definition::{ConstraintObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// Immutable component instance with an unresolved definition snapshot.
///
/// Convert to an editable copy to change it, then convert back to store it.
/// Derived file hashes are recomputed during file conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentInstance {
    /// Identifier within the containing document.
    id: ComponentKey,
    /// Unresolved component definition reference.
    source: ComponentSource,
    /// Child definition metadata.
    metadata: Metadata,
    /// Position in the containing drawing.
    position: Position,
    /// Clockwise rotation.
    rotation: Rotation,
    /// Child drawing dimensions and icon.
    gui_metadata: GuiMetadata,
    /// Ordered functional ports.
    ports: Vec<Port>,
    /// Alternative required-port groups from the child definition.
    required_port_groups: Vec<Vec<PortKey>>,
    /// Parameter definitions and frozen expressions.
    parameters: ParameterObjectFrozen,
    /// Variable definitions from the child definition.
    variables: VariableObjectDefinition,
    /// Declarative constraint definitions from the child definition.
    constraints: ConstraintObjectDefinition,
}

impl ComponentInstance {
    /// Creates an immutable component instance snapshot.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        id: ComponentKey,
        source: ComponentSource,
        metadata: Metadata,
        position: Position,
        rotation: Rotation,
        gui_metadata: GuiMetadata,
        ports: Vec<Port>,
        parameters: ParameterObjectFrozen,
        variables: VariableObjectDefinition,
        constraints: ConstraintObjectDefinition,
        required_port_groups: Vec<Vec<PortKey>>,
    ) -> Self {
        Self {
            id,
            source,
            metadata,
            position,
            rotation,
            gui_metadata,
            ports,
            required_port_groups,
            parameters,
            variables,
            constraints,
        }
    }

    /// Returns the instance identifier.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the unresolved definition reference.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns child definition metadata.
    #[must_use]
    pub const fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    /// Returns the drawing position.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the clockwise rotation.
    #[must_use]
    pub const fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Returns drawing dimensions and the icon.
    #[must_use]
    pub const fn gui_metadata(&self) -> &GuiMetadata {
        &self.gui_metadata
    }

    /// Returns ordered functional ports.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns alternative required-port groups.
    #[must_use]
    pub fn required_port_groups(&self) -> &[Vec<PortKey>] {
        &self.required_port_groups
    }

    /// Returns frozen parameter definitions and expressions.
    #[must_use]
    pub const fn parameters(&self) -> &ParameterObjectFrozen {
        &self.parameters
    }

    /// Returns variable definitions from the child definition.
    #[must_use]
    pub const fn variables(&self) -> &VariableObjectDefinition {
        &self.variables
    }

    /// Returns declarative constraint definitions from the child definition.
    #[must_use]
    pub const fn constraints(&self) -> &ConstraintObjectDefinition {
        &self.constraints
    }

    /// Interns this snapshot's strings without changing its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.source.launder(store);
        self.metadata.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
        for group in &mut self.required_port_groups {
            for key in group {
                key.launder(store);
            }
        }
        self.parameters.launder(store);
        self.variables.launder(store);
        self.constraints.launder(store);
    }
}

impl From<ComponentInstance> for crate::editable::ComponentInstance {
    fn from(instance: ComponentInstance) -> Self {
        Self::new(
            instance.id,
            instance.source,
            instance.metadata.into(),
            instance.position.into(),
            instance.rotation.into(),
            instance.gui_metadata.into(),
            instance.ports.into_iter().map(Into::into).collect(),
            instance.parameters,
            instance.variables,
            instance.constraints,
            instance.required_port_groups,
        )
    }
}
