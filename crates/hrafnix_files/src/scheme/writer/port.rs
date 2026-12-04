use crate::common::serialize::serialize_port_key;
use crate::data::graphics::Dimension;
use crate::data::port::Port;
use hrafnix_common::port::PortType;
use hrafnix_keys::PortKey;
use serde::Serialize;

/// The current JSON representation of a functional component port.
#[derive(Debug, Serialize)]
pub(crate) struct PortWriter {
    /// Validated identifier of the port, represented by a plain string.
    #[serde(serialize_with = "serialize_port_key")]
    id: PortKey,
    /// The role of the connection.
    #[serde(rename = "type")]
    port_type: PortTypeWriter,
    /// Drawing metadata with the location capped to the component dimensions.
    gui_metadata: PortGuiMetadataWriter,
}

impl PortWriter {
    /// Creates a writer with the port location capped to the component dimensions.
    pub(crate) fn new(port: &Port, dimensions: Dimension) -> Self {
        let location = port.gui_metadata().location();
        Self {
            id: port.id().clone(),
            port_type: port.port_type().into(),
            gui_metadata: PortGuiMetadataWriter {
                location: PortLocationWriter {
                    x: location.x().min(dimensions.width()),
                    y: location.y().min(dimensions.height()),
                },
            },
        }
    }
}

/// The current JSON representation of per-port drawing metadata.
#[derive(Debug, Serialize)]
struct PortGuiMetadataWriter {
    /// Icon-local drawing coordinates.
    location: PortLocationWriter,
}

/// The current JSON names for connection roles.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
enum PortTypeWriter {
    /// Receives a signal.
    Input,
    /// Emits a signal.
    Output,
    /// Exchanges physical power.
    Power,
    /// Exchanges signals in both directions.
    BidirectionalSignal,
    /// Exposes a subsystem connection.
    System,
    /// Contains multiple physical subports.
    PowerMulti,
    /// Contains multiple signal-input subports.
    InputMulti,
}

impl From<PortType> for PortTypeWriter {
    fn from(port_type: PortType) -> Self {
        match port_type {
            PortType::Input => Self::Input,
            PortType::Output => Self::Output,
            PortType::Power => Self::Power,
            PortType::BidirectionalSignal => Self::BidirectionalSignal,
            PortType::System => Self::System,
            PortType::PowerMulti => Self::PowerMulti,
            PortType::InputMulti => Self::InputMulti,
        }
    }
}

/// The current JSON representation of an icon-local location.
#[derive(Debug, Serialize)]
struct PortLocationWriter {
    /// Horizontal coordinate.
    x: u16,
    /// Vertical coordinate.
    y: u16,
}

#[cfg(test)]
mod tests {
    use super::PortWriter;
    use crate::common::deserialize::RootObject;
    use crate::data::graphics::Dimension;
    use crate::data::port::{Port, PortGuiMetadata, PortLocation};
    use crate::scheme::reader::v1::port::{PortReaderV1, convert_ports};
    use hrafnix_common::port::PortType;
    use hrafnix_keys::port_key;
    use serde_json::json;

    #[test]
    fn all_port_types_and_boundary_locations_round_trip() {
        for (port_type, name) in [
            (PortType::Input, "input"),
            (PortType::Output, "output"),
            (PortType::Power, "power"),
            (PortType::BidirectionalSignal, "bidirectional-signal"),
            (PortType::System, "system"),
            (PortType::PowerMulti, "power-multi"),
            (PortType::InputMulti, "input-multi"),
        ] {
            for (width, height) in [(100, 50), (0, 0), (0, u16::MAX), (u16::MAX, 0)] {
                for (x, y) in [(0, 0), (width, height), (width, 0), (0, height)] {
                    let port = Port::new(
                        port_key!("temperature_out1").into(),
                        port_type,
                        PortGuiMetadata::new(PortLocation::new(x, y)),
                    );
                    let dimensions = Dimension::new(width, height);
                    let value = serde_json::to_value(PortWriter::new(&port, dimensions)).unwrap();
                    assert_eq!(
                        value,
                        json!({
                            "id": "temperature_out1", "type": name,
                            "gui_metadata": {"location": {"x": x, "y": y}},
                        })
                    );
                    let reader: RootObject<PortReaderV1> = serde_json::from_value(value).unwrap();
                    assert_eq!(
                        convert_ports(vec![reader.document], dimensions).unwrap(),
                        [port]
                    );
                }
            }
        }
    }

    #[test]
    fn writing_caps_locations_to_component_bounds_without_mutation() {
        for (width, height) in [(100, 50), (0, 0), (0, u16::MAX), (u16::MAX, 0)] {
            for (x, y) in [
                (101, 25),
                (100, 51),
                (u16::MAX, 0),
                (0, u16::MAX),
                (u16::MAX, u16::MAX),
            ] {
                let port = Port::new(
                    port_key!("temperature").into(),
                    PortType::Output,
                    PortGuiMetadata::new(PortLocation::new(x, y)),
                );
                let original = port.clone();
                let value =
                    serde_json::to_value(PortWriter::new(&port, Dimension::new(width, height)))
                        .unwrap();
                assert_eq!(
                    value,
                    json!({
                        "id": "temperature", "type": "output",
                        "gui_metadata": {"location": {"x": x.min(width), "y": y.min(height)}},
                    })
                );
                assert_eq!(port, original);
            }
        }
    }
}
