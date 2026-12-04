use crate::common::deserialize::{deserialize_object, deserialize_unit_variant};
use crate::common::validate::ensure_unique_keys;
use crate::data::graphics::Dimension;
use crate::data::port::{Port, PortGuiMetadata, PortLocation};
use hrafnix_common::port::PortType;
use hrafnix_keys::PortKey;
use hrafnix_message::message::Message;
use serde::Deserialize;

/// The version 1 JSON representation of a functional component port.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PortReaderV1 {
    /// Plain-string port identifier, validated during conversion.
    id: String,
    /// The role of the connection, represented by a plain string.
    #[serde(rename = "type", deserialize_with = "deserialize_unit_variant")]
    port_type: PortTypeReaderV1,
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
            self.port_type.into(),
            PortGuiMetadata::new(PortLocation::new(
                location.x.min(dimensions.width()),
                location.y.min(dimensions.height()),
            )),
        ))
    }
}

/// Converts ports in file order, rejecting repeated identifiers and capping locations.
pub(crate) fn convert_ports(
    ports: Vec<PortReaderV1>,
    dimensions: Dimension,
) -> Result<Vec<Port>, Message> {
    let ports = ports
        .into_iter()
        .map(|port| port.try_into_port(dimensions))
        .collect::<Result<Vec<_>, _>>()?;
    ensure_unique_keys(ports.iter().map(Port::id), "files_duplicate_port_id")?;
    Ok(ports)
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
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PortTypeReaderV1 {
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

impl From<PortTypeReaderV1> for PortType {
    fn from(port_type: PortTypeReaderV1) -> Self {
        match port_type {
            PortTypeReaderV1::Input => Self::Input,
            PortTypeReaderV1::Output => Self::Output,
            PortTypeReaderV1::Power => Self::Power,
            PortTypeReaderV1::BidirectionalSignal => Self::BidirectionalSignal,
            PortTypeReaderV1::System => Self::System,
            PortTypeReaderV1::PowerMulti => Self::PowerMulti,
            PortTypeReaderV1::InputMulti => Self::InputMulti,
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
    use crate::data::graphics::Dimension;
    use crate::data::port::{Port, PortGuiMetadata, PortLocation};
    use hrafnix_common::port::PortType;
    use hrafnix_keys::port_key;
    use serde_json::{Value, json};

    /// Creates a functional signal output with icon-local drawing metadata.
    fn port_json() -> Value {
        json!({
            "id": "temperature",
            "type": "output",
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
                PortType::Output,
                PortGuiMetadata::new(PortLocation::new(100, 25)),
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
            ("", "datastore_key_empty"),
            ("true", "datastore_key_reserved"),
            ("false", "datastore_key_reserved"),
            ("a_temperature", "datastore_key_invalid_prefix"),
            ("z_temperature", "datastore_key_invalid_prefix"),
            ("Temperature", "datastore_key_invalid_character"),
            ("1temperature", "datastore_key_invalid_character"),
            ("temperature-out", "datastore_key_invalid_character"),
            ("temperature out", "datastore_key_invalid_character"),
            ("temperature \u{3b1}", "datastore_key_invalid_character"),
        ] {
            let mut value = port_json();
            value["id"] = json!(id);
            assert_eq!(read(&value).unwrap_err().message_key(), diagnostic, "{id}");
        }
    }

    #[test]
    fn fields_are_required_and_unknown_fields_are_rejected() {
        for (pointer, fields) in [
            ("", &["id", "type", "gui_metadata"][..]),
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
            json!("unknown"),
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
    fn structs_require_json_objects() {
        for (pointer, positional) in [
            (
                "",
                json!(["temperature", "output", {"location": {"x": 100, "y": 25}}]),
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
                r#"{{"id":"p","type":"input","gui_metadata":{{"location":{{"x":{coordinate},"y":0}}}}}}"#,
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
            ("", "type"),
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
    fn collections_preserve_order_and_reject_duplicate_ids() {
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
            [] as [Port; 0]
        );
        let error = convert_ports(
            vec![parse(port_json()), parse(port_json())],
            Dimension::new(100, 50),
        )
        .unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_duplicate_port_id"
        );
        assert_eq!(
            error.translate_data().message_params()["key"],
            "temperature"
        );
    }
}
