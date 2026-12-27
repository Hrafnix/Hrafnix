use crate::common::deserialize::{deserialize_object, deserialize_unit_variant};
use crate::common::validate::invalid_port_kind_error;
use crate::data::port::Port;
use hrafnix_domain::constant::PortGuiMetadata;
use hrafnix_domain::constant::dimension::Dimension;
use hrafnix_domain::constant::port_location::PortLocation;
use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
use hrafnix_keys::PortKey;
use hrafnix_message::message::Message;
use serde::Deserialize;

/// The version 1 JSON representation of a functional component port.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PortReaderV1 {
    /// Plain-string port identifier, validated during conversion.
    id: String,
    /// Saved display name, retained without identifier validation.
    display_name: String,
    /// The role of the connection, represented by a plain string.
    #[serde(rename = "type", deserialize_with = "deserialize_unit_variant")]
    port_type: PortTypeReaderV1,
    /// The node domain, represented by a plain string.
    #[serde(deserialize_with = "deserialize_unit_variant")]
    kind: PortDomainReaderV1,
    /// Whether this port requires a connection.
    required: bool,
    /// Drawing metadata for the port.
    #[serde(deserialize_with = "deserialize_object")]
    gui_metadata: PortGuiMetadataReaderV1,
}

impl PortReaderV1 {
    /// Converts a port, capping its icon-local location to the component dimensions.
    fn try_into_port(self, dimensions: Dimension) -> Result<Port, Message> {
        let location = self.gui_metadata.location;
        Ok(Port::new(
            PortKey::new(self.id.into())?,
            self.display_name.into(),
            self.port_type.try_into_port_type(self.kind)?,
            PortGuiMetadata::new(PortLocation::new(
                location.x.min(dimensions.width()),
                location.y.min(dimensions.height()),
            )),
            self.required,
        ))
    }
}

/// Converts ports in file order and caps their locations to the component dimensions.
pub(crate) fn convert_ports(
    ports: Vec<PortReaderV1>,
    dimensions: Dimension,
) -> Result<Vec<Port>, Message> {
    ports
        .into_iter()
        .map(|port| port.try_into_port(dimensions))
        .collect()
}

/// The version 1 JSON representation of per-port drawing metadata.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PortGuiMetadataReaderV1 {
    /// Nonnegative icon-local drawing coordinates.
    #[serde(deserialize_with = "deserialize_object")]
    location: PortLocationReaderV1,
}

/// The version 1 names for connection roles.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PortTypeReaderV1 {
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
    /// A temporary placeholder retained for semantic validation.
    Unknown,
}

impl PortTypeReaderV1 {
    /// Combines a role with its domain, rejecting unsupported pairs.
    fn try_into_port_type(self, kind: PortDomainReaderV1) -> Result<PortType, Message> {
        use hrafnix_domain::port::PortCausality;
        let domain = kind.as_str();
        let port_type = match self {
            Self::Input => SignalKind::from_id(domain).map(PortType::Input),
            Self::Output => SignalKind::from_id(domain).map(PortType::Output),
            Self::PowerC => {
                PowerKind::from_id(domain).map(|k| PortType::Power(k, PortCausality::C))
            }
            Self::PowerQ => {
                PowerKind::from_id(domain).map(|k| PortType::Power(k, PortCausality::Q))
            }
            Self::BidirectionalSignal => {
                SignalKind::from_id(domain).map(PortType::BidirectionalSignal)
            }
            Self::PowerCMulti => {
                PowerKind::from_id(domain).map(|k| PortType::PowerMulti(k, PortCausality::C))
            }
            Self::PowerQMulti => {
                PowerKind::from_id(domain).map(|k| PortType::PowerMulti(k, PortCausality::Q))
            }
            Self::PowerRead => PowerKind::from_id(domain).map(PortType::PowerRead),
            Self::InputMulti => SignalKind::from_id(domain).map(PortType::InputMulti),
            Self::PetriNetC => {
                (domain == "petri_net").then_some(PortType::PetriNet(PortCausality::C))
            }
            Self::PetriNetQ => {
                (domain == "petri_net").then_some(PortType::PetriNet(PortCausality::Q))
            }
            Self::PetriNetCMulti => {
                (domain == "petri_net").then_some(PortType::PetriNetMulti(PortCausality::C))
            }
            Self::PetriNetQMulti => {
                (domain == "petri_net").then_some(PortType::PetriNetMulti(PortCausality::Q))
            }
            Self::Unknown => (domain == "unknown").then_some(PortType::Unknown),
        };
        port_type.ok_or_else(|| invalid_port_kind_error(self.as_str(), domain))
    }

    /// Returns the version 1 name of this connection role.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
            Self::PowerC => "power-c",
            Self::PowerQ => "power-q",
            Self::BidirectionalSignal => "bidirectional-signal",
            Self::PowerCMulti => "power-c-multi",
            Self::PowerQMulti => "power-q-multi",
            Self::PowerRead => "power-read",
            Self::InputMulti => "input-multi",
            Self::PetriNetC => "petri-net-c",
            Self::PetriNetQ => "petri-net-q",
            Self::PetriNetCMulti => "petri-net-c-multi",
            Self::PetriNetQMulti => "petri-net-q-multi",
            Self::Unknown => "unknown",
        }
    }
}

/// The version 1 names for node domains.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PortDomainReaderV1 {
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
    /// The absent domain of a temporary unknown port.
    Unknown,
}

impl PortDomainReaderV1 {
    /// Returns the version 1 name of this node domain.
    const fn as_str(self) -> &'static str {
        match self {
            Self::Signal => "signal",
            Self::SignalNd => "signal_nd",
            Self::Signal2D => "signal_2d",
            Self::Signal3D => "signal_3d",
            Self::Hydraulic => "hydraulic",
            Self::HydraulicTemperature => "hydraulic_temperature",
            Self::Pneumatic => "pneumatic",
            Self::TranslationalMechanical => "translational_mechanical",
            Self::RotationalMechanical => "rotational_mechanical",
            Self::Electric => "electric",
            Self::PlanarMechanical => "planar_mechanical",
            Self::PetriNet => "petri_net",
            Self::Unknown => "unknown",
        }
    }
}

/// The version 1 JSON representation of an icon-local location.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PortLocationReaderV1 {
    /// Horizontal drawing coordinate.
    x: u16,
    /// Vertical drawing coordinate.
    y: u16,
}

#[cfg(test)]
mod tests {
    use super::{PortReaderV1, convert_ports};
    use crate::common::deserialize::RootObject;
    use crate::common::test_support::ReadError;
    use crate::data::port::Port;
    use hrafnix_domain::constant::PortGuiMetadata;
    use hrafnix_domain::constant::dimension::Dimension;
    use hrafnix_domain::constant::port_location::PortLocation;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use serde_json::{Value, json};

    /// Creates a functional signal output with icon-local drawing metadata.
    fn port_json() -> Value {
        json!({
            "id": "temperature",
            "display_name": "Temperature",
            "required": false,
            "type": "output",
            "kind": "signal",
            "gui_metadata": {"location": {"x": 100, "y": 25}},
        })
    }

    /// Reads a standalone port with fixed component dimensions.
    fn read(value: &Value) -> Result<Port, ReadError> {
        let text = serde_json::to_string(value).unwrap();
        let reader: RootObject<PortReaderV1> =
            serde_json::from_str(&text).map_err(ReadError::Json)?;
        reader
            .document
            .try_into_port(Dimension::new(100, 50))
            .map_err(ReadError::Conversion)
    }

    /// Checks that reading fails with a positioned JSON data error.
    fn assert_data_error(value: &Value) {
        let error = read(value).unwrap_err().json();
        assert!(error.is_data(), "{value}: {error}");
        assert!(error.line() > 0, "{value}: {error}");
        assert!(error.column() > 0, "{value}: {error}");
    }

    #[test]
    fn conversion_preserves_type_and_drawing_metadata() {
        assert_eq!(
            read(&port_json()).unwrap(),
            Port::new(
                port_key!("temperature").into(),
                "Temperature".into(),
                PortType::Output(SignalKind::Scalar),
                PortGuiMetadata::new(PortLocation::new(100, 25)),
                false,
            ),
        );
    }

    #[test]
    fn port_ids_are_validated_port_keys() {
        for id in ["a", "temperature", "temperature_out1", "sensor2"] {
            let mut value = port_json();
            value["id"] = json!(id);
            assert_eq!(read(&value).unwrap().id().as_str(), id);
        }
        for (id, diagnostic) in [
            ("", "keys_identifier_empty"),
            ("true", "keys_identifier_reserved"),
            ("false", "keys_identifier_reserved"),
            ("a_temperature", "keys_identifier_invalid_prefix"),
            ("z_temperature", "keys_identifier_invalid_prefix"),
            ("Temperature", "keys_identifier_invalid_character"),
            ("1temperature", "keys_identifier_invalid_character"),
            ("temperature-out", "keys_identifier_invalid_character"),
            ("temperature out", "keys_identifier_invalid_character"),
            ("temperature \u{3b1}", "keys_identifier_invalid_character"),
        ] {
            let mut value = port_json();
            value["id"] = json!(id);
            assert_eq!(read(&value).unwrap_err().message_key(), diagnostic, "{id}");
        }
    }

    #[test]
    fn fields_are_required_and_unknown_fields_are_rejected() {
        for (pointer, fields) in [
            (
                "",
                &[
                    "id",
                    "display_name",
                    "type",
                    "kind",
                    "required",
                    "gui_metadata",
                ][..],
            ),
            ("/gui_metadata", &["location"][..]),
            ("/gui_metadata/location", &["x", "y"][..]),
        ] {
            for field in fields {
                let mut value = port_json();
                value
                    .pointer_mut(pointer)
                    .unwrap()
                    .as_object_mut()
                    .unwrap()
                    .remove(*field);
                assert_data_error(&value);
            }
            let mut value = port_json();
            value.pointer_mut(pointer).unwrap()["extra"] = json!(1);
            assert_data_error(&value);
        }
        let mut legacy = port_json();
        legacy["location"] = legacy["gui_metadata"]["location"].take();
        assert_data_error(&legacy);
    }

    #[test]
    fn port_types_require_known_plain_strings() {
        for invalid in [
            json!("Output"),
            json!("PetriNet"),
            json!("petri_net"),
            json!("Unknown"),
            json!("system"),
            json!(""),
            json!({"output": null}),
            json!(["output"]),
            json!({}),
            json!(100),
            json!(false),
            Value::Null,
        ] {
            let mut value = port_json();
            value["type"] = invalid;
            assert!(read(&value).is_err(), "{value}");
        }
        for invalid in [Value::Null, json!(false), json!(100), json!([]), json!({})] {
            let mut value = port_json();
            value["id"] = invalid;
            let error = read(&value).unwrap_err().json();
            assert!(error.is_data());
            assert!(error.line() > 0);
            assert!(error.column() > 0);
        }
    }

    #[test]
    fn port_type_kind_matrix_accepts_only_supported_combinations() {
        let signal_roles = ["input", "output", "bidirectional-signal", "input-multi"];
        let power_roles = [
            "power-c",
            "power-q",
            "power-c-multi",
            "power-q-multi",
            "power-read",
        ];
        let petri_net_roles = [
            "petri-net-c",
            "petri-net-q",
            "petri-net-c-multi",
            "petri-net-q-multi",
        ];
        let mut accepted = 0;
        let mut rejected = 0;
        for (kind, roles) in [
            ("signal", signal_roles.as_slice()),
            ("signal_nd", signal_roles.as_slice()),
            ("signal_2d", signal_roles.as_slice()),
            ("signal_3d", signal_roles.as_slice()),
            ("hydraulic", power_roles.as_slice()),
            ("hydraulic_temperature", power_roles.as_slice()),
            ("pneumatic", power_roles.as_slice()),
            ("translational_mechanical", power_roles.as_slice()),
            ("rotational_mechanical", power_roles.as_slice()),
            ("electric", power_roles.as_slice()),
            ("planar_mechanical", power_roles.as_slice()),
            ("petri_net", petri_net_roles.as_slice()),
            ("unknown", &["unknown"][..]),
        ] {
            for role in [
                "input",
                "output",
                "power-c",
                "power-q",
                "bidirectional-signal",
                "power-c-multi",
                "power-q-multi",
                "power-read",
                "input-multi",
                "petri-net-c",
                "petri-net-q",
                "petri-net-c-multi",
                "petri-net-q-multi",
                "unknown",
            ] {
                let mut value = port_json();
                value["type"] = json!(role);
                value["kind"] = json!(kind);
                if roles.contains(&role) {
                    let port = read(&value).unwrap();
                    assert_eq!(port.port_type().as_str(), role);
                    match port.port_type() {
                        PortType::Input(domain)
                        | PortType::Output(domain)
                        | PortType::BidirectionalSignal(domain)
                        | PortType::InputMulti(domain) => assert_eq!(domain.as_str(), kind),
                        PortType::Power(domain, _)
                        | PortType::PowerMulti(domain, _)
                        | PortType::PowerRead(domain) => {
                            assert_eq!(domain.as_str(), kind);
                        }
                        PortType::PetriNet(_) | PortType::PetriNetMulti(_) => {
                            assert_eq!(kind, "petri_net");
                        }
                        PortType::Unknown => assert_eq!(kind, "unknown"),
                    }
                    accepted += 1;
                } else {
                    let error = read(&value).unwrap_err().message();
                    assert_eq!(error.level(), hrafnix_message::message::MessageLevel::Error);
                    assert_eq!(
                        error.category(),
                        hrafnix_message::message::MessageCategory::File
                    );
                    assert_eq!(
                        error.translate_data().message_key().as_str(),
                        "files_invalid_port_kind",
                        "{role}/{kind}",
                    );
                    assert_eq!(error.translate_data().message_params()["type"], role);
                    assert_eq!(error.translate_data().message_params()["kind"], kind);
                    rejected += 1;
                }
            }
        }
        assert_eq!((accepted, rejected), (56, 126));
    }

    #[test]
    fn port_kinds_require_known_plain_strings() {
        for invalid in [
            json!("Signal"),
            json!("Unknown"),
            json!("empty"),
            json!(""),
            json!("signal_input"),
            json!("signal_output"),
            json!("modelica"),
            json!({"signal": null}),
            json!(["signal"]),
            json!({}),
            json!(100),
            json!(false),
            Value::Null,
        ] {
            let mut value = port_json();
            value["kind"] = invalid;
            assert_data_error(&value);
        }
    }

    #[test]
    fn structs_require_json_objects() {
        for (pointer, positional) in [
            (
                "",
                json!(["temperature", "Temperature", "output", "signal", false, {"location": {"x": 100, "y": 25}}]),
            ),
            ("/gui_metadata", json!([{"x": 100, "y": 25}])),
            ("/gui_metadata/location", json!([100, 25])),
        ] {
            for invalid in [
                positional,
                Value::Null,
                json!(false),
                json!(100),
                json!("metadata"),
            ] {
                let mut value = port_json();
                *value.pointer_mut(pointer).unwrap() = invalid;
                let error = read(&value).unwrap_err().json();
                assert!(error.is_data(), "{value}: {error}");
                assert!(error.line() > 0);
                if !pointer.is_empty() {
                    assert!(error.column() > 0);
                }
            }
        }
    }

    #[test]
    fn locations_require_unsigned_16_bit_integers() {
        for field in ["x", "y"] {
            for invalid in [
                json!(-1),
                json!(65536),
                json!(1.5),
                json!(25.0),
                json!("25"),
                Value::Null,
                json!(true),
                json!([]),
                json!({}),
            ] {
                let mut value = port_json();
                value["gui_metadata"]["location"][field] = invalid;
                assert!(read(&value).is_err(), "{value}");
            }
        }
        for coordinate in ["1e1", "1.0"] {
            let text = format!(
                r#"{{"id":"p","display_name":"Port","required":false,"type":"input","kind":"signal","gui_metadata":{{"location":{{"x":{coordinate},"y":0}}}}}}"#,
            );
            assert!(serde_json::from_str::<RootObject<PortReaderV1>>(&text).is_err());
        }
    }

    #[test]
    fn locations_are_capped_to_component_dimensions() {
        for (width, height) in [(100, 50), (0, 0), (0, u16::MAX), (u16::MAX, 0)] {
            for (x, y) in [
                (0, 0),
                (101, 25),
                (100, 51),
                (u16::MAX, 0),
                (0, u16::MAX),
                (u16::MAX, u16::MAX),
            ] {
                let mut value = port_json();
                value["gui_metadata"]["location"] = json!({"x": x, "y": y});
                let reader: RootObject<PortReaderV1> = serde_json::from_value(value).unwrap();
                let port = reader
                    .document
                    .try_into_port(Dimension::new(width, height))
                    .unwrap();
                assert_eq!(
                    port.gui_metadata().location(),
                    PortLocation::new(x.min(width), y.min(height)),
                );
            }
        }
    }

    #[test]
    fn duplicate_fields_are_rejected() {
        for (pointer, field) in [
            ("", "id"),
            ("", "display_name"),
            ("", "required"),
            ("", "type"),
            ("", "kind"),
            ("", "gui_metadata"),
            ("/gui_metadata", "location"),
            ("/gui_metadata/location", "x"),
            ("/gui_metadata/location", "y"),
        ] {
            let value = port_json();
            let object = value.pointer(pointer).unwrap();
            let original = serde_json::to_string(object).unwrap();
            let duplicate = format!(
                "{},\"{field}\":{}}}",
                original.strip_suffix('}').unwrap(),
                object[field]
            );
            let invalid = serde_json::to_string(&value)
                .unwrap()
                .replacen(&original, &duplicate, 1);
            assert!(
                serde_json::from_str::<RootObject<PortReaderV1>>(&invalid).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn collections_preserve_order_including_duplicate_ids() {
        let parse = |value| {
            serde_json::from_value::<RootObject<PortReaderV1>>(value)
                .unwrap()
                .document
        };
        let mut second = port_json();
        second["id"] = json!("another");
        let ports = convert_ports(
            vec![parse(port_json()), parse(second)],
            Dimension::new(100, 50),
        )
        .unwrap();
        assert_eq!(
            ports
                .iter()
                .map(|port| port.id().as_str())
                .collect::<Vec<_>>(),
            ["temperature", "another"]
        );
        assert_eq!(
            convert_ports(Vec::new(), Dimension::new(0, 0)).unwrap(),
            Vec::new()
        );
        let duplicates = convert_ports(
            vec![parse(port_json()), parse(port_json())],
            Dimension::new(100, 50),
        )
        .unwrap();
        assert_eq!(
            duplicates
                .iter()
                .map(|port| port.id().as_str())
                .collect::<Vec<_>>(),
            ["temperature", "temperature"]
        );
    }
}
