use crate::common::deserialize::deserialize_object;
use crate::data::interface_component::InterfaceComponent;
use crate::scheme::reader::v1::graphics::{PositionReaderV1, RotationReaderV1};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::Message;
use serde::Deserialize;

/// Version 1 internal connection point for an exposed component port.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InterfaceComponentReaderV1 {
    /// Plain-string component identifier, validated during conversion.
    id: String,
    /// Plain-string identifier of a port on the containing component.
    port: String,
    /// Position in the containing component's drawing.
    #[serde(deserialize_with = "deserialize_object")]
    position: PositionReaderV1,
    /// Clockwise degrees, rounded to the nearest quarter turn.
    rotation: RotationReaderV1,
}

impl TryFrom<InterfaceComponentReaderV1> for InterfaceComponent {
    type Error = Message;

    fn try_from(interface: InterfaceComponentReaderV1) -> Result<Self, Self::Error> {
        Ok(Self::new(
            ComponentKey::new(interface.id.into())?,
            PortKey::new(interface.port.into())?,
            interface.position.into(),
            interface.rotation.into(),
        ))
    }
}
