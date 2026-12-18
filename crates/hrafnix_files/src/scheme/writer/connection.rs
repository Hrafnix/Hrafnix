use crate::common::serialize::{serialize_component_key, serialize_port_key};
use crate::data::connection::Connection;
use crate::scheme::writer::graphics::PositionWriter;
use hrafnix_domain::constant::connection_line::ConnectionLine;
use hrafnix_keys::{ComponentKey, PortKey};
use serde::Serialize;

/// The current JSON representation of a connection used when writing.
#[derive(Debug, Serialize)]
pub(crate) struct ConnectionWriter {
    /// Validated source component identifier, represented by a plain string.
    #[serde(serialize_with = "serialize_component_key")]
    source_component: ComponentKey,
    /// Validated source port identifier, represented by a plain string.
    #[serde(serialize_with = "serialize_port_key")]
    source_port: PortKey,
    /// Validated destination component identifier, represented by a plain string.
    #[serde(serialize_with = "serialize_component_key")]
    destination_component: ComponentKey,
    /// Validated destination port identifier, represented by a plain string.
    #[serde(serialize_with = "serialize_port_key")]
    destination_port: PortKey,
    /// Drawing path between the connected ports.
    line: ConnectionLineWriter,
}

impl From<&Connection> for ConnectionWriter {
    fn from(connection: &Connection) -> Self {
        Self {
            source_component: connection.source_component().clone(),
            source_port: connection.source_port().clone(),
            destination_component: connection.destination_component().clone(),
            destination_port: connection.destination_port().clone(),
            line: ConnectionLineWriter::from(connection.line()),
        }
    }
}

/// The current JSON representation of a connection's drawing path.
#[derive(Debug, Serialize)]
struct ConnectionLineWriter {
    /// Ordered midpoints in drawing coordinates.
    midpoints: Vec<PositionWriter>,
}

impl From<&ConnectionLine> for ConnectionLineWriter {
    fn from(line: &ConnectionLine) -> Self {
        Self {
            midpoints: line.midpoints().iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectionWriter;
    use crate::common::deserialize::RootObject;
    use crate::data::connection::Connection;
    use crate::scheme::reader::v1::connection::ConnectionReaderV1;
    use hrafnix_domain::constant::connection_line::ConnectionLine;
    use hrafnix_domain::constant::position::Position;
    use hrafnix_keys::{component_key, port_key};
    use serde_json::json;

    #[test]
    fn connections_match_the_reader_schema_without_style() {
        for midpoints in [
            vec![],
            vec![Position::new(210, 25)],
            vec![
                Position::new(i32::MIN, i32::MAX),
                Position::new(-10, 0),
                Position::new(i32::MAX, i32::MIN),
            ],
        ] {
            let connection = Connection::new(
                component_key!("simulation_clock").into(),
                port_key!("time").into(),
                component_key!("heater").into(),
                port_key!("temperature_input").into(),
                ConnectionLine::new(midpoints),
            );
            let original = connection.clone();
            let written = serde_json::to_value(ConnectionWriter::from(&connection)).unwrap();
            assert_eq!(
                written,
                json!({
                    "source_component": "simulation_clock",
                    "source_port": "time",
                    "destination_component": "heater",
                    "destination_port": "temperature_input",
                    "line": {
                        "midpoints": connection.line().midpoints().iter()
                            .map(|point| json!({"x": point.x(), "y": point.y()}))
                            .collect::<Vec<_>>(),
                    },
                }),
            );
            let reader: RootObject<ConnectionReaderV1> =
                serde_json::from_str(&written.to_string()).unwrap();
            assert_eq!(Connection::try_from(reader.document).unwrap(), connection);
            assert_eq!(connection, original);
        }
    }
}
