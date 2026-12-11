use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::collections::BTreeMap;

/// Editable source language and translated text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Translations {
    /// Source language of translation keys.
    language: ShareableString,
    /// Original text mapped to target languages and translated text.
    translations: BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>>,
}

impl From<Translations> for crate::constant::Translations {
    fn from(translations: Translations) -> Self {
        Self::new(translations.language, translations.translations)
    }
}

impl Translations {
    /// Creates a translations table.
    #[must_use]
    pub const fn new(
        language: ShareableString,
        translations: BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>>,
    ) -> Self {
        Self {
            language,
            translations,
        }
    }

    /// Returns the source language.
    #[must_use]
    pub const fn language(&self) -> &ShareableString {
        &self.language
    }

    /// Returns the translated text.
    #[must_use]
    pub const fn translations(
        &self,
    ) -> &BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>> {
        &self.translations
    }

    /// Sets the source language.
    pub fn set_language(&mut self, language: ShareableString) {
        self.language = language;
    }

    /// Returns mutable access to the translated text.
    pub const fn translations_mut(
        &mut self,
    ) -> &mut BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>> {
        &mut self.translations
    }

    /// Interns this value's strings while preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.language = store.launder(&self.language);
        self.translations = std::mem::take(&mut self.translations)
            .into_iter()
            .map(|(text, translations)| {
                (
                    store.launder(text),
                    translations
                        .into_iter()
                        .map(|(language, translation)| {
                            (store.launder(language), store.launder(translation))
                        })
                        .collect(),
                )
            })
            .collect();
    }
}
