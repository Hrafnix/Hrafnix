//! Editable component instances with frozen datastore snapshots.

use crate::types::{ComponentSource, GuiMetadata, Port, Position};
use hrafnix_datastore::{
    definition::ParameterObjectDefinition, editable::ParameterObjectEditable,
    frozen::ParameterObjectFrozen,
};
use hrafnix_files::{
    builder,
    data::{component::ComponentFile, component_instance as file},
};
use hrafnix_keys::ComponentKey;

/// An editable instance with saved source, icon, port, and parameter snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentInstance {
    /// Identifier unique within the containing canvas.
    pub id: ComponentKey,
    /// Unresolved component provenance; opening a design does not load it.
    pub source: ComponentSource,
    /// Position in the containing canvas.
    pub position: Position,
    /// Saved icon drawing metadata.
    pub gui_metadata: GuiMetadata,
    /// Saved ports.
    pub ports: Vec<Port>,
    /// Frozen expressions and their embedded schema.
    pub parameters: ParameterObjectFrozen,
}

impl ComponentInstance {
    /// Creates an empty instance; callers can supply built-in or saved interface data.
    #[must_use]
    pub fn new(id: ComponentKey, source: ComponentSource) -> Self {
        Self {
            id,
            source,
            position: Position::default(),
            gui_metadata: GuiMetadata::default(),
            ports: Vec::new(),
            parameters: ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
        }
    }

    /// Instantiates a component's saved interface using its default parameter values.
    #[must_use]
    pub fn from_component(id: ComponentKey, component: &ComponentFile) -> Self {
        Self {
            id,
            source: component.source().clone(),
            position: Position::default(),
            gui_metadata: component.gui_metadata().into(),
            ports: component.ports().iter().map(Into::into).collect(),
            parameters: ParameterObjectFrozen::new(component.parameter_definition().clone()),
        }
    }

    /// Returns an independent editable parameter copy.
    #[must_use]
    pub fn edit_parameters(&self) -> ParameterObjectEditable {
        self.parameters.thaw()
    }

    /// Merges edited expressions back into the stored frozen parameter snapshot.
    ///
    /// As with the datastore's `merge_from`, the current schema is preserved.
    pub fn merge_parameters(&mut self, edited: &ParameterObjectEditable) {
        self.parameters.merge_from(&edited.freeze());
    }

    /// Builds an immutable snapshot with a fresh interface hash.
    #[must_use]
    pub fn snapshot(&self) -> file::ComponentInstance {
        builder::component_instance(
            self.id.clone(),
            self.source.clone(),
            self.position.into(),
            (&self.gui_metadata).into(),
            self.ports
                .iter()
                .map(|port| port.snapshot(self.gui_metadata.dimensions))
                .collect(),
            self.parameters.clone(),
        )
    }
}

impl From<&file::ComponentInstance> for ComponentInstance {
    fn from(value: &file::ComponentInstance) -> Self {
        Self {
            id: value.id().clone(),
            source: value.source().clone(),
            position: value.position().into(),
            gui_metadata: value.gui_metadata().into(),
            ports: value.ports().iter().map(Into::into).collect(),
            parameters: value.parameters().clone(),
        }
    }
}
