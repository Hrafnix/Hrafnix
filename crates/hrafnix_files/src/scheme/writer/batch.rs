use crate::common::serialize::serialize_shareable_string;
use crate::data::batch::{BatchCase, BatchFile};
use crate::data::parameter_override::{ParameterOverrideValue, serialize_parameter_overrides};
use hrafnix_keys::ParameterKey;
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;
use std::collections::BTreeMap;

/// Serialized representation of a `[[case]]` entry.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
struct BatchCaseWriter<'a> {
    /// Case identifier.
    name: &'a str,
    /// Optional per-case model parameter overrides.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_parameter_overrides"
    )]
    parameters: &'a BTreeMap<ParameterKey, ParameterOverrideValue>,
}

impl<'a> From<&'a BatchCase> for BatchCaseWriter<'a> {
    fn from(case: &'a BatchCase) -> Self {
        Self {
            name: case.name().as_str(),
            parameters: case.parameters(),
        }
    }
}

/// Current TOML envelope for a project batch specification.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct BatchWriter<'a> {
    /// Version tag identifying the serialized schema.
    #[serde(serialize_with = "serialize_shareable_string")]
    file_version: ShareableString,
    /// Target model filename under `models/`.
    model: &'a str,
    /// Optional file-level model parameter overrides.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_parameter_overrides"
    )]
    parameters: &'a BTreeMap<ParameterKey, ParameterOverrideValue>,
    /// Optional named batch cases.
    #[serde(rename = "case", skip_serializing_if = "Vec::is_empty")]
    cases: Vec<BatchCaseWriter<'a>>,
}

impl<'a> From<&'a BatchFile> for BatchWriter<'a> {
    fn from(file: &'a BatchFile) -> Self {
        Self {
            file_version: "1".into(),
            model: file.model(),
            parameters: file.parameters(),
            cases: file.cases().iter().map(BatchCaseWriter::from).collect(),
        }
    }
}
