use crate::data::monte_carlo::{MonteCarloFile, ParameterDistribution, SamplingMethod};
use crate::data::parameter_override::{parameter_override_from_toml, parse_parameter_override_map};
use hrafnix_keys::ParameterKey;
use hrafnix_message::message::Message;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Sampling method tag in TOML.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum SamplingMethodReaderV1 {
    /// Independent pseudo-random draws.
    Random,
    /// Latin Hypercube Sampling.
    #[default]
    Lhs,
}

impl From<SamplingMethodReaderV1> for SamplingMethod {
    fn from(reader: SamplingMethodReaderV1) -> Self {
        match reader {
            SamplingMethodReaderV1::Random => Self::Random,
            SamplingMethodReaderV1::Lhs => Self::Lhs,
        }
    }
}

/// Tagged distribution specification in TOML.
#[derive(Debug, Deserialize)]
#[serde(tag = "dist", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum DistributionReaderV1 {
    /// Uniform distribution on `[min, max]`.
    Uniform {
        /// Lower bound.
        min: f64,
        /// Upper bound.
        max: f64,
        /// Optional unit.
        #[serde(default)]
        unit: Option<String>,
    },
    /// Normal distribution.
    Normal {
        /// Mean.
        mean: f64,
        /// Standard deviation.
        std: f64,
        /// Optional unit.
        #[serde(default)]
        unit: Option<String>,
    },
    /// Log-normal distribution.
    #[serde(rename = "lognormal")]
    LogNormal {
        /// Underlying normal mean.
        mu: f64,
        /// Underlying normal standard deviation.
        sigma: f64,
        /// Optional unit.
        #[serde(default)]
        unit: Option<String>,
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
        #[serde(default)]
        unit: Option<String>,
    },
    /// Discrete choice distribution.
    Choice {
        /// Candidate values.
        values: Vec<toml::Value>,
        /// Optional relative weights.
        #[serde(default)]
        weights: Option<Vec<f64>>,
    },
}

impl DistributionReaderV1 {
    /// Converts this raw TOML distribution into a [`ParameterDistribution`].
    fn into_distribution(self, key: &str) -> Result<ParameterDistribution, Message> {
        match self {
            Self::Uniform { min, max, unit } => {
                Ok(ParameterDistribution::Uniform { min, max, unit })
            }
            Self::Normal { mean, std, unit } => {
                Ok(ParameterDistribution::Normal { mean, std, unit })
            }
            Self::LogNormal { mu, sigma, unit } => {
                Ok(ParameterDistribution::LogNormal { mu, sigma, unit })
            }
            Self::Triangular {
                min,
                mode,
                max,
                unit,
            } => Ok(ParameterDistribution::Triangular {
                min,
                mode,
                max,
                unit,
            }),
            Self::Choice { values, weights } => {
                let parsed_values = values
                    .into_iter()
                    .map(|v| parameter_override_from_toml(key, v))
                    .collect::<Result<Vec<_>, Message>>()?;
                Ok(ParameterDistribution::Choice {
                    values: parsed_values,
                    weights,
                })
            }
        }
    }
}

/// Monte Carlo specification selected by the `file-version` tag.
#[derive(Debug, Deserialize)]
#[serde(tag = "file-version", deny_unknown_fields)]
pub(crate) enum MonteCarloReader {
    /// Version 1 Monte Carlo specification.
    #[serde(rename = "1")]
    V1 {
        /// Target model filename under `models/`.
        model: String,
        /// Number of samples to simulate.
        samples: u32,
        /// Deterministic PRNG seed.
        seed: u64,
        /// Sampling strategy (defaults to `lhs`).
        #[serde(default)]
        method: SamplingMethodReaderV1,
        /// Optional signal filter (`[]` resets to all signals).
        #[serde(default)]
        signals: Option<Vec<String>>,
        /// Optional fixed model parameter overrides.
        #[serde(default)]
        parameters: BTreeMap<String, toml::Value>,
        /// Sampled parameter distributions.
        #[serde(default)]
        distributions: BTreeMap<String, DistributionReaderV1>,
    },
}

impl TryFrom<MonteCarloReader> for MonteCarloFile {
    type Error = Message;

    fn try_from(reader: MonteCarloReader) -> Result<Self, Self::Error> {
        match reader {
            MonteCarloReader::V1 {
                model,
                samples,
                seed,
                method,
                signals,
                parameters,
                distributions,
            } => {
                let parameters = parse_parameter_override_map(parameters)?;
                let mut parsed_dists = BTreeMap::new();
                for (key, dist) in distributions {
                    let param_key = ParameterKey::new(key.as_str().into())?;
                    let parsed = dist.into_distribution(&key)?;
                    parsed_dists.insert(param_key, parsed);
                }
                Ok(Self::new(
                    model,
                    samples,
                    seed,
                    method.into(),
                    signals,
                    parameters,
                    parsed_dists,
                ))
            }
        }
    }
}
