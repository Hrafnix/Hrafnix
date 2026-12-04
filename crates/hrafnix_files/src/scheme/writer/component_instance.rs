use crate::common::serialize::serialize_component_key;
use crate::common::validate::ensure_unique_keys;
use crate::data::component_instance::ComponentInstance;
use crate::data::port::Port;
use crate::scheme::writer::frozen_parameter::ParameterFrozenWriter;
use crate::scheme::writer::graphics::PositionWriter;
use crate::scheme::writer::metadata_gui::GuiMetadataWriter;
use crate::scheme::writer::port::PortWriter;
use crate::scheme::writer::source::ComponentSourceWriter;
use hrafnix_keys::ComponentKey;
use hrafnix_message::message::Message;
use serde::Serialize;

/// Current JSON representation of a saved component instance.
#[derive(Debug, Serialize)]
pub(crate) struct ComponentInstanceWriter {
    /// Plain-string component identifier.
    #[serde(serialize_with = "serialize_component_key")]
    id: ComponentKey,
    /// Tagged source reference.
    source: ComponentSourceWriter,
    /// Position in the containing drawing.
    position: PositionWriter,
    /// Saved dimensions, rotation, and icon.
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
            source: ComponentSourceWriter::from(instance.source()),
            position: PositionWriter::from(&position),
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

/// Rejects repeated component identifiers and repeated port identifiers within snapshots.
pub(crate) fn validate_component_instances(instances: &[ComponentInstance]) -> Result<(), Message> {
    ensure_unique_keys(
        instances.iter().map(ComponentInstance::id),
        "files_duplicate_component_id",
    )?;
    for instance in instances {
        ensure_unique_keys(
            instance.ports().iter().map(Port::id),
            "files_duplicate_port_id",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ComponentInstanceWriter, validate_component_instances};
    use crate::data::component_instance::ComponentInstance;
    use crate::data::graphics::{Dimension, Position, Rotation};
    use crate::data::metadata_gui::GuiMetadata;
    use hrafnix_common::source::ComponentSource;
    use hrafnix_datastore::definition::ParameterObjectDefinition;
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_keys::{ComponentKey, component_key};
    use serde_json::json;

    /// Minimal instance data without nested parameter or port definitions.
    fn instance(id: ComponentKey) -> ComponentInstance {
        ComponentInstance::new(
            id,
            ComponentSource::Builtin {
                name: "builtin.example".into(),
                version: 1,
            },
            Position::new(-10, 20),
            GuiMetadata::new(
                Dimension::new(10, 20),
                Rotation::Degrees90,
                "icon.svg".into(),
            ),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
        )
    }

    #[test]
    fn writes_all_snapshot_fields_without_interface_hash() {
        let instance = instance(component_key!("example").into());
        assert_eq!(
            serde_json::to_value(ComponentInstanceWriter::from(&instance)).unwrap(),
            json!({
                "id": "example",
                "source": {"type": "builtin", "name": "builtin.example", "version": 1},
                "position": {"x": -10, "y": 20},
                "gui_metadata": {
                    "dimensions": {"width": 10, "height": 20},
                    "rotation": 90, "icon": "icon.svg"
                },
                "ports": [],
                "parameters": []
            }),
        );
    }

    #[test]
    fn validates_component_ids_before_saving() {
        assert!(validate_component_instances(&[]).is_ok());
        let first = instance(component_key!("example").into());
        let other = instance(component_key!("another").into());
        assert!(validate_component_instances(&[first.clone(), other]).is_ok());
        let error = validate_component_instances(&[first.clone(), first]).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_component_id"
        );
    }
}
