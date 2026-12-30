use crate::data::batch::{BatchCase, BatchFile};
use crate::data::parameter_override::parse_parameter_override_map;
use hrafnix_keys::BatchCaseKey;
use hrafnix_message::message::Message;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Single `[[case]]` entry in a version 1 batch TOML file.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct BatchCaseReaderV1 {
    /// Case identifier.
    name: String,
    /// Optional per-case model parameter overrides.
    #[serde(default)]
    parameters: BTreeMap<String, toml::Value>,
}

impl TryFrom<BatchCaseReaderV1> for BatchCase {
    type Error = Message;

    fn try_from(reader: BatchCaseReaderV1) -> Result<Self, Self::Error> {
        let name = BatchCaseKey::new(reader.name.into())?;
        let parameters = parse_parameter_override_map(reader.parameters)?;
        Ok(Self::new(name, parameters))
    }
}

/// Batch specification selected by the `file-version` tag.
#[derive(Debug, Deserialize)]
#[serde(tag = "file-version", deny_unknown_fields)]
pub(crate) enum BatchReader {
    /// Version 1 batch specification.
    #[serde(rename = "1")]
    V1 {
        /// Target model filename under `models/`.
        model: String,
        /// Optional file-level model parameter overrides.
        #[serde(default)]
        parameters: BTreeMap<String, toml::Value>,
        /// Optional list of named batch cases.
        #[serde(default, rename = "case")]
        cases: Vec<BatchCaseReaderV1>,
    },
}

impl TryFrom<BatchReader> for BatchFile {
    type Error = Message;

    fn try_from(reader: BatchReader) -> Result<Self, Self::Error> {
        match reader {
            BatchReader::V1 {
                model,
                parameters,
                cases,
            } => {
                let parameters = parse_parameter_override_map(parameters)?;
                let cases = cases
                    .into_iter()
                    .map(BatchCase::try_from)
                    .collect::<Result<Vec<_>, Message>>()?;
                Ok(Self::new(model, parameters, cases))
            }
        }
    }
}
