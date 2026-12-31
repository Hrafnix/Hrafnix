use crate::common::serialize::serialize_shareable_string;
use crate::data::parameter_override::{ParameterOverrideValue, serialize_parameter_overrides};
use crate::data::test::{MetricThresholds, TestCase, TestFile};
use hrafnix_keys::ParameterKey;
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;
use std::collections::BTreeMap;

/// Serialized representation of [`MetricThresholds`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct MetricThresholdsWriter {
    /// Minimum Explained Variance Score (`0.0..=1.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    min_evs: Option<f64>,
    /// Minimum R² score (`0.0..=1.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    min_r2: Option<f64>,
    /// Maximum sMAPE (`0.0..100.0`, in percent).
    #[serde(skip_serializing_if = "Option::is_none")]
    max_smape: Option<f64>,
}

impl From<&MetricThresholds> for MetricThresholdsWriter {
    fn from(m: &MetricThresholds) -> Self {
        Self {
            min_evs: m.min_evs(),
            min_r2: m.min_r2(),
            max_smape: m.max_smape(),
        }
    }
}

/// Serialized representation of a `[[case]]` entry.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct TestCaseWriter<'a> {
    /// Case identifier.
    name: &'a str,
    /// Optional per-case signal list.
    #[serde(skip_serializing_if = "Option::is_none")]
    signals: Option<&'a [String]>,
    /// Optional per-case metric overrides.
    #[serde(skip_serializing_if = "Option::is_none")]
    metrics: Option<MetricThresholdsWriter>,
    /// Optional per-case, per-signal metric overrides.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    signal_metrics: BTreeMap<&'a str, MetricThresholdsWriter>,
    /// Optional per-case model parameter overrides.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_parameter_overrides"
    )]
    parameters: &'a BTreeMap<ParameterKey, ParameterOverrideValue>,
}

impl<'a> From<&'a TestCase> for TestCaseWriter<'a> {
    fn from(case: &'a TestCase) -> Self {
        Self {
            name: case.name().as_str(),
            signals: case.signals(),
            metrics: (!case.metrics().is_empty()).then(|| case.metrics().into()),
            signal_metrics: case
                .signal_metrics()
                .iter()
                .map(|(k, v)| (k.as_str(), v.into()))
                .collect(),
            parameters: case.parameters(),
        }
    }
}

/// Current TOML envelope for a project test specification.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct TestWriter<'a> {
    /// Version tag identifying the serialized schema.
    #[serde(serialize_with = "serialize_shareable_string")]
    file_version: ShareableString,
    /// Target model filename under `models/`.
    model: &'a str,
    /// Optional default signal list.
    #[serde(skip_serializing_if = "Option::is_none")]
    signals: Option<&'a [String]>,
    /// Optional default metric thresholds.
    #[serde(skip_serializing_if = "Option::is_none")]
    metrics: Option<MetricThresholdsWriter>,
    /// Optional per-signal metric overrides.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    signal_metrics: BTreeMap<&'a str, MetricThresholdsWriter>,
    /// Optional file-level model parameter overrides.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_parameter_overrides"
    )]
    parameters: &'a BTreeMap<ParameterKey, ParameterOverrideValue>,
    /// Optional named test cases.
    #[serde(rename = "case", skip_serializing_if = "Vec::is_empty")]
    cases: Vec<TestCaseWriter<'a>>,
}

impl<'a> From<&'a TestFile> for TestWriter<'a> {
    fn from(file: &'a TestFile) -> Self {
        Self {
            file_version: "1".into(),
            model: file.model(),
            signals: file.signals(),
            metrics: (!file.metrics().is_empty()).then(|| file.metrics().into()),
            signal_metrics: file
                .signal_metrics()
                .iter()
                .map(|(k, v)| (k.as_str(), v.into()))
                .collect(),
            parameters: file.parameters(),
            cases: file.cases().iter().map(TestCaseWriter::from).collect(),
        }
    }
}
