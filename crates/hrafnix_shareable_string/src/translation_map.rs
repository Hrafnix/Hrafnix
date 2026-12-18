use crate::{ShareableString, SharedStringStore};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::hash::RandomState;
use std::sync::Arc;

/// A thread-safe map for storing translations of `ShareableString`s.
#[derive(Debug, Clone)]
pub struct SharedStringTranslationMap {
    /// The interning store used to deduplicate all keys, languages, and translations.
    store: SharedStringStore,
    /// Language code used when the requested language has no translation entry.
    fallback_language: ShareableString,
    /// Map from translation key to a per-language translation table, shared across clones.
    data: Arc<RwLock<HashMap<ShareableString, HashMap<ShareableString, ShareableString>>>>,
}

impl SharedStringTranslationMap {
    /// Creates a new `SharedStringTranslationMap` with the given fallback language being "en".
    #[must_use]
    pub fn new() -> Self {
        let store = SharedStringStore::new();
        let fallback_language = store.launder("en");

        Self {
            store,
            fallback_language,
            data: Arc::new(RwLock::new(HashMap::default())),
        }
    }

    /// Creates a new `SharedStringTranslationMap` with the given `SharedStringStore`.
    pub fn new_with_data<L>(store: SharedStringStore, fallback_language: L) -> Self
    where
        L: Into<ShareableString> + AsRef<str>,
    {
        let fallback_language = store.launder(fallback_language);

        Self {
            store,
            fallback_language,
            data: Arc::new(RwLock::new(HashMap::default())),
        }
    }

    /// Returns the translation for the given key and language if it exists.
    /// Will use the fallback language if the specified language is not found.
    /// If parameters are provided, they will be used to replace placeholders
    /// in the translation in a single pass.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn get_translation<K, L>(
        &self,
        key: K,
        language: L,
        params: Option<&HashMap<ShareableString, ShareableString>>,
    ) -> Option<ShareableString>
    where
        K: AsRef<str>,
        L: AsRef<str>,
    {
        // Look up the translation for the given key and language, falling back to the default language if necessary.
        let translation;
        {
            let read_lock = self.data.read();
            translation = read_lock.get(key.as_ref()).and_then(|translations| {
                translations
                    .get(language.as_ref())
                    .or_else(|| translations.get(self.fallback_language.as_ref()))
                    .cloned()
            })?;
        }

        // If no parameters are provided, return the translation as is.
        let Some(params) = params.filter(|p| !p.is_empty()) else {
            return Some(translation);
        };

        let mut remaining = translation.as_str();
        let mut rendered = String::with_capacity(remaining.len());
        let mut replaced = false;

        // Scan left to right for `%{param_name}` placeholders without re-scanning replacements.
        while let Some((before_open, after_open)) = remaining.split_once("%{") {
            let Some((param_name, after_close)) = after_open.split_once('}') else {
                // Unclosed `"%{"` with no matching `'}'`: stop and keep `remaining` verbatim.
                break;
            };

            rendered.push_str(before_open);
            if let Some(param_value) = params.get(param_name) {
                // Found a matching parameter: replace the placeholder with its value.
                rendered.push_str(param_value.as_str());
                replaced = true;
            } else {
                // Unknown placeholder: preserve the original `%{param_name}` text.
                rendered.push_str("%{");
                rendered.push_str(param_name);
                rendered.push('}');
            }
            remaining = after_close;
        }

        // If no replacements were made, return the original translation to avoid unnecessary string allocation.
        if !replaced {
            return Some(translation);
        }

        // Append any trailing text after the last placeholder (or unclosed `"%{"`).
        rendered.push_str(remaining);
        Some(self.store.launder(rendered))
    }

    /// Returns the number of translation keys in the map.
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.read().len()
    }

    /// Returns `true` if the map contains no translation keys.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.read().is_empty()
    }

    /// Returns `true` if the map contains the given translation key.
    #[must_use]
    pub fn contains_key<K>(&self, key: K) -> bool
    where
        K: AsRef<str>,
    {
        self.data.read().contains_key(key.as_ref())
    }

    /// Returns the languages available for the given translation key.
    #[must_use]
    pub fn languages_for_key<K>(&self, key: K) -> Option<Vec<ShareableString>>
    where
        K: AsRef<str>,
    {
        self.data
            .read()
            .get(key.as_ref())
            .map(|translations| translations.keys().cloned().collect())
    }

    /// Returns the fallback language.
    #[must_use]
    pub const fn get_fallback_language(&self) -> &ShareableString {
        &self.fallback_language
    }

    /// Sets the translation for the given key and language.
    ///
    /// The key, language, and translation are automatically laundered into the map's store.
    pub fn set_translation<K, L, T>(&self, key: K, language: L, translation: T)
    where
        K: Into<ShareableString> + AsRef<str>,
        L: Into<ShareableString> + AsRef<str>,
        T: Into<ShareableString> + AsRef<str>,
    {
        let interned_key = self.store.launder(key);
        let interned_lang = self.store.launder(language);
        let interned_translation = self.store.launder(translation);
        let mut write_lock = self.data.write();
        write_lock
            .entry(interned_key)
            .or_default()
            .insert(interned_lang, interned_translation);
    }

    /// Sets all translations for a given key.
    ///
    /// The key and all languages/translations in the data map are automatically laundered into the map's store.
    pub fn set_translation_key<K, K2, V2>(&self, key: K, data: HashMap<K2, V2>)
    where
        K: Into<ShareableString> + AsRef<str>,
        K2: Into<ShareableString> + AsRef<str>,
        V2: Into<ShareableString> + AsRef<str>,
    {
        let interned_key = self.store.launder(key);
        let mut interned_data =
            HashMap::with_capacity_and_hasher(data.len(), RandomState::default());
        for (lang, translation) in data {
            let interned_lang = self.store.launder(lang);
            let interned_translation = self.store.launder(translation);
            interned_data.insert(interned_lang, interned_translation);
        }
        let mut write_lock = self.data.write();
        write_lock.insert(interned_key, interned_data);
    }

    /// Merges another `SharedStringTranslationMap` into the current map.
    ///
    /// For each key-value pair in the provided map's data, it sets the key and its
    /// respective translations into the current map. The operation launders all keys
    /// and translations into the current map's store.
    pub fn insert_translation_map(&mut self, translation_map: &Self) {
        let read_lock = translation_map.data.read();
        for (key, translations) in read_lock.iter() {
            self.set_translation_key(key.clone(), translations.clone());
        }
    }
}

impl Default for SharedStringTranslationMap {
    fn default() -> Self {
        Self::new()
    }
}

/// A message that can be translated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslateMessage {
    /// The translation key identifying which message to look up.
    message_key: ShareableString,
    /// Named parameters substituted into the translated string at runtime.
    message_params: HashMap<ShareableString, ShareableString>,
}

impl TranslateMessage {
    /// Creates a new `TranslateMessage` with the given message key and parameters.
    #[must_use]
    pub const fn new(
        message_key: ShareableString,
        message_params: HashMap<ShareableString, ShareableString>,
    ) -> Self {
        TranslateMessage {
            message_key,
            message_params,
        }
    }

    /// Returns a reference to the message key.
    #[must_use]
    pub const fn message_key(&self) -> &ShareableString {
        &self.message_key
    }

    /// Returns a reference to the message parameters.
    #[must_use]
    pub const fn message_params(&self) -> &HashMap<ShareableString, ShareableString> {
        &self.message_params
    }

    /// Returns the translation key and parameters without cloning them.
    #[must_use]
    pub fn into_parts(self) -> (ShareableString, HashMap<ShareableString, ShareableString>) {
        (self.message_key, self.message_params)
    }

    /// Translates the message using the given translation map and language.
    #[must_use]
    pub fn translate<L>(
        &self,
        translation_map: &SharedStringTranslationMap,
        language: L,
    ) -> Option<ShareableString>
    where
        L: AsRef<str>,
    {
        translation_map.get_translation(&self.message_key, language, Some(&self.message_params))
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.message_key = store.launder(&self.message_key);
        self.message_params = std::mem::take(&mut self.message_params)
            .into_iter()
            .map(|(key, value)| (store.launder(key), store.launder(value)))
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translation_map_auto_launder() {
        let store = SharedStringStore::new();
        let map = SharedStringTranslationMap::new_with_data(store, "en");

        // Create strings that are NOT in the map's store
        let key = "key";
        let lang = "en";
        let translation = "hello";

        // Assert they are NOT in the store initially
        assert!(!map.store.contains("key"));
        assert!(map.store.contains("en")); // Fallback language is already in the store
        assert!(!map.store.contains("hello"));

        map.set_translation(key, lang, translation);

        // Now they should be in the store because set_translation launders
        assert!(map.store.contains("key"));
        assert!(map.store.contains("en"));
        assert!(map.store.contains("hello"));

        // And the data in the map should be using the interned instances
        let interned_key = map.store.get("key");
        let interned_lang = map.store.get("en");
        let interned_translation = map.store.get("hello");

        let retrieved_translation = map.get_translation("key", "en", None).unwrap();

        assert!(Arc::ptr_eq(
            retrieved_translation.as_arc(),
            interned_translation.as_arc()
        ));

        // Verify the keys in the map are also interned
        let read_lock = map.data.read();
        let (k, v) = read_lock.get_key_value(&interned_key).unwrap();
        assert!(Arc::ptr_eq(k.as_arc(), interned_key.as_arc()));

        let (l, t) = v.get_key_value(&interned_lang).unwrap();
        assert!(Arc::ptr_eq(l.as_arc(), interned_lang.as_arc()));
        assert!(Arc::ptr_eq(t.as_arc(), interned_translation.as_arc()));
    }

    #[test]
    fn test_translation_with_params() {
        let map = SharedStringTranslationMap::new();

        map.set_translation("greeting", "en", "Hello, %{name}!");

        let mut params = HashMap::new();
        params.insert(map.store.launder("name"), map.store.launder("Junie"));

        // Retrieve with parameters
        let translation = map
            .get_translation("greeting", "en", Some(&params))
            .unwrap();
        assert_eq!(translation.as_str(), "Hello, Junie!");
    }

    #[test]
    fn test_translation_with_repeated_and_unknown_params() {
        let map = SharedStringTranslationMap::new();
        map.set_translation("greeting", "en", "%{name}%{name} / %{unknown} / %{}");
        let params = HashMap::from([
            (map.store.launder("name"), map.store.launder("Junie")),
            (map.store.launder(""), map.store.launder("empty")),
        ]);

        assert_eq!(
            map.get_translation("greeting", "fr", Some(&params))
                .unwrap()
                .as_str(),
            "JunieJunie / %{unknown} / empty"
        );
    }

    #[test]
    fn test_translation_param_values_are_literal() {
        let map = SharedStringTranslationMap::new();
        map.set_translation("message", "en", "%{first} / %{second}");
        let params = HashMap::from([
            (map.store.launder("first"), map.store.launder("%{second}")),
            (map.store.launder("second"), map.store.launder("%{first}")),
        ]);

        assert_eq!(
            map.get_translation("message", "en", Some(&params))
                .unwrap()
                .as_str(),
            "%{second} / %{first}"
        );
    }

    #[test]
    fn test_translation_placeholder_boundaries() {
        let map = SharedStringTranslationMap::new();
        let params = HashMap::from([
            (map.store.launder("name"), map.store.launder("Junie")),
            (map.store.launder("\u{540d}"), map.store.launder("\u{96ea}")),
        ]);

        for (input, expected) in [
            ("", ""),
            ("plain % text {name}", "plain % text {name}"),
            ("%{name} tail %{unfinished", "Junie tail %{unfinished"),
            ("%%{name}}", "%Junie}"),
            ("%{unknown %{name}}", "%{unknown %{name}}"),
            ("\u{00e9}%{\u{540d}}\u{00e9}", "\u{00e9}\u{96ea}\u{00e9}"),
        ] {
            map.set_translation("message", "en", input);
            assert_eq!(
                map.get_translation("message", "en", Some(&params))
                    .unwrap()
                    .as_str(),
                expected
            );
            assert_eq!(
                map.get_translation("message", "en", Some(&HashMap::new()))
                    .unwrap()
                    .as_str(),
                input
            );
            assert_eq!(
                map.get_translation("message", "en", None).unwrap().as_str(),
                input
            );
        }
    }

    #[test]
    fn test_translation_map_read_operations() {
        let map = SharedStringTranslationMap::new();

        assert_eq!(map.len(), 0);
        assert!(map.is_empty());
        assert!(!map.contains_key("greeting"));
        assert_eq!(map.languages_for_key("greeting"), None);

        map.set_translation("greeting", "en", "Hello");
        map.set_translation("greeting", "es", "Hola");
        map.set_translation("farewell", "en", "Goodbye");

        assert_eq!(map.len(), 2);
        assert!(!map.is_empty());
        assert!(map.contains_key("greeting"));

        let mut languages = map
            .languages_for_key("greeting")
            .expect("greeting should have languages");
        languages.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        assert_eq!(
            languages
                .iter()
                .map(ShareableString::as_str)
                .collect::<Vec<_>>(),
            ["en", "es"]
        );
    }
}
