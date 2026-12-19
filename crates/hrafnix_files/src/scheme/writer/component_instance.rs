use crate::common::serialize::serialize_component_key;
use crate::data::component_instance::ComponentInstance;
use crate::scheme::writer::definition_constraint::ConstraintDefinitionWriter;
use crate::scheme::writer::definition_variable::VariableDefinitionWriter;
use crate::scheme::writer::frozen_parameter::ParameterFrozenWriter;
use crate::scheme::writer::graphics::{PositionWriter, RotationWriter};
use crate::scheme::writer::metadata_general::MetadataWriter;
use crate::scheme::writer::metadata_gui::GuiMetadataWriter;
use crate::scheme::writer::port::PortWriter;
use crate::scheme::writer::source::ComponentSourceWriter;
use hrafnix_keys::ComponentKey;
use serde::Serialize;

/// Current JSON representation of a saved component instance.
#[derive(Debug, Serialize)]
pub(crate) struct ComponentInstanceWriter {
    /// Plain-string component identifier.
    #[serde(serialize_with = "serialize_component_key")]
    id: ComponentKey,
    /// Tagged source reference.
    source: ComponentSourceWriter,
    /// Saved child metadata, using the same schema as file metadata.
    metadata: MetadataWriter,
    /// Position in the containing drawing.
    position: PositionWriter,
    /// Clockwise quarter-turn rotation in integer degrees.
    rotation: RotationWriter,
    /// Saved dimensions and icon.
    gui_metadata: GuiMetadataWriter,
    /// Saved functional ports and their drawing metadata.
    ports: Vec<PortWriter>,
    /// Alternative required-port groups represented by plain-string identifiers.
    required_port_groups: Vec<Vec<String>>,
    /// Ordered parameter definitions and expressions.
    parameters: ParameterFrozenWriter,
    /// Ordered variable definitions from the child component.
    variables: VariableDefinitionWriter,
    /// Ordered declarative constraint definitions from the child component.
    constraints: ConstraintDefinitionWriter,
}

impl From<&ComponentInstance> for ComponentInstanceWriter {
    fn from(instance: &ComponentInstance) -> Self {
        let position = instance.position();
        Self {
            id: instance.id().clone(),
            source: ComponentSourceWriter::from(instance.source()),
            metadata: MetadataWriter::from(instance.metadata()),
            position: PositionWriter::from(&position),
            rotation: RotationWriter::from(&instance.rotation()),
            gui_metadata: GuiMetadataWriter::from(instance.gui_metadata()),
            ports: instance
                .ports()
                .iter()
                .map(|port| PortWriter::new(port, instance.gui_metadata().dimensions()))
                .collect(),
            required_port_groups: instance
                .required_port_groups()
                .iter()
                .map(|group| group.iter().map(|key| key.as_str().to_owned()).collect())
                .collect(),
            parameters: ParameterFrozenWriter::from(instance.parameters()),
            variables: VariableDefinitionWriter::from(instance.variables()),
            constraints: ConstraintDefinitionWriter::from(instance.constraints()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentInstanceWriter;
    use crate::data::component_instance::ComponentInstance;
    use crate::data::metadata_general::MetadataFile;
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::constant::metadata_gui::GuiMetadata;
    use hrafnix_domain::constant::{dimension::Dimension, position::Position, rotation::Rotation};
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_keys::{builtin_component_key, component_key};
    use serde_json::json;

    /// Minimal instance data without nested parameter or port definitions.
    fn instance() -> ComponentInstance {
        ComponentInstance::new(
            component_key!("example").into(),
            ComponentSource::Builtin {
                key: builtin_component_key!("builtin", "example", 1).into(),
            },
            MetadataFile::new(
                "Child".into(),
                "A child component.".into(),
                "Author".into(),
                MinimumVersion::new(1, 2),
            ),
            Position::new(-10, 20),
            Rotation::Degrees90,
            GuiMetadata::new(
                Dimension::new(10, 20),
                hrafnix_domain::Icon::File("icon.svg".into()),
            ),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
            Vec::new(),
        )
    }

    #[test]
    fn writes_all_snapshot_fields_without_interface_hash() {
        let instance = instance();
        assert_eq!(
            serde_json::to_value(ComponentInstanceWriter::from(&instance)).unwrap(),
            json!({
                "id": "example",
                "source": {"type": "builtin", "plugin": "builtin", "component_key": "example", "version": 1},
                "metadata": {
                    "display-name": "Child", "description": "A child component.",
                    "author": "Author", "minimum-version-major": 1, "minimum-version-minor": 2
                },
                "position": {"x": -10, "y": 20},
                "rotation": 90,
                "gui_metadata": {
                    "dimensions": {"width": 10, "height": 20},
                    "icon": {"type": "file", "path": "icon.svg"}
                },
                "ports": [],
                "required_port_groups": [],
                "parameters": [],
                "variables": [],
                "constraints": []
            }),
        );
    }
}
