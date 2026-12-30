use crate::common::deserialize::{RootObject, deserialize_object, deserialize_objects};
use crate::data::parameter_override::parse_parameter_override_map;
use crate::data::test::{MetricThresholds, TestCase, TestFile};
use hrafnix_keys::TestCaseKey;
use hrafnix_message::message::Message;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Metric thresholds table in a version 1 test TOML file.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct MetricThresholdsReaderV1 {
    /// Minimum Explained Variance Score (`0.0..=1.0`).
    #[serde(default)]
    min_evs: Option<f64>,
    /// Minimum R² score (`0.0..=1.0`).
    #[serde(default)]
    min_r2: Option<f64>,
    /// Maximum sMAPE (`0.0..100.0`, in percent).
    #[serde(default)]
    max_smape: Option<f64>,
}

impl From<MetricThresholdsReaderV1> for MetricThresholds {
    fn from(reader: MetricThresholdsReaderV1) -> Self {
        Self::new(reader.min_evs, reader.min_r2, reader.max_smape)
    }
}

/// Single `[[case]]` entry in a version 1 test TOML file.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct TestCaseReaderV1 {
    /// Case identifier.
    name: String,
    /// Optional per-case signal list override.
    #[serde(default)]
    signals: Option<Vec<String>>,
    /// Optional per-case metric overrides.
    #[serde(default, deserialize_with = "deserialize_object")]
    metrics: MetricThresholdsReaderV1,
    /// Optional per-case, per-signal metric overrides.
    #[serde(default)]
    signal_metrics: BTreeMap<String, RootObject<MetricThresholdsReaderV1>>,
    /// Optional per-case model parameter overrides.
    #[serde(default)]
    parameters: BTreeMap<String, toml::Value>,
}

impl TryFrom<TestCaseReaderV1> for TestCase {
    type Error = Message;

    fn try_from(reader: TestCaseReaderV1) -> Result<Self, Self::Error> {
        let name = TestCaseKey::new(reader.name.into())?;
        let signal_metrics = reader
            .signal_metrics
            .into_iter()
            .map(|(sig, m)| (sig, m.document.into()))
            .collect();
        let parameters = parse_parameter_override_map(reader.parameters)?;
        Ok(Self::new(
            name,
            reader.signals,
            reader.metrics.into(),
            signal_metrics,
            parameters,
        ))
    }
}

/// Test specification selected by the `file-version` tag.
#[derive(Debug, Deserialize)]
#[serde(tag = "file-version", deny_unknown_fields)]
pub(crate) enum TestReader {
    /// Version 1 test specification.
    #[serde(rename = "1")]
    V1 {
        /// Target model filename under `models/`.
        model: String,
        /// Optional default signal list.
        #[serde(default)]
        signals: Option<Vec<String>>,
        /// Optional default metric thresholds.
        #[serde(default, deserialize_with = "deserialize_object")]
        metrics: MetricThresholdsReaderV1,
        /// Optional per-signal metric overrides.
        #[serde(default, rename = "signal-metrics")]
        signal_metrics: BTreeMap<String, RootObject<MetricThresholdsReaderV1>>,
        /// Optional file-level model parameter overrides.
        #[serde(default)]
        parameters: BTreeMap<String, toml::Value>,
        /// Optional list of named test cases.
        #[serde(default, rename = "case", deserialize_with = "deserialize_objects")]
        cases: Vec<TestCaseReaderV1>,
    },
}

impl TryFrom<TestReader> for TestFile {
    type Error = Message;

    fn try_from(reader: TestReader) -> Result<Self, Self::Error> {
        match reader {
            TestReader::V1 {
                model,
                signals,
                metrics,
                signal_metrics,
                parameters,
                cases,
            } => {
                let signal_metrics = signal_metrics
                    .into_iter()
                    .map(|(sig, m)| (sig, m.document.into()))
                    .collect();
                let parameters = parse_parameter_override_map(parameters)?;
                let cases = cases
                    .into_iter()
                    .map(TestCase::try_from)
                    .collect::<Result<Vec<_>, Message>>()?;
                Ok(Self::new(
                    model,
                    signals,
                    metrics.into(),
                    signal_metrics,
                    parameters,
                    cases,
                ))
            }
        }
    }
}
