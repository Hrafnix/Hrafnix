use hrafnix_domain::constant;
use pyo3::prelude::*;
use std::collections::BTreeMap;

/// Source language and translated text entries for a document.
#[pyclass(module = "hrafnix", name = "Translations", get_all, set_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyTranslations {
    /// Source language code of translation keys.
    language: String,
    /// Original text mapped to `{target_language: translated_text}`.
    ///
    /// Reading `entries` returns a detached copy; reassign `entries` or use `set_entry()` to edit.
    entries: BTreeMap<String, BTreeMap<String, String>>,
}

#[pymethods]
impl PyTranslations {
    /// Creates a translations table with a source language and optional entries.
    #[new]
    #[pyo3(signature = (language, entries = None))]
    fn new(language: String, entries: Option<BTreeMap<String, BTreeMap<String, String>>>) -> Self {
        Self {
            language,
            entries: entries.unwrap_or_default(),
        }
    }

    /// Sets a single translated string for `(source_text, target_language)`.
    fn set_entry(&mut self, source_text: String, target_language: String, translated_text: String) {
        self.entries
            .entry(source_text)
            .or_default()
            .insert(target_language, translated_text);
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
