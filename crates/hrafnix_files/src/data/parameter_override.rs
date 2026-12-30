//! Shared sparse model-parameter override values for TOML-based project specs (`tests/`, `batch/`).

use hrafnix_keys::ParameterKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::BTreeMap;

/// A sparse model-parameter override value parsed from a TOML specification file.
///
/// Values are validated against the target model's `parameter_definition` when
/// constructing a simulation model or running `hrafnix check`.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterOverrideValue {
    /// Boolean value.
    Boolean(bool),
    /// Signed 64-bit integer value.
    Integer(i64),
    /// Finite floating-point value (unitless or in default/preferred units).
    Number(f64),
    /// Finite floating-point value paired with a canonical unit identifier
    /// (e.g. `{ value = 280.0, unit = "u_pressure_bar" }`).
    NumberWithUnits {
        /// Numeric magnitude in the specified unit.
        value: f64,
        /// Canonical unit identifier (e.g. `"u_pressure_bar"`).
        unit: String,
    },
    /// String value (used for string, choice, file, folder, or unit parameters).
    String(String),
    /// 2D numeric table.
    Table(Vec<Vec<f64>>),
    /// 2D numeric table paired with per-column canonical unit identifiers.
    TableWithUnits {
        /// Rows of numeric values.
        values: Vec<Vec<f64>>,
        /// Per-column canonical unit identifiers (e.g. `"u_length_meter"`).
        units: Vec<String>,
    },
    /// Map parameter entries keyed by entry name, each mapping field names to override values.
    Map(BTreeMap<String, BTreeMap<String, ParameterOverrideValue>>),
}

/// Serialized representation of [`ParameterOverrideValue`].
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum ParameterOverrideValueWriter<'a> {
    /// Boolean scalar.
    Boolean(bool),
    /// Integer scalar.
    Integer(i64),
    /// Floating-point scalar.
    Number(f64),
    /// Value with unit table.
    NumberWithUnits {
        /// Numeric value.
        value: f64,
        /// Canonical unit identifier.
        unit: &'a str,
    },
    /// String scalar.
    String(&'a str),
    /// 2D numeric array.
    Table(&'a [Vec<f64>]),
    /// 2D numeric array with units.
    TableWithUnits {
        /// Rows of numeric values.
        values: &'a [Vec<f64>],
        /// Per-column canonical unit identifiers.
        units: &'a [String],
    },
    /// Map of named entries to field values.
    Map(BTreeMap<&'a str, BTreeMap<&'a str, ParameterOverrideValueWriter<'a>>>),
}

impl<'a> From<&'a ParameterOverrideValue> for ParameterOverrideValueWriter<'a> {
    fn from(value: &'a ParameterOverrideValue) -> Self {
        match value {
            ParameterOverrideValue::Boolean(b) => Self::Boolean(*b),
            ParameterOverrideValue::Integer(i) => Self::Integer(*i),
            ParameterOverrideValue::Number(n) => Self::Number(*n),
            ParameterOverrideValue::NumberWithUnits { value, unit } => Self::NumberWithUnits {
                value: *value,
                unit: unit.as_str(),
            },
            ParameterOverrideValue::String(s) => Self::String(s.as_str()),
            ParameterOverrideValue::Table(rows) => Self::Table(rows.as_slice()),
            ParameterOverrideValue::TableWithUnits { values, units } => Self::TableWithUnits {
                values: values.as_slice(),
                units: units.as_slice(),
            },
            ParameterOverrideValue::Map(entries) => Self::Map(
                entries
                    .iter()
                    .map(|(entry_key, fields)| {
                        (
                            entry_key.as_str(),
                            fields
                                .iter()
                                .map(|(field_key, field_val)| {
                                    (
                                        field_key.as_str(),
                                        ParameterOverrideValueWriter::from(field_val),
                                    )
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            ),
        }
    }
}

/// Serializes a model parameter override map in key order.
///
/// # Errors
///
/// Returns any serialization error produced by `serializer`.
#[allow(dead_code)]
pub(crate) fn serialize_parameter_overrides<S: Serializer>(
    parameters: &BTreeMap<ParameterKey, ParameterOverrideValue>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(parameters.len()))?;
    for (key, value) in parameters {
        map.serialize_entry(key.as_str(), &ParameterOverrideValueWriter::from(value))?;
    }
    map.end()
}

/// Converts raw TOML parameter override entries into validated `ParameterKey`s and values.
///
/// # Errors
///
/// Returns a localized error if any key is invalid or any value has an unsupported shape.
#[allow(dead_code)]
pub(crate) fn parse_parameter_override_map(
    raw: BTreeMap<String, toml::Value>,
) -> Result<BTreeMap<ParameterKey, ParameterOverrideValue>, Message> {
    let mut parsed = BTreeMap::new();
    for (key, value) in raw {
        let param_key = ParameterKey::new(key.as_str().into())?;
        let param_val = parameter_override_from_toml(&key, value)?;
        parsed.insert(param_key, param_val);
    }
    Ok(parsed)
}

/// Converts a raw [`toml::Value`] into a [`ParameterOverrideValue`].
pub(crate) fn parameter_override_from_toml(
    key: &str,
    value: toml::Value,
) -> Result<ParameterOverrideValue, Message> {
    match value {
        toml::Value::Boolean(b) => Ok(ParameterOverrideValue::Boolean(b)),
        toml::Value::Integer(i) => Ok(ParameterOverrideValue::Integer(i)),
        toml::Value::Float(f) => {
            if !f.is_finite() {
                return Err(invalid_parameter_value_error(key));
            }
            Ok(ParameterOverrideValue::Number(f))
        }
        toml::Value::String(s) => Ok(ParameterOverrideValue::String(s)),
        toml::Value::Array(rows) => {
            let mut table = Vec::with_capacity(rows.len());
            for row in rows {
                table.push(parse_numeric_row(key, row)?);
            }
            Ok(ParameterOverrideValue::Table(table))
        }
        toml::Value::Table(mut map) => {
            if map.len() == 2
                && map
                    .get("value")
                    .is_some_and(|v| matches!(v, toml::Value::Float(_) | toml::Value::Integer(_)))
                && map
                    .get("unit")
                    .is_some_and(|v| matches!(v, toml::Value::String(_)))
            {
                let raw_val = map
                    .remove("value")
                    .ok_or_else(|| invalid_parameter_value_error(key))?;
                let raw_unit = map
                    .remove("unit")
                    .ok_or_else(|| invalid_parameter_value_error(key))?;
                let num = toml_to_finite_f64(key, &raw_val)?;
                let toml::Value::String(unit) = raw_unit else {
                    return Err(invalid_parameter_value_error(key));
                };
                if unit.trim().is_empty() {
                    return Err(invalid_parameter_value_error(key));
                }
                Ok(ParameterOverrideValue::NumberWithUnits { value: num, unit })
            } else if map.len() == 2
                && map
                    .get("values")
                    .is_some_and(|v| matches!(v, toml::Value::Array(_)))
                && map
                    .get("units")
                    .is_some_and(|v| matches!(v, toml::Value::Array(_)))
            {
                let raw_vals = map
                    .remove("values")
                    .ok_or_else(|| invalid_parameter_value_error(key))?;
                let raw_units = map
                    .remove("units")
                    .ok_or_else(|| invalid_parameter_value_error(key))?;
                let toml::Value::Array(rows) = raw_vals else {
                    return Err(invalid_parameter_value_error(key));
                };
                let toml::Value::Array(unit_items) = raw_units else {
                    return Err(invalid_parameter_value_error(key));
                };
                let mut values = Vec::with_capacity(rows.len());
                for row in rows {
                    values.push(parse_numeric_row(key, row)?);
                }
                let mut units = Vec::with_capacity(unit_items.len());
                for item in unit_items {
                    let toml::Value::String(u) = item else {
                        return Err(invalid_parameter_value_error(key));
                    };
                    if u.trim().is_empty() {
                        return Err(invalid_parameter_value_error(key));
                    }
                    units.push(u);
                }
                Ok(ParameterOverrideValue::TableWithUnits { values, units })
            } else {
                let mut entries = BTreeMap::new();
                for (entry_key, entry_val) in map {
                    let toml::Value::Table(entry_table) = entry_val else {
                        return Err(invalid_parameter_value_error(key));
                    };
                    let mut fields = BTreeMap::new();
                    for (field_key, field_val) in entry_table {
                        let parsed = parameter_override_from_toml(&field_key, field_val)?;
                        if matches!(parsed, ParameterOverrideValue::Map(_)) {
                            return Err(invalid_parameter_value_error(key));
                        }
                        fields.insert(field_key, parsed);
                    }
                    entries.insert(entry_key, fields);
                }
                Ok(ParameterOverrideValue::Map(entries))
            }
        }
        toml::Value::Datetime(_) => Err(invalid_parameter_value_error(key)),
    }
}

/// Converts a TOML integer or float to a finite `f64`.
#[allow(clippy::cast_precision_loss, clippy::as_conversions)]
fn toml_to_finite_f64(key: &str, value: &toml::Value) -> Result<f64, Message> {
    let f = match *value {
        toml::Value::Float(v) => v,
        toml::Value::Integer(v) => v as f64,
        toml::Value::String(_)
        | toml::Value::Boolean(_)
        | toml::Value::Datetime(_)
        | toml::Value::Array(_)
        | toml::Value::Table(_) => return Err(invalid_parameter_value_error(key)),
    };
    if !f.is_finite() {
        return Err(invalid_parameter_value_error(key));
    }
    Ok(f)
}

/// Parses one row of a 2D numeric TOML array.
fn parse_numeric_row(key: &str, row: toml::Value) -> Result<Vec<f64>, Message> {
    let toml::Value::Array(items) = row else {
        return Err(invalid_parameter_value_error(key));
    };
    let mut parsed = Vec::with_capacity(items.len());
    for item in items {
        parsed.push(toml_to_finite_f64(key, &item)?);
    }
    Ok(parsed)
}

/// Validates every parameter override in `parameters` so serialized TOML files remain readable
/// by [`parse_parameter_override_map`] (finite floats, non-empty units, and no nested maps).
pub(crate) fn validate_parameter_overrides(
    parameters: &BTreeMap<ParameterKey, ParameterOverrideValue>,
    diagnostics: &mut MessageCollector,
) {
    for (key, value) in parameters {
        if let Err(err) = validate_parameter_override_value(key.as_str(), value) {
            diagnostics.push(err);
        }
    }
}

/// Validates a single [`ParameterOverrideValue`] against the invariants enforced on read.
fn validate_parameter_override_value(
    key: &str,
    value: &ParameterOverrideValue,
) -> Result<(), Message> {
    match value {
        ParameterOverrideValue::Boolean(_)
        | ParameterOverrideValue::Integer(_)
        | ParameterOverrideValue::String(_) => Ok(()),
        ParameterOverrideValue::Number(f) => {
            if f.is_finite() {
                Ok(())
            } else {
                Err(invalid_parameter_value_error(key))
            }
        }
        ParameterOverrideValue::NumberWithUnits { value, unit } => {
            if value.is_finite() && !unit.trim().is_empty() {
                Ok(())
            } else {
                Err(invalid_parameter_value_error(key))
            }
        }
        ParameterOverrideValue::Table(rows) => {
            if rows.iter().flatten().all(|v| v.is_finite()) {
                Ok(())
            } else {
                Err(invalid_parameter_value_error(key))
            }
        }
        ParameterOverrideValue::TableWithUnits { values, units } => {
            if values.iter().flatten().all(|v| v.is_finite())
                && units.iter().all(|u| !u.trim().is_empty())
            {
                Ok(())
            } else {
                Err(invalid_parameter_value_error(key))
            }
        }
        ParameterOverrideValue::Map(entries) => {
            for fields in entries.values() {
                for (field_key, field_val) in fields {
                    if matches!(field_val, ParameterOverrideValue::Map(_)) {
                        return Err(invalid_parameter_value_error(key));
                    }
                    validate_parameter_override_value(field_key, field_val)?;
                }
            }
            Ok(())
        }
    }
}

/// Builds a localized error for an unsupported or malformed parameter override value.
fn invalid_parameter_value_error(key: &str) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_parameter_override_invalid_value",
    )
    .with_param("key", key)
    .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_map_overrides_and_rejects_nested_maps() {
        let toml: BTreeMap<String, toml::Value> = toml::from_str(
            r#"
[p_map.entry_a]
gain = 2.5
pressure = { value = 100.0, unit = "u_pressure_bar" }
"#,
        )
        .unwrap();
        let parsed = parse_parameter_override_map(toml).unwrap();
        let Some(ParameterOverrideValue::Map(entries)) = parsed.get("p_map") else {
            panic!("expected Map override");
        };
        assert_eq!(
            entries["entry_a"]["gain"],
            ParameterOverrideValue::Number(2.5)
        );
        assert_eq!(
            entries["entry_a"]["pressure"],
            ParameterOverrideValue::NumberWithUnits {
                value: 100.0,
                unit: "u_pressure_bar".to_owned(),
            }
        );

        let nested: BTreeMap<String, toml::Value> = toml::from_str(
            r"
[p_map.entry_a.sub]
gain = 1.0
",
        )
        .unwrap();
        assert!(parse_parameter_override_map(nested).is_err());
    }
}
