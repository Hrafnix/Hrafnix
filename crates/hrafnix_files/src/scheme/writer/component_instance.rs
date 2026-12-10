use crate::common::serialize::{serialize_component_key, serialize_shareable_string};
use crate::data::component_instance::ComponentInstance;
use crate::scheme::writer::frozen_parameter::ParameterFrozenWriter;
use crate::scheme::writer::graphics::{PositionWriter, RotationWriter};
use crate::scheme::writer::metadata_gui::GuiMetadataWriter;
use crate::scheme::writer::port::PortWriter;
use crate::scheme::writer::source::ComponentSourceWriter;
use hrafnix_keys::ComponentKey;
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;

/// Current JSON representation of a saved component instance.
#[derive(Debug, Serialize)]
pub(crate) struct ComponentInstanceWriter {
    /// Plain-string component identifier.
    #[serde(serialize_with = "serialize_component_key")]
    id: ComponentKey,
    /// Saved display name as a plain string.
    #[serde(serialize_with = "serialize_shareable_string")]
    display_name: ShareableString,
    /// Saved free-form description as a plain string.
    #[serde(serialize_with = "serialize_shareable_string")]
    description: ShareableString,
    /// Tagged source reference.
    source: ComponentSourceWriter,
    /// Saved major part of the child's minimum Hrafnix version.
    minimum_version_major: u16,
    /// Saved minor part of the child's minimum Hrafnix version.
    minimum_version_minor: u16,
    /// Position in the containing drawing.
    position: PositionWriter,
    /// Clockwise quarter-turn rotation in integer degrees.
    rotation: RotationWriter,
    /// Saved dimensions and icon.
    gui_metadata: GuiMetadataWriter,
    /// Saved functional ports and their drawing metadata.
    ports: Vec<PortWriter>,
    /// Ordered parameter definitions and expressions.
    parameters: ParameterFrozenWriter,
}

impl From<&ComponentInstance> for ComponentInstanceWriter {
    fn from(instance: &ComponentInstance) -> Self {
        let position = instance.position();
        Self {
            id: instance.id().clone(),
            display_name: instance.display_name().clone(),
            description: instance.description().clone(),
            source: ComponentSourceWriter::from(instance.source()),
            minimum_version_major: instance.minimum_version().major(),
            minimum_version_minor: instance.minimum_version().minor(),
            position: PositionWriter::from(&position),
            rotation: RotationWriter::from(&instance.rotation()),
            gui_metadata: GuiMetadataWriter::from(instance.gui_metadata()),
            ports: instance
                .ports()
                .iter()
                .map(|port| PortWriter::new(port, instance.gui_metadata().dimensions()))
                .collect(),
            parameters: ParameterFrozenWriter::from(instance.parameters()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentInstanceWriter;
    use crate::data::component_instance::ComponentInstance;
    use hrafnix_common::minimum_version::MinimumVersion;
    use hrafnix_common::source::ComponentSource;
    use hrafnix_datastore::definition::ParameterObjectDefinition;
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
    use hrafnix_gui_common::constant::{
        dimension::Dimension, position::Position, rotation::Rotation,
    };
    use hrafnix_keys::{ComponentKey, builtin_component_key, component_key};
    use hrafnix_shareable_string::ShareableString;
    use serde_json::json;

    /// Minimal instance data without nested parameter or port definitions.
    fn instance(
        id: ComponentKey,
        display_name: impl Into<ShareableString>,
        description: impl Into<ShareableString>,
    ) -> ComponentInstance {
        ComponentInstance::new(
            id,
            display_name,
            description,
            ComponentSource::Builtin {
                key: builtin_component_key!("builtin", "example", 1).into(),
            },
            MinimumVersion::new(1, 2),
            Position::new(-10, 20),
            Rotation::Degrees90,
            GuiMetadata::new(
                Dimension::new(10, 20),
                hrafnix_gui_common::Icon::File("icon.svg".into()),
            ),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
        )
    }

    #[test]
    fn accepts_mixed_string_inputs_without_changing_snapshot_data() {
        let id: ComponentKey = component_key!("example").into();
        let description = "An example component instance.";
        let expected = instance(id.clone(), "Example", description);
        for actual in [
            instance(id.clone(), "Example", description.to_owned()),
            instance(
                id.clone(),
                String::from("Example"),
                ShareableString::from(description),
            ),
            instance(id, ShareableString::from("Example"), description),
        ] {
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn writes_all_snapshot_fields_without_interface_hash() {
        let instance = instance(
            component_key!("example").into(),
            "Example",
            "An example component instance.",
        );
        assert_eq!(
            serde_json::to_value(ComponentInstanceWriter::from(&instance)).unwrap(),
            json!({
                "id": "example",
                "display_name": "Example",
                "description": "An example component instance.",
                "source": {"type": "builtin", "plugin": "builtin", "component_key": "example", "version": 1},
                "minimum_version_major": 1, "minimum_version_minor": 2,
                "position": {"x": -10, "y": 20},
                "rotation": 90,
                "gui_metadata": {
                    "dimensions": {"width": 10, "height": 20},
                    "icon": {"type": "file", "path": "icon.svg"}
                },
                "ports": [],
                "parameters": []
            }),
        );
    }
}
