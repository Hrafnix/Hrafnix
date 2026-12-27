use crate::common::serialize::{serialize_port_key, serialize_shareable_string};
use crate::data::port::Port;
use hrafnix_domain::constant::dimension::Dimension;
use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
use hrafnix_keys::PortKey;
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;

/// The current JSON representation of a functional component port.
#[derive(Debug, Serialize)]
pub(crate) struct PortWriter {
    /// Validated identifier of the port, represented by a plain string.
    #[serde(serialize_with = "serialize_port_key")]
    id: PortKey,
    /// Saved display name as a plain string.
    #[serde(serialize_with = "serialize_shareable_string")]
    display_name: ShareableString,
    /// The role of the connection.
    #[serde(rename = "type")]
    port_type: PortTypeWriter,
    /// The supported node domain derived from the connection type.
    kind: PortDomainWriter,
    /// Saved or derived connection requirement.
    required: bool,
    /// Drawing metadata with the location capped to the component dimensions.
    gui_metadata: PortGuiMetadataWriter,
}

impl PortWriter {
    /// Creates a writer with the port location capped to the component dimensions.
    pub(crate) fn new(port: &Port, dimensions: Dimension) -> Self {
        let location = port.gui_metadata().location();
        Self {
            id: port.id().clone(),
            display_name: port.display_name().clone(),
            port_type: port.port_type().into(),
            kind: port.port_type().into(),
            required: port.required(),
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
    /// Exchanges physical power with C-type causality.
    PowerC,
    /// Exchanges physical power with Q-type causality.
    PowerQ,
    /// Exchanges signals in both directions.
    BidirectionalSignal,
    /// Contains multiple C-type power subports.
    PowerCMulti,
    /// Contains multiple Q-type power subports.
    PowerQMulti,
    /// Observes a physical power node without imposing C or Q causality.
    PowerRead,
    /// Contains multiple signal-input subports.
    InputMulti,
    /// Exchanges discrete Petri-net state and token flow with C-type causality.
    PetriNetC,
    /// Exchanges discrete Petri-net state and token flow with Q-type causality.
    PetriNetQ,
    /// Contains multiple C-type Petri-net subports.
    PetriNetCMulti,
    /// Contains multiple Q-type Petri-net subports.
    PetriNetQMulti,
    /// A temporary placeholder that cannot be serialized.
    #[serde(serialize_with = "serialize_unknown_port")]
    Unknown,
}

impl From<PortType> for PortTypeWriter {
    fn from(port_type: PortType) -> Self {
        use hrafnix_domain::port::PortCausality;
        match port_type {
            PortType::Input(_) => Self::Input,
            PortType::Output(_) => Self::Output,
            PortType::Power(_, PortCausality::C) => Self::PowerC,
            PortType::Power(_, PortCausality::Q) => Self::PowerQ,
            PortType::BidirectionalSignal(_) => Self::BidirectionalSignal,
            PortType::PowerMulti(_, PortCausality::C) => Self::PowerCMulti,
            PortType::PowerMulti(_, PortCausality::Q) => Self::PowerQMulti,
            PortType::PowerRead(_) => Self::PowerRead,
            PortType::InputMulti(_) => Self::InputMulti,
            PortType::PetriNet(PortCausality::C) => Self::PetriNetC,
            PortType::PetriNet(PortCausality::Q) => Self::PetriNetQ,
            PortType::PetriNetMulti(PortCausality::C) => Self::PetriNetCMulti,
            PortType::PetriNetMulti(PortCausality::Q) => Self::PetriNetQMulti,
            PortType::Unknown => Self::Unknown,
        }
    }
}

/// The current JSON names for node domains.
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum PortDomainWriter {
    /// A scalar signal.
    Signal,
    /// A dynamically sized multidimensional signal.
    SignalNd,
    /// A two-dimensional signal.
    #[serde(rename = "signal_2d")]
    Signal2D,
    /// A three-dimensional signal.
    #[serde(rename = "signal_3d")]
    Signal3D,
    /// Hydraulic pressure and flow.
    Hydraulic,
    /// Temperature-aware hydraulics.
    HydraulicTemperature,
    /// Pneumatic pressure, energy flow, and mass flow.
    Pneumatic,
    /// Translational force and velocity.
    TranslationalMechanical,
    /// Rotational torque and angular velocity.
    RotationalMechanical,
    /// Electric voltage and current.
    Electric,
    /// Planar mechanical force, velocity, and torque.
    PlanarMechanical,
    /// Petri net state and flow.
    PetriNet,
    /// A temporary placeholder that cannot be serialized.
    #[serde(serialize_with = "serialize_unknown_port")]
    Unknown,
}

impl From<PortType> for PortDomainWriter {
    fn from(port_type: PortType) -> Self {
        match port_type {
            PortType::Input(kind)
            | PortType::Output(kind)
            | PortType::BidirectionalSignal(kind)
            | PortType::InputMulti(kind) => kind.into(),
            PortType::Power(kind, _)
            | PortType::PowerMulti(kind, _)
            | PortType::PowerRead(kind) => kind.into(),
            PortType::PetriNet(_) | PortType::PetriNetMulti(_) => Self::PetriNet,
            PortType::Unknown => Self::Unknown,
        }
    }
}

impl From<SignalKind> for PortDomainWriter {
    fn from(kind: SignalKind) -> Self {
        match kind {
            SignalKind::Scalar => Self::Signal,
            SignalKind::NDimensional => Self::SignalNd,
            SignalKind::TwoDimensional => Self::Signal2D,
            SignalKind::ThreeDimensional => Self::Signal3D,
        }
    }
}

impl From<PowerKind> for PortDomainWriter {
    fn from(kind: PowerKind) -> Self {
        match kind {
            PowerKind::Hydraulic => Self::Hydraulic,
            PowerKind::HydraulicTemperature => Self::HydraulicTemperature,
            PowerKind::Pneumatic => Self::Pneumatic,
            PowerKind::TranslationalMechanical => Self::TranslationalMechanical,
            PowerKind::RotationalMechanical => Self::RotationalMechanical,
            PowerKind::Electric => Self::Electric,
            PowerKind::PlanarMechanical => Self::PlanarMechanical,
        }
    }
}

/// Rejects unknown ports even when serialization bypasses file validation.
fn serialize_unknown_port<S: serde::Serializer>(_serializer: S) -> Result<S::Ok, S::Error> {
    Err(serde::ser::Error::custom(
        "unknown ports cannot be serialized",
    ))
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
    use super::{PortDomainWriter, PortTypeWriter, PortWriter};
    use crate::common::deserialize::RootObject;
    use crate::data::port::Port;
    use crate::scheme::reader::v1::port::{PortReaderV1, convert_ports};
    use hrafnix_domain::constant::PortGuiMetadata;
    use hrafnix_domain::constant::dimension::Dimension;
    use hrafnix_domain::constant::port_location::PortLocation;
    use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
    use hrafnix_keys::port_key;
    use serde_json::json;

    #[test]
    fn all_port_types_and_boundary_locations_round_trip() {
        use hrafnix_domain::port::PortCausality;
        for (port_type, name, kind) in [
            (PortType::Input(SignalKind::Scalar), "input", "signal"),
            (PortType::Output(SignalKind::Scalar), "output", "signal"),
            (
                PortType::Power(PowerKind::Hydraulic, PortCausality::C),
                "power-c",
                "hydraulic",
            ),
            (
                PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                "power-q",
                "hydraulic",
            ),
            (
                PortType::BidirectionalSignal(SignalKind::Scalar),
                "bidirectional-signal",
                "signal",
            ),
            (
                PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::C),
                "power-c-multi",
                "hydraulic",
            ),
            (
                PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::Q),
                "power-q-multi",
                "hydraulic",
            ),
            (
                PortType::PowerRead(PowerKind::Hydraulic),
                "power-read",
                "hydraulic",
            ),
            (
                PortType::InputMulti(SignalKind::Scalar),
                "input-multi",
                "signal",
            ),
            (
                PortType::PetriNet(PortCausality::C),
                "petri-net-c",
                "petri_net",
            ),
            (
                PortType::PetriNet(PortCausality::Q),
                "petri-net-q",
                "petri_net",
            ),
            (
                PortType::PetriNetMulti(PortCausality::C),
                "petri-net-c-multi",
                "petri_net",
            ),
            (
                PortType::PetriNetMulti(PortCausality::Q),
                "petri-net-q-multi",
                "petri_net",
            ),
        ] {
            for (width, height) in [(100, 50), (0, 0), (0, u16::MAX), (u16::MAX, 0)] {
                for (x, y) in [(0, 0), (width, height), (width, 0), (0, height)] {
                    let port = Port::new(
                        port_key!("temperature_out1").into(),
                        "Temperature".into(),
                        port_type,
                        PortGuiMetadata::new(PortLocation::new(x, y)),
                        false,
                    );
                    let dimensions = Dimension::new(width, height);
                    let value = serde_json::to_value(PortWriter::new(&port, dimensions)).unwrap();
                    assert_eq!(
                        value,
                        json!({
                            "id": "temperature_out1", "display_name": "Temperature", "required": false, "type": name, "kind": kind,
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
    fn all_supported_port_types_round_trip() {
        use hrafnix_domain::port::PortCausality;
        let mut port_types = vec![
            PortType::PetriNet(PortCausality::C),
            PortType::PetriNet(PortCausality::Q),
            PortType::PetriNetMulti(PortCausality::C),
            PortType::PetriNetMulti(PortCausality::Q),
        ];
        for kind in [
            SignalKind::Scalar,
            SignalKind::NDimensional,
            SignalKind::TwoDimensional,
            SignalKind::ThreeDimensional,
        ] {
            port_types.extend([
                PortType::Input(kind),
                PortType::Output(kind),
                PortType::BidirectionalSignal(kind),
                PortType::InputMulti(kind),
            ]);
        }
        for kind in [
            PowerKind::Hydraulic,
            PowerKind::HydraulicTemperature,
            PowerKind::Pneumatic,
            PowerKind::TranslationalMechanical,
            PowerKind::RotationalMechanical,
            PowerKind::Electric,
            PowerKind::PlanarMechanical,
        ] {
            port_types.extend([
                PortType::Power(kind, PortCausality::C),
                PortType::Power(kind, PortCausality::Q),
                PortType::PowerMulti(kind, PortCausality::C),
                PortType::PowerMulti(kind, PortCausality::Q),
                PortType::PowerRead(kind),
            ]);
        }
        assert_eq!(port_types.len(), 55);
        for port_type in port_types {
            let port = Port::new(
                port_key!("node").into(),
                "Node".into(),
                port_type,
                PortGuiMetadata::new(PortLocation::new(0, 25)),
                false,
            );
            let dimensions = Dimension::new(100, 50);
            let value = serde_json::to_value(PortWriter::new(&port, dimensions)).unwrap();
            assert_eq!(value["type"], port_type.as_str());
            let reader: RootObject<PortReaderV1> = serde_json::from_value(value).unwrap();
            assert_eq!(
                convert_ports(vec![reader.document], dimensions).unwrap(),
                [port]
            );
        }
    }

    #[test]
    fn unknown_ports_cannot_be_serialized() {
        let port = Port::new(
            port_key!("unresolved").into(),
            "Unresolved".into(),
            PortType::Unknown,
            PortGuiMetadata::new(PortLocation::new(0, 0)),
            false,
        );
        for error in [
            serde_json::to_value(PortWriter::new(&port, Dimension::new(100, 50))).unwrap_err(),
            serde_json::to_value(PortTypeWriter::from(PortType::Unknown)).unwrap_err(),
            serde_json::to_value(PortDomainWriter::from(PortType::Unknown)).unwrap_err(),
        ] {
            assert_eq!(error.to_string(), "unknown ports cannot be serialized");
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
                    "Temperature".into(),
                    PortType::Output(SignalKind::Scalar),
                    PortGuiMetadata::new(PortLocation::new(x, y)),
                    false,
                );
                let original = port.clone();
                let value =
                    serde_json::to_value(PortWriter::new(&port, Dimension::new(width, height)))
                        .unwrap();
                assert_eq!(
                    value,
                    json!({
                        "id": "temperature", "display_name": "Temperature", "required": false, "type": "output", "kind": "signal",
                        "gui_metadata": {"location": {"x": x.min(width), "y": y.min(height)}},
                    })
                );
                assert_eq!(port, original);
            }
        }
    }
}
