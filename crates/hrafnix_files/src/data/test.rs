//! In-memory representation of a project test specification (`tests/<name>.toml`).

use crate::common::file::{MODEL_EXTENSION, ensure_file_name};
use crate::data::parameter_override::{ParameterOverrideValue, validate_parameter_overrides};
use camino::Utf8Path;
use hrafnix_keys::{ParameterKey, TestCaseKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::collections::{BTreeMap, BTreeSet};

/// Waveform comparison metric thresholds.
///
/// Each field is optional so more-specific scopes (per-signal, per-case) can
/// selectively override individual metrics while inheriting others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MetricThresholds {
    /// Minimum Explained Variance Score (`0.0..=1.0`, higher is better).
    min_evs: Option<f64>,
    /// Minimum Coefficient of Determination R² (`0.0..=1.0`, higher is better).
    min_r2: Option<f64>,
    /// Maximum Symmetric Mean Absolute Percentage Error (`0.0..100.0`, in percent, lower is better).
    max_smape: Option<f64>,
}

impl MetricThresholds {
    /// Creates a new `MetricThresholds` from optional bounds.
    #[must_use]
    pub const fn new(min_evs: Option<f64>, min_r2: Option<f64>, max_smape: Option<f64>) -> Self {
        Self {
            min_evs,
            min_r2,
            max_smape,
        }
    }

    /// Returns the minimum Explained Variance Score threshold, if set.
    #[must_use]
    pub const fn min_evs(&self) -> Option<f64> {
        self.min_evs
    }

    /// Returns the minimum R² threshold, if set.
    #[must_use]
    pub const fn min_r2(&self) -> Option<f64> {
        self.min_r2
    }

    /// Returns the maximum sMAPE threshold (`0.0..100.0`, in percent), if set.
    #[must_use]
    pub const fn max_smape(&self) -> Option<f64> {
        self.max_smape
    }

    /// Returns true if no metric thresholds are set.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.min_evs.is_none() && self.min_r2.is_none() && self.max_smape.is_none()
    }

    /// Returns true if at least one metric threshold is set.
    #[must_use]
    pub const fn has_any(&self) -> bool {
        !self.is_empty()
    }

    /// Overlays `more_specific` on top of `self`, field by field.
    #[must_use]
    pub const fn overlay(&self, more_specific: &Self) -> Self {
        Self {
            min_evs: match more_specific.min_evs {
                Some(v) => Some(v),
                None => self.min_evs,
            },
            min_r2: match more_specific.min_r2 {
                Some(v) => Some(v),
                None => self.min_r2,
            },
            max_smape: match more_specific.max_smape {
                Some(v) => Some(v),
                None => self.max_smape,
            },
        }
    }

    /// Validates that every configured threshold is finite and within its allowed bounds
    /// (`min-evs` and `min-r2` in `0.0..=1.0`; `max-smape` in `0.0..100.0` percent).
    pub(crate) fn validate_into(&self, diagnostics: &mut MessageCollector) {
        if let Some(v) = self.min_evs
            && (!v.is_finite() || !(0.0..=1.0).contains(&v))
        {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_invalid_metric_threshold",
                )
                .with_param("metric", "min-evs")
                .with_param("value", v.to_string())
                .build(),
            );
        }
        if let Some(v) = self.min_r2
            && (!v.is_finite() || !(0.0..=1.0).contains(&v))
        {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_invalid_metric_threshold",
                )
                .with_param("metric", "min-r2")
                .with_param("value", v.to_string())
                .build(),
            );
        }
        if let Some(v) = self.max_smape
            && (!v.is_finite() || !(0.0..100.0).contains(&v))
        {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_invalid_metric_threshold",
                )
                .with_param("metric", "max-smape")
                .with_param("value", v.to_string())
                .build(),
            );
        }
    }
}

/// One named parameter/metric test case within a [`TestFile`].
#[derive(Debug, Clone, PartialEq)]
pub struct TestCase {
    /// Validated case identifier, used as the baseline filename (`<case>.hxrc`).
    name: TestCaseKey,
    /// Optional per-case signal list replacing the file-level `signals`.
    signals: Option<Vec<String>>,
    /// Optional per-case default metric overrides.
    metrics: MetricThresholds,
    /// Optional per-case, per-signal metric overrides.
    signal_metrics: BTreeMap<String, MetricThresholds>,
    /// Optional per-case model parameter overrides (applied on top of file-level `parameters`).
    parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
}

impl TestCase {
    /// Creates a new `TestCase`.
    #[must_use]
    pub const fn new(
        name: TestCaseKey,
        signals: Option<Vec<String>>,
        metrics: MetricThresholds,
        signal_metrics: BTreeMap<String, MetricThresholds>,
        parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
    ) -> Self {
        Self {
            name,
            signals,
            metrics,
            signal_metrics,
            parameters,
        }
    }

    /// Returns the validated case name.
    #[must_use]
    pub const fn name(&self) -> &TestCaseKey {
        &self.name
    }

    /// Returns the optional per-case signal list.
    #[must_use]
    pub fn signals(&self) -> Option<&[String]> {
        self.signals.as_deref()
    }

    /// Returns the per-case default metric overrides.
    #[must_use]
    pub const fn metrics(&self) -> &MetricThresholds {
        &self.metrics
    }

    /// Returns the per-case, per-signal metric overrides.
    #[must_use]
    pub const fn signal_metrics(&self) -> &BTreeMap<String, MetricThresholds> {
        &self.signal_metrics
    }

    /// Returns the per-case model parameter overrides.
    #[must_use]
    pub const fn parameters(&self) -> &BTreeMap<ParameterKey, ParameterOverrideValue> {
        &self.parameters
    }

    /// Interns keys in `store` in place.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.name.launder(store);
        let mut laundered = BTreeMap::new();
        for (mut key, value) in std::mem::take(&mut self.parameters) {
            key.launder(store);
            laundered.insert(key, value);
        }
        self.parameters = laundered;
    }
}

/// Validated in-memory representation of a `tests/<name>.toml` project test file.
#[derive(Debug, Clone, PartialEq)]
pub struct TestFile {
    /// Target model filename under `models/` (e.g. `"relief_valve.hxm"`).
    model: String,
    /// Optional default signal list (omitted = all baseline signals).
    signals: Option<Vec<String>>,
    /// File-level default metric thresholds.
    metrics: MetricThresholds,
    /// File-level per-signal metric threshold overrides.
    signal_metrics: BTreeMap<String, MetricThresholds>,
    /// Optional file-level model parameter overrides shared across all cases.
    parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
    /// Ordered test cases; empty means a single implicit default case.
    cases: Vec<TestCase>,
}

impl TestFile {
    /// Creates a new `TestFile`.
    #[must_use]
    pub const fn new(
        model: String,
        signals: Option<Vec<String>>,
        metrics: MetricThresholds,
        signal_metrics: BTreeMap<String, MetricThresholds>,
        parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
        cases: Vec<TestCase>,
    ) -> Self {
        Self {
            model,
            signals,
            metrics,
            signal_metrics,
            parameters,
            cases,
        }
    }

    /// Returns the target model filename under `models/`.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Returns the optional file-level signal list.
    #[must_use]
    pub fn signals(&self) -> Option<&[String]> {
        self.signals.as_deref()
    }

    /// Returns the file-level default metric thresholds.
    #[must_use]
    pub const fn metrics(&self) -> &MetricThresholds {
        &self.metrics
    }

    /// Returns the file-level per-signal metric overrides.
    #[must_use]
    pub const fn signal_metrics(&self) -> &BTreeMap<String, MetricThresholds> {
        &self.signal_metrics
    }

    /// Returns the file-level model parameter overrides.
    #[must_use]
    pub const fn parameters(&self) -> &BTreeMap<ParameterKey, ParameterOverrideValue> {
        &self.parameters
    }

    /// Returns the declared test cases (empty means one implicit default case).
    #[must_use]
    pub fn cases(&self) -> &[TestCase] {
        &self.cases
    }

    /// Resolves the effective signal list for `case` (`case.signals` replaces file `signals`).
    ///
    /// An explicit empty list (`signals = []`) resets the filter to `None` (compare all baseline signals).
    #[must_use]
    pub fn resolved_signals<'a>(&'a self, case: Option<&'a TestCase>) -> Option<&'a [String]> {
        case.and_then(TestCase::signals)
            .or_else(|| self.signals())
            .filter(|list| !list.is_empty())
    }

    /// Resolves the effective metric thresholds for `(case, signal)` using the 4-level cascade:
    /// `case.signal-metrics` > `case.metrics` > `signal-metrics` > `metrics`.
    #[must_use]
    pub fn resolved_metrics(&self, case: Option<&TestCase>, signal: &str) -> MetricThresholds {
        let mut resolved = self.metrics.clone();
        if let Some(sig_override) = self.signal_metrics.get(signal) {
            resolved = resolved.overlay(sig_override);
        }
        if let Some(case) = case {
            resolved = resolved.overlay(&case.metrics);
            if let Some(case_sig_override) = case.signal_metrics.get(signal) {
                resolved = resolved.overlay(case_sig_override);
            }
        }
        resolved
    }

    /// Resolves the effective model parameter overrides for `case`
    /// (`case.parameters` overrides file-level `parameters` key-by-key).
    #[must_use]
    pub fn resolved_parameters(
        &self,
        case: Option<&TestCase>,
    ) -> BTreeMap<ParameterKey, ParameterOverrideValue> {
        let mut resolved = self.parameters.clone();
        if let Some(case) = case {
            for (key, value) in &case.parameters {
                resolved.insert(key.clone(), value.clone());
            }
        }
        resolved
    }

    /// Interns all keys in `store` in place.
    pub fn launder(&mut self, store: &SharedStringStore) {
        let mut laundered = BTreeMap::new();
        for (mut key, value) in std::mem::take(&mut self.parameters) {
            key.launder(store);
            laundered.insert(key, value);
        }
        self.parameters = laundered;
        for case in &mut self.cases {
            case.launder(store);
        }
    }

    /// Validates structural invariants of the test specification without touching disk.
    ///
    /// Checks:
    /// - `model` is a valid single `.hxm` filename.
    /// - `signals` (when non-empty at file or case level) has no blank entries and no duplicates (`[]` resets the filter).
    /// - All metric thresholds are finite and within valid ranges.
    /// - Case names are unique.
    /// - Every compared signal (or default fallback when `signals` is omitted or reset) resolves at least one active metric.
    ///
    /// # Errors
    ///
    /// Returns all collected validation diagnostics.
    pub fn validate(&self) -> Result<(), MessageCollector> {
        let mut diagnostics = MessageCollector::new();

        if let Err(err) = ensure_file_name(Utf8Path::new(&self.model), MODEL_EXTENSION) {
            diagnostics.push(err);
        }

        validate_signal_list(self.signals.as_deref(), &mut diagnostics);
        self.metrics.validate_into(&mut diagnostics);
        validate_signal_metric_map(&self.signal_metrics, &mut diagnostics);
        validate_parameter_overrides(&self.parameters, &mut diagnostics);

        let mut seen_cases = BTreeSet::new();
        for case in &self.cases {
            if !seen_cases.insert(case.name.as_str().to_owned()) {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_test_duplicate_case",
                    )
                    .with_param("case", case.name.as_str())
                    .build(),
                );
            }
            validate_signal_list(case.signals.as_deref(), &mut diagnostics);
            case.metrics.validate_into(&mut diagnostics);
            validate_signal_metric_map(&case.signal_metrics, &mut diagnostics);
            validate_parameter_overrides(&case.parameters, &mut diagnostics);
            self.validate_active_metrics(Some(case), &mut diagnostics);
        }

        if self.cases.is_empty() {
            self.validate_active_metrics(None, &mut diagnostics);
        }

        if diagnostics.has_errors() {
            Err(diagnostics)
        } else {
            Ok(())
        }
    }

    /// Ensures at least one metric threshold is active for the given case (or implicit default).
    fn validate_active_metrics(&self, case: Option<&TestCase>, diagnostics: &mut MessageCollector) {
        let case_label = case.map_or("default", |c| c.name.as_str());
        if let Some(signals) = self.resolved_signals(case) {
            for signal in signals {
                if !self.resolved_metrics(case, signal).has_any() {
                    diagnostics.push(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::File,
                            "files_test_no_active_metrics",
                        )
                        .with_param("case", case_label)
                        .with_param("signal", signal.as_str())
                        .build(),
                    );
                }
            }
        } else {
            let base = case.map_or_else(
                || self.metrics.clone(),
                |c| self.metrics.overlay(&c.metrics),
            );
            if !base.has_any() {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_test_no_active_metrics",
                    )
                    .with_param("case", case_label)
                    .with_param("signal", "*")
                    .build(),
                );
            }
        }
    }
}

/// Validates an optional `signals` list (rejects blank entries and duplicates; empty `[]` resets the filter).
fn validate_signal_list(signals: Option<&[String]>, diagnostics: &mut MessageCollector) {
    let Some(list) = signals else {
        return;
    };
    let mut seen = BTreeSet::new();
    for sig in list {
        if sig.trim().is_empty() {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_invalid_signal",
                )
                .with_param("signal", sig.as_str())
                .build(),
            );
        } else if !seen.insert(sig.as_str()) {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_duplicate_signal",
                )
                .with_param("signal", sig.as_str())
                .build(),
            );
        }
    }
}

/// Validates every entry in a `signal-metrics` map.
fn validate_signal_metric_map(
    map: &BTreeMap<String, MetricThresholds>,
    diagnostics: &mut MessageCollector,
) {
    for (sig, thresholds) in map {
        if sig.trim().is_empty() {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_invalid_signal",
                )
                .with_param("signal", sig.as_str())
                .build(),
            );
        }
        thresholds.validate_into(diagnostics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metric_thresholds_enforce_lower_and_upper_bounds() {
        let mut valid_diags = MessageCollector::new();
        MetricThresholds::new(Some(0.0), Some(1.0), Some(0.0)).validate_into(&mut valid_diags);
        MetricThresholds::new(Some(1.0), Some(0.0), Some(99.9)).validate_into(&mut valid_diags);
        assert!(valid_diags.is_empty());

        let mut invalid_diags = MessageCollector::new();
        MetricThresholds::new(Some(-0.01), Some(-0.5), Some(100.0))
            .validate_into(&mut invalid_diags);
        assert_eq!(invalid_diags.len(), 3);
    }
}
