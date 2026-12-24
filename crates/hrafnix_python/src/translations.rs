use hrafnix_domain::constant;
use pyo3::prelude::*;
use pyo3::types::{IntoPyDict, PyDict, PyMapping, PyMappingProxy};
use std::collections::BTreeMap;

/// Source language and translated text entries for a document.
#[pyclass(module = "hrafnix", name = "Translations", eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyTranslations {
    /// Source language code of translation keys.
    #[pyo3(get, set)]
    language: String,
    /// Original text mapped to `{target_language: translated_text}`.
    entries: BTreeMap<String, BTreeMap<String, String>>,
}

#[pymethods]
impl PyTranslations {
    /// Read-only snapshot; assign a mapping or use `set_entry()` and `remove_entry()` to edit.
    #[getter]
    fn entries<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyMappingProxy>> {
        let texts = PyDict::new(py);
        for (source, translations) in &self.entries {
            let translations = translations.iter().into_py_dict(py)?;
            texts.set_item(source, PyMappingProxy::new(py, translations.as_mapping()))?;
        }
        Ok(PyMappingProxy::new(py, texts.as_mapping()))
    }

    /// Replaces the entire translation table.
    #[setter]
    fn set_entries(&mut self, entries: &Bound<'_, PyMapping>) -> PyResult<()> {
        self.entries = Self::parse_entries(entries)?;
        Ok(())
    }

    /// Creates a translations table with a source language and optional entries.
    #[new]
    #[pyo3(signature = (language, entries = None))]
    fn new(language: String, entries: Option<&Bound<'_, PyMapping>>) -> PyResult<Self> {
        let entries = entries
            .map(Self::parse_entries)
            .transpose()?
            .unwrap_or_default();
        Ok(Self { language, entries })
    }

    /// Sets a single translated string for `(source_text, target_language)`.
    fn set_entry(&mut self, source_text: String, target_language: String, translated_text: String) {
        self.entries
            .entry(source_text)
            .or_default()
            .insert(target_language, translated_text);
    }

    /// Removes one translation and returns whether it existed.
    fn remove_entry(&mut self, source_text: &str, target_language: &str) -> bool {
        let Some(translations) = self.entries.get_mut(source_text) else {
            return false;
        };
        let removed = translations.remove(target_language).is_some();
        if removed && translations.is_empty() {
            self.entries.remove(source_text);
        }
        removed
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Translations(language={:?}, entries={:?})",
            self.language, self.entries
        )
    }
}

impl PyTranslations {
    /// Extracts a nested string mapping into owned translation entries.
    fn parse_entries(
        entries: &Bound<'_, PyMapping>,
    ) -> PyResult<BTreeMap<String, BTreeMap<String, String>>> {
        entries
            .items()?
            .iter()
            .map(|entry| {
                let (source, translations): (String, Bound<'_, PyMapping>) = entry.extract()?;
                let translations = translations
                    .items()?
                    .iter()
                    .map(|item| item.extract())
                    .collect::<PyResult<_>>()?;
                Ok((source, translations))
            })
            .collect()
    }

    /// Converts domain translations into their Python representation.
    pub(super) fn from_domain(translations: &constant::Translations) -> Self {
        let entries = translations
            .translations()
            .iter()
            .map(|(text, map)| {
                (
                    text.to_string(),
                    map.iter()
                        .map(|(lang, value)| (lang.to_string(), value.to_string()))
                        .collect(),
                )
            })
            .collect();
        Self {
            language: translations.language().to_string(),
            entries,
        }
    }

    /// Converts Python translations into a constant domain snapshot.
    pub(super) fn to_domain(&self) -> constant::Translations {
        let entries = self
            .entries
            .iter()
            .map(|(text, map)| {
                (
                    text.as_str().into(),
                    map.iter()
                        .map(|(lang, value)| (lang.as_str().into(), value.as_str().into()))
                        .collect(),
                )
            })
            .collect();
        constant::Translations::new(self.language.as_str().into(), entries)
    }
}
