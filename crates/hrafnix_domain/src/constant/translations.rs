use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::collections::BTreeMap;

/// Immutable source language and translated text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Translations {
    /// Source language of translation keys.
    language: ShareableString,
    /// Original text mapped to target languages and translated text.
    translations: BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>>,
}

impl Translations {
    /// Creates an immutable translations snapshot.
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

    /// Interns this value's strings without changing its contents.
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

impl From<Translations> for crate::editable::Translations {
    fn from(translations: Translations) -> Self {
        Self::new(translations.language, translations.translations)
    }
}
