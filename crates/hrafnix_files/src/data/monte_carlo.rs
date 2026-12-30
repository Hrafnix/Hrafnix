//! In-memory representation of a project Monte Carlo specification (`monte_carlo/<name>.toml`).

use crate::common::file::{MODEL_EXTENSION, ensure_file_name};
use crate::data::parameter_override::ParameterOverrideValue;
use camino::Utf8Path;
use hrafnix_keys::ParameterKey;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::collections::{BTreeMap, BTreeSet};

/// Sampling strategy for Monte Carlo runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SamplingMethod {
    /// Independent pseudo-random draws per sample.
    Random,
    /// Latin Hypercube Sampling (stratified per dimension, shuffled across samples).
    #[default]
    Lhs,
}

impl SamplingMethod {
    /// Returns the canonical TOML/JSON string name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Lhs => "lhs",
        }
    }
}

/// Probability distribution for one model parameter in a Monte Carlo study.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterDistribution {
    /// Continuous uniform distribution on `[min, max]`.
    Uniform {
        /// Lower bound.
        min: f64,
        /// Upper bound (must be strictly greater than `min`).
        max: f64,
        /// Optional unit symbol/key for `NumberWithUnits` parameters.
        unit: Option<String>,
    },
    /// Normal (Gaussian) distribution with `mean` and `std > 0`.
    Normal {
        /// Distribution mean.
        mean: f64,
        /// Standard deviation (must be `> 0`).
        std: f64,
        /// Optional unit symbol/key for `NumberWithUnits` parameters.
        unit: Option<String>,
    },
    /// Log-normal distribution `exp(N(mu, sigma^2))` with `sigma > 0`.
    LogNormal {
        /// Underlying normal mean `mu`.
        mu: f64,
        /// Underlying normal standard deviation `sigma` (must be `> 0`).
        sigma: f64,
        /// Optional unit symbol/key for `NumberWithUnits` parameters.
        unit: Option<String>,
    },
    /// Triangular distribution on `[min, max]` with peak `mode`.
    Triangular {
        /// Lower bound.
        min: f64,
        /// Peak (mode), `min <= mode <= max`.
        mode: f64,
        /// Upper bound (`min < max`).
        max: f64,
        /// Optional unit symbol/key for `NumberWithUnits` parameters.
        unit: Option<String>,
    },
    /// Discrete choice distribution over explicit parameter values with optional non-negative weights.
    Choice {
        /// Candidate parameter override values (must be non-empty).
        values: Vec<ParameterOverrideValue>,
        /// Optional relative weights (must match `values.len()`, all finite `>= 0`, sum `> 0`).
        weights: Option<Vec<f64>>,
    },
}

impl ParameterDistribution {
    /// Validates mathematical domain invariants of this distribution.
    #[allow(clippy::float_arithmetic)]
    fn validate_into(&self, key: &str, diagnostics: &mut MessageCollector) {
        let valid = match self {
            Self::Uniform { min, max, unit } => {
                min.is_finite() && max.is_finite() && min < max && valid_opt_unit(unit.as_deref())
            }
            Self::Normal { mean, std, unit } => {
                mean.is_finite() && std.is_finite() && *std > 0.0 && valid_opt_unit(unit.as_deref())
            }
            Self::LogNormal { mu, sigma, unit } => {
                mu.is_finite()
                    && sigma.is_finite()
                    && *sigma > 0.0
                    && valid_opt_unit(unit.as_deref())
            }
            Self::Triangular {
                min,
                mode,
                max,
                unit,
            } => {
                min.is_finite()
                    && mode.is_finite()
                    && max.is_finite()
                    && min < max
                    && min <= mode
                    && mode <= max
                    && valid_opt_unit(unit.as_deref())
            }
            Self::Choice { values, weights } => {
                if values.is_empty() {
                    false
                } else if let Some(w) = weights {
                    w.len() == values.len()
                        && w.iter().all(|v| v.is_finite() && *v >= 0.0)
                        && w.iter().copied().sum::<f64>() > 0.0
                } else {
                    true
                }
            }
        };
        if !valid {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_mc_invalid_distribution",
                )
                .with_param("key", key)
                .build(),
            );
        }
    }
}

/// Returns true if an optional unit string is either `None` or non-blank.
fn valid_opt_unit(unit: Option<&str>) -> bool {
    unit.is_none_or(|u| !u.trim().is_empty())
}

/// Validated in-memory representation of a `monte_carlo/<name>.toml` specification.
#[derive(Debug, Clone, PartialEq)]
pub struct MonteCarloFile {
    /// Target model filename under `models/`.
    model: String,
    /// Number of Monte Carlo samples to run (must be `>= 1`).
    samples: u32,
    /// Deterministic PRNG seed.
    seed: u64,
    /// Sampling strategy (`random` or `lhs`).
    method: SamplingMethod,
    /// Optional signal list to summarize (`None` or empty `[]` = all recorded signals).
    signals: Option<Vec<String>>,
    /// Optional fixed model parameter overrides applied to every sample.
    parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
    /// Sampled model parameter distributions (must be non-empty).
    distributions: BTreeMap<ParameterKey, ParameterDistribution>,
}

impl MonteCarloFile {
    /// Creates a new `MonteCarloFile`.
    #[must_use]
    pub const fn new(
        model: String,
        samples: u32,
        seed: u64,
        method: SamplingMethod,
        signals: Option<Vec<String>>,
        parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
        distributions: BTreeMap<ParameterKey, ParameterDistribution>,
    ) -> Self {
        Self {
            model,
            samples,
            seed,
            method,
            signals,
            parameters,
            distributions,
        }
    }

    /// Returns the target model filename under `models/`.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Returns the number of samples.
    #[must_use]
    pub const fn samples(&self) -> u32 {
        self.samples
    }

    /// Returns the deterministic PRNG seed.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Returns the sampling strategy.
    #[must_use]
    pub const fn method(&self) -> SamplingMethod {
        self.method
    }

    /// Returns the raw configured signal list.
    #[must_use]
    pub fn signals(&self) -> Option<&[String]> {
        self.signals.as_deref()
    }

    /// Returns the effective signal filter (`signals = []` resets to `None` = all signals).
    #[must_use]
    pub fn resolved_signals(&self) -> Option<&[String]> {
        self.signals.as_deref().filter(|list| !list.is_empty())
    }

    /// Returns fixed model parameter overrides applied to every sample.
    #[must_use]
    pub const fn parameters(&self) -> &BTreeMap<ParameterKey, ParameterOverrideValue> {
        &self.parameters
    }

    /// Returns sampled model parameter distributions.
    #[must_use]
    pub const fn distributions(&self) -> &BTreeMap<ParameterKey, ParameterDistribution> {
        &self.distributions
    }

    /// Interns all keys in `store` in place.
    pub fn launder(&mut self, store: &SharedStringStore) {
        let mut laundered_params = BTreeMap::new();
        for (mut key, value) in std::mem::take(&mut self.parameters) {
            key.launder(store);
            laundered_params.insert(key, value);
        }
        self.parameters = laundered_params;

        let mut laundered_dists = BTreeMap::new();
        for (mut key, dist) in std::mem::take(&mut self.distributions) {
            key.launder(store);
            laundered_dists.insert(key, dist);
        }
        self.distributions = laundered_dists;
    }

    /// Validates structural invariants without touching disk.
    ///
    /// # Errors
    ///
    /// Returns all collected validation diagnostics.
    pub fn validate(&self) -> Result<(), MessageCollector> {
        let mut diagnostics = MessageCollector::new();

        if let Err(err) = ensure_file_name(Utf8Path::new(&self.model), MODEL_EXTENSION) {
            diagnostics.push(err);
        }

        if self.samples == 0 {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_mc_invalid_samples",
                )
                .with_param("samples", self.samples.to_string())
                .build(),
            );
        }

        if self.distributions.is_empty() {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_mc_empty_distributions",
                )
                .build(),
            );
        }

        for (key, dist) in &self.distributions {
            if self.parameters.contains_key(key) {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_mc_parameter_conflict",
                    )
                    .with_param("key", key.as_str())
                    .build(),
                );
            }
            dist.validate_into(key.as_str(), &mut diagnostics);
        }

        if let Some(list) = &self.signals {
            let mut seen = BTreeSet::new();
            for sig in list {
                if sig.trim().is_empty() {
                    diagnostics.push(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::File,
                            "files_mc_invalid_signal",
                        )
                        .with_param("signal", sig.as_str())
                        .build(),
                    );
                } else if !seen.insert(sig.as_str()) {
                    diagnostics.push(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::File,
                            "files_mc_duplicate_signal",
                        )
                        .with_param("signal", sig.as_str())
                        .build(),
                    );
                }
            }
        }

        if diagnostics.has_errors() {
            Err(diagnostics)
        } else {
            Ok(())
        }
    }
}
