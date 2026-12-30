use crate::common::serialize::serialize_shareable_string;
use crate::data::monte_carlo::{MonteCarloFile, ParameterDistribution};
use crate::data::parameter_override::{ParameterOverrideValue, serialize_parameter_overrides};
use hrafnix_keys::ParameterKey;
use hrafnix_shareable_string::ShareableString;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::BTreeMap;

/// Serialized representation of one [`ParameterOverrideValue`] inside a `choice` distribution.
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum ChoiceValueWriter<'a> {
    /// Boolean scalar.
    Boolean(bool),
    /// Integer scalar.
    Integer(i64),
    /// Float scalar.
    Number(f64),
    /// Number with units table.
    NumberWithUnits {
        /// Numeric value.
        value: f64,
        /// Unit symbol/key.
        unit: &'a str,
    },
    /// String scalar.
    String(&'a str),
    /// 2D numeric array.
    Table(&'a [Vec<f64>]),
    /// 2D numeric array with units.
    TableWithUnits {
        /// Rows.
        values: &'a [Vec<f64>],
        /// Column units.
        units: &'a [String],
    },
    /// Map of named entries to field values.
    Map(BTreeMap<&'a str, BTreeMap<&'a str, ChoiceValueWriter<'a>>>),
}

impl<'a> From<&'a ParameterOverrideValue> for ChoiceValueWriter<'a> {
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
                                    (field_key.as_str(), ChoiceValueWriter::from(field_val))
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            ),
        }
    }
}

/// Serialized representation of [`ParameterDistribution`].
#[derive(Debug, Serialize)]
#[serde(tag = "dist", rename_all = "kebab-case")]
enum DistributionWriter<'a> {
    /// Uniform distribution.
    Uniform {
        /// Lower bound.
        min: f64,
        /// Upper bound.
        max: f64,
        /// Optional unit.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<&'a str>,
    },
    /// Normal distribution.
    Normal {
        /// Mean.
        mean: f64,
        /// Standard deviation.
        std: f64,
        /// Optional unit.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<&'a str>,
    },
    /// Log-normal distribution.
    #[serde(rename = "lognormal")]
    LogNormal {
        /// Underlying normal mean.
        mu: f64,
        /// Underlying normal std.
        sigma: f64,
        /// Optional unit.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<&'a str>,
    },
    /// Triangular distribution.
    Triangular {
        /// Lower bound.
        min: f64,
        /// Mode.
        mode: f64,
        /// Upper bound.
        max: f64,
        /// Optional unit.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<&'a str>,
    },
    /// Choice distribution.
    Choice {
        /// Candidate values.
        values: Vec<ChoiceValueWriter<'a>>,
        /// Optional weights.
        #[serde(skip_serializing_if = "Option::is_none")]
        weights: Option<&'a [f64]>,
    },
}

impl<'a> From<&'a ParameterDistribution> for DistributionWriter<'a> {
    fn from(dist: &'a ParameterDistribution) -> Self {
        match dist {
            ParameterDistribution::Uniform { min, max, unit } => Self::Uniform {
                min: *min,
                max: *max,
                unit: unit.as_deref(),
            },
            ParameterDistribution::Normal { mean, std, unit } => Self::Normal {
                mean: *mean,
                std: *std,
                unit: unit.as_deref(),
            },
            ParameterDistribution::LogNormal { mu, sigma, unit } => Self::LogNormal {
                mu: *mu,
                sigma: *sigma,
                unit: unit.as_deref(),
            },
            ParameterDistribution::Triangular {
                min,
                mode,
                max,
                unit,
            } => Self::Triangular {
                min: *min,
                mode: *mode,
                max: *max,
                unit: unit.as_deref(),
            },
            ParameterDistribution::Choice { values, weights } => Self::Choice {
                values: values.iter().map(ChoiceValueWriter::from).collect(),
                weights: weights.as_deref(),
            },
        }
    }
}

/// Current TOML envelope for a project Monte Carlo specification.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct MonteCarloWriter<'a> {
    /// Version tag identifying the serialized schema.
    #[serde(serialize_with = "serialize_shareable_string")]
    file_version: ShareableString,
    /// Target model filename under `models/`.
    model: &'a str,
    /// Number of samples.
    samples: u32,
    /// Deterministic PRNG seed.
    seed: u64,
    /// Sampling strategy.
    method: &'a str,
    /// Optional signal filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    signals: Option<&'a [String]>,
    /// Optional fixed model parameter overrides.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_parameter_overrides"
    )]
    parameters: &'a BTreeMap<ParameterKey, ParameterOverrideValue>,
    /// Sampled parameter distributions.
    #[serde(serialize_with = "serialize_distributions")]
    distributions: &'a BTreeMap<ParameterKey, ParameterDistribution>,
}

impl<'a> From<&'a MonteCarloFile> for MonteCarloWriter<'a> {
    fn from(file: &'a MonteCarloFile) -> Self {
        Self {
            file_version: "1".into(),
            model: file.model(),
            samples: file.samples(),
            seed: file.seed(),
            method: file.method().as_str(),
            signals: file.signals(),
            parameters: file.parameters(),
            distributions: file.distributions(),
        }
    }
}

/// Serializes parameter distributions in key order.
fn serialize_distributions<S: Serializer>(
    distributions: &BTreeMap<ParameterKey, ParameterDistribution>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(distributions.len()))?;
    for (key, dist) in distributions {
        map.serialize_entry(key.as_str(), &DistributionWriter::from(dist))?;
    }
    map.end()
}
