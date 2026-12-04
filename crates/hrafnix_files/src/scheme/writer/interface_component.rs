use crate::common::serialize::{serialize_component_key, serialize_port_key};
use crate::data::interface_component::InterfaceComponent;
use crate::scheme::writer::graphics::{PositionWriter, RotationWriter};
use hrafnix_keys::{ComponentKey, PortKey};
use serde::Serialize;

/// Current JSON representation of an internal connection point for an exposed port.
#[derive(Debug, Serialize)]
pub(crate) struct InterfaceComponentWriter {
    /// Component identifier used by internal connection endpoints.
    #[serde(serialize_with = "serialize_component_key")]
    id: ComponentKey,
    /// Exposed port identifier used by internal connection endpoints.
    #[serde(serialize_with = "serialize_port_key")]
    port: PortKey,
    /// Position in the containing component's drawing.
    position: PositionWriter,
    /// Clockwise orientation in quarter-turn degrees.
    rotation: RotationWriter,
}

impl From<&InterfaceComponent> for InterfaceComponentWriter {
    fn from(interface: &InterfaceComponent) -> Self {
        Self {
            id: interface.id().to_owned(),
            port: interface.port().to_owned(),
            position: PositionWriter::from(&interface.position()),
            rotation: RotationWriter::from(&interface.rotation()),
        }
    }
}
