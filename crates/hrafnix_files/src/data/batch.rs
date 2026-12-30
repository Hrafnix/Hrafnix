//! In-memory representation of a project batch specification (`batch/<name>.toml`).

use crate::common::file::{MODEL_EXTENSION, ensure_file_name};
use crate::data::parameter_override::ParameterOverrideValue;
use camino::Utf8Path;
use hrafnix_keys::{BatchCaseKey, ParameterKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::collections::{BTreeMap, BTreeSet};

/// One named parameter case within a [`BatchFile`].
#[derive(Debug, Clone, PartialEq)]
pub struct BatchCase {
    /// Validated case identifier.
    name: BatchCaseKey,
    /// Optional per-case model parameter overrides (applied on top of file-level `parameters`).
    parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
}

impl BatchCase {
    /// Creates a new `BatchCase`.
    #[must_use]
    pub const fn new(
        name: BatchCaseKey,
        parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
    ) -> Self {
        Self { name, parameters }
    }

    /// Returns the validated case name.
    #[must_use]
    pub const fn name(&self) -> &BatchCaseKey {
        &self.name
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

/// Validated in-memory representation of a `batch/<name>.toml` project batch file.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchFile {
    /// Target model filename under `models/` (e.g. `"relief_valve.hxm"`).
    model: String,
    /// Optional file-level model parameter overrides shared across all cases.
    parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
    /// Ordered batch cases; empty means a single implicit default run.
    cases: Vec<BatchCase>,
}

impl BatchFile {
    /// Creates a new `BatchFile`.
    #[must_use]
    pub const fn new(
        model: String,
        parameters: BTreeMap<ParameterKey, ParameterOverrideValue>,
        cases: Vec<BatchCase>,
    ) -> Self {
        Self {
            model,
            parameters,
            cases,
        }
    }

    /// Returns the target model filename under `models/`.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Returns the file-level model parameter overrides.
    #[must_use]
    pub const fn parameters(&self) -> &BTreeMap<ParameterKey, ParameterOverrideValue> {
        &self.parameters
    }

    /// Returns the declared batch cases (empty means one implicit default run).
    #[must_use]
    pub fn cases(&self) -> &[BatchCase] {
        &self.cases
    }

    /// Resolves the effective model parameter overrides for `case`
    /// (`case.parameters` overrides file-level `parameters` key-by-key).
    #[must_use]
    pub fn resolved_parameters(
        &self,
        case: Option<&BatchCase>,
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

    /// Validates structural invariants of the batch specification without touching disk.
    ///
    /// Checks that `model` is a valid single `.hxm` filename and that case names are unique.
    ///
    /// # Errors
    ///
    /// Returns all collected validation diagnostics.
    pub fn validate(&self) -> Result<(), MessageCollector> {
        let mut diagnostics = MessageCollector::new();

        if let Err(err) = ensure_file_name(Utf8Path::new(&self.model), MODEL_EXTENSION) {
            diagnostics.push(err);
        }

        let mut seen_cases = BTreeSet::new();
        for case in &self.cases {
            if !seen_cases.insert(case.name.as_str().to_owned()) {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_batch_duplicate_case",
                    )
                    .with_param("case", case.name.as_str())
                    .build(),
                );
            }
        }

        if diagnostics.has_errors() {
            Err(diagnostics)
        } else {
            Ok(())
        }
    }
}
