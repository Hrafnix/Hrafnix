use crate::definitions::built_in_component_definition::BuiltInComponentDefinition;
use crate::registry;
use caseless::Caseless;
use hrafnix_shareable_string::SharedStringTranslationMap;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// A reusable, in-memory palette search database for one language.
///
/// Build it again when the language or translation catalog changes.
#[derive(Debug)]
pub struct SearchDatabase {
    /// One entry per current component.
    entries: Vec<Entry>,
}

impl SearchDatabase {
    /// Indexes the latest component versions using their names, identifiers,
    /// translated search terms, and translated plugin and category labels.
    #[must_use]
    pub fn new(language: &str, translations: &SharedStringTranslationMap) -> Self {
        Self {
            entries: registry::palette_definitions()
                .map(|definition| Entry::new(definition, language, translations))
                .collect(),
        }
    }

    /// Returns matching component definitions in relevance order.
    ///
    /// Names and identifiers outrank search terms, which outrank palette labels.
    /// Within each tier, accent-sensitive matches outrank accent-folded matches.
    /// All query words must match, but may appear in different fields. Substring
    /// matching also works for strings without spaces. Blank queries return no results.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&'static BuiltInComponentDefinition> {
        let query = SearchText::new(query);
        if query.normal.is_empty() {
            return Vec::new();
        }
        let words = query
            .normal
            .split_whitespace()
            .map(SearchText::from_normalized)
            .collect::<Vec<_>>();
        let mut results = self
            .entries
            .iter()
            .filter_map(|entry| {
                entry
                    .score(&query, &words)
                    .map(|score| (score, entry.definition))
            })
            .collect::<Vec<_>>();
        results.sort_unstable_by_key(|&(score, definition)| (score, definition.key()));
        results
            .into_iter()
            .map(|(_, definition)| definition)
            .collect()
    }
}

/// Search field priority, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    /// Display name or component identifier.
    Identity,
    /// Translated search term.
    Term,
    /// Translated plugin or category.
    Group,
}

/// Match strength within a field, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Strength {
    /// Matches an entire field.
    Exact,
    /// Matches at the start of a field.
    Prefix,
    /// Matches within a field.
    Substring,
    /// Query words match independently.
    SeparateWords,
}

/// Relevance of a match; `true` in the middle field means accent-folded.
type Score = (Field, bool, Strength);

/// A component plus the normalized values searchable for it.
#[derive(Debug)]
struct Entry {
    /// Definition to return in search results.
    definition: &'static BuiltInComponentDefinition,
    /// Normalized text with its search priority.
    fields: Vec<(Field, SearchText)>,
}

impl Entry {
    /// Resolves translation keys before indexing their values.
    fn new(
        definition: &'static BuiltInComponentDefinition,
        language: &str,
        translations: &SharedStringTranslationMap,
    ) -> Self {
        let key = definition.key();
        let (plugin_label, category_label) = definition.palette_translation_keys();
        let name = definition.display_name();
        let identifier = key.component_key().as_str();
        let qualified = format!("{}.{identifier}", key.plugin());
        let mut fields: Vec<(Field, SearchText)> = Vec::new();
        let mut push = |field: Field, text: &str| {
            let text = SearchText::new(text);
            if !text.normal.is_empty()
                && !fields.iter().any(|(existing_field, existing_text)| {
                    *existing_field == field && existing_text.normal == text.normal
                })
            {
                fields.push((field, text));
            }
        };
        for text in [name, identifier, &qualified] {
            push(Field::Identity, text);
        }
        let translation_keys = [(Field::Identity, name)]
            .into_iter()
            .chain(
                definition
                    .search_terms()
                    .iter()
                    .map(|&key| (Field::Term, key)),
            )
            .chain([
                (Field::Group, plugin_label.as_str()),
                (Field::Group, category_label.as_str()),
            ]);
        for (field, key) in translation_keys {
            if let Some(translation) = translations.get_translation(key, language, None) {
                push(field, translation.as_str());
            }
        }
        Self { definition, fields }
    }

    /// Takes the better of a phrase match and an all-words match.
    fn score(&self, query: &SearchText, words: &[SearchText]) -> Option<Score> {
        let phrase = self.best_match(query);
        if words.len() < 2 {
            return phrase;
        }
        let separate = words
            .iter()
            .try_fold((Field::Identity, false), |(field, folded), word| {
                self.best_match(word)
                    .map(|(matched_field, matched_folded, _)| {
                        (field.max(matched_field), folded || matched_folded)
                    })
            });
        phrase
            .into_iter()
            .chain(separate.map(|(field, folded)| (field, folded, Strength::SeparateWords)))
            .min()
    }

    /// Returns the best match in any single field.
    fn best_match(&self, query: &SearchText) -> Option<Score> {
        self.fields
            .iter()
            .filter_map(|(field, text)| {
                strength(&text.normal, &query.normal)
                    .map(|strength| (*field, false, strength))
                    .or_else(|| {
                        strength(&text.accent_folded, &query.accent_folded)
                            .map(|strength| (*field, true, strength))
                    })
            })
            .min()
    }
}

/// Determines how closely a field matches the query.
fn strength(text: &str, query: &str) -> Option<Strength> {
    if text == query {
        Some(Strength::Exact)
    } else if text.starts_with(query) {
        Some(Strength::Prefix)
    } else if text.contains(query) {
        Some(Strength::Substring)
    } else {
        None
    }
}

/// Normalized spellings retained for ordinary matching and accent fallback.
#[derive(Debug)]
struct SearchText {
    /// Case- and width-normalized text.
    normal: String,
    /// The same text with Latin combining accents removed.
    accent_folded: String,
}

impl SearchText {
    /// Applies Unicode compatibility normalization, case folding, and separator cleanup.
    fn new(text: &str) -> Self {
        let mut normal = String::with_capacity(text.len());
        let mut separator = false;
        for character in text.nfkc().default_case_fold().nfkc() {
            if character.is_alphanumeric() {
                if separator && !normal.is_empty() {
                    normal.push(' ');
                }
                normal.push(character);
                separator = false;
            } else if is_combining_mark(character) && !separator && !normal.is_empty() {
                normal.push(character);
            } else {
                separator = true;
            }
        }
        Self::with_accent_fallback(normal)
    }

    /// Builds a query word from text that is already normalized.
    fn from_normalized(normal: &str) -> Self {
        Self::with_accent_fallback(normal.to_owned())
    }

    /// Folds Latin accents without dropping meaningful marks in other scripts.
    fn with_accent_fallback(normal: String) -> Self {
        let mut latin_base = false;
        let accent_folded = normal
            .nfd()
            .filter(|character| {
                if is_combining_mark(*character) {
                    !latin_base
                } else {
                    latin_base = character.is_ascii_alphabetic();
                    true
                }
            })
            .nfc()
            .collect();
        Self {
            normal,
            accent_folded,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_keys::builtin_component_key;
    use hrafnix_shareable_string::SharedStringStore;
    use hrafnix_translation::generate_translation_map;

    #[test]
    fn searches_localized_labels_and_definition_terms() {
        let translations = generate_translation_map(&SharedStringStore::new());
        let atan = builtin_component_key!("signal", "atan", 1);
        for (language, queries) in [
            (
                "fr",
                [
                    "Arc tangente",
                    "TRIGONOMETRIE",
                    "tangente   inverse",
                    "math\u{e9}matiques atan",
                ],
            ),
            (
                "ja",
                [
                    "\u{9006}\u{6b63}\u{63a5}",
                    "\u{4e09}\u{89d2}\u{95a2}\u{6570}",
                    "\u{ff21}\u{ff34}\u{ff21}\u{ff2e}",
                    "signal.atan",
                ],
            ),
        ] {
            let database = SearchDatabase::new(language, &translations);
            for query in queries {
                let matches = database.search(query);
                assert_eq!(
                    matches.first().map(|definition| definition.key()),
                    Some(atan)
                );
                assert_eq!(
                    matches
                        .iter()
                        .filter(|definition| definition.key() == atan)
                        .count(),
                    1
                );
            }
            assert!(database.search("atan unrelatedword").is_empty());
            assert!(database.search(" . ").is_empty());
            assert!(database.search("palette_search_inverse_tangent").is_empty());
        }
    }

    #[test]
    fn exact_accent_spelling_ranks_above_accent_fallback() {
        let translations = SharedStringTranslationMap::new();
        translations.set_translation("Gain", "fr", "Cote");
        translations.set_translation("Not", "fr", "C\u{f4}te");
        let database = SearchDatabase::new("fr", &translations);
        let gain = builtin_component_key!("signal", "gain", 1);
        let not = builtin_component_key!("signal", "not", 1);
        for (query, expected) in [("C\u{d4}TE", [not, gain]), ("COTE", [gain, not])] {
            let keys = database
                .search(query)
                .into_iter()
                .map(BuiltInComponentDefinition::key)
                .collect::<Vec<_>>();
            assert!(keys.starts_with(&expected));
        }
    }

    #[test]
    fn ranks_names_then_search_terms_then_groups() {
        let translations = SharedStringTranslationMap::new();
        translations.set_translation("Gain", "en", "Example");
        translations.set_translation("palette_search_trigonometry", "en", "Example");
        translations.set_translation("palette_category_logic", "en", "Example");
        let matches = SearchDatabase::new("en", &translations).search("example");
        let mut keys = matches.into_iter().map(BuiltInComponentDefinition::key);
        assert_eq!(
            keys.next(),
            Some(builtin_component_key!("signal", "gain", 1))
        );
        assert_eq!(
            keys.next(),
            Some(builtin_component_key!("signal", "atan", 1))
        );
        assert!(keys.any(|key| key == builtin_component_key!("signal", "not", 1)));
    }

    #[test]
    fn preserves_kana_voicing_and_folds_unicode_case() {
        let plain = SearchText::new("\u{30b1}");
        let voiced = SearchText::new("\u{30b1}\u{3099}");
        assert_eq!(voiced.normal, "\u{30b2}");
        assert_ne!(plain.accent_folded, voiced.accent_folded);
        assert_eq!(SearchText::new("Stra\u{df}e").normal, "strasse");
    }

    #[test]
    fn indexes_only_the_current_version() {
        let database = SearchDatabase::new("en", &SharedStringTranslationMap::new());
        let matches = database.search("registry_test.dummy");
        assert_eq!(matches.len(), 1);
        assert_eq!(
            matches.first().map(|definition| definition.key()),
            Some(builtin_component_key!("registry_test", "dummy", 10))
        );
    }
}
