use crate::{ComponentKey, ConstComponentKey, ConstPluginKey, PluginKey};
use hrafnix_message::message::Message;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt::Display;

/// Builds the catalog key for a category label shared across plugins.
fn category_translation_key(category: &str) -> String {
    format!("palette_category_{category}")
}

/// A compile-time palette category scoped to a plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstPaletteCategoryKey {
    /// Plugin that owns the palette category.
    plugin: ConstPluginKey,
    /// Validated category identifier within the plugin.
    category: ConstComponentKey,
}

impl ConstPaletteCategoryKey {
    /// Creates a key from a plugin and a category using the same identifier syntax as components.
    #[must_use]
    pub const fn new(plugin: ConstPluginKey, category: ConstComponentKey) -> Self {
        Self { plugin, category }
    }

    /// Returns the plugin identifier.
    #[must_use]
    pub const fn plugin(&self) -> ConstPluginKey {
        self.plugin
    }

    /// Returns the category identifier within the plugin.
    #[must_use]
    pub const fn category(&self) -> &'static str {
        self.category.as_str()
    }

    /// Returns the translation catalog key for the category label.
    ///
    /// Plugins with the same category identifier share the label.
    #[must_use]
    pub fn translation_key(&self) -> String {
        category_translation_key(self.category())
    }
}

impl Display for ConstPaletteCategoryKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.plugin, self.category)
    }
}

/// A runtime palette category identifier, independent of component lookup and versioning.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaletteCategoryKey {
    /// Plugin that owns the palette category.
    plugin: PluginKey,
    /// Validated category identifier within the plugin.
    category: ComponentKey,
}

impl PaletteCategoryKey {
    /// Creates a key by validating the category identifier within a plugin.
    ///
    /// # Errors
    ///
    /// Returns a localized identifier error if the category is invalid.
    pub fn new(plugin: PluginKey, category: ShareableString) -> Result<Self, Message> {
        Ok(Self {
            plugin,
            category: ComponentKey::new(category)?,
        })
    }

    /// Returns the plugin identifier.
    #[must_use]
    pub const fn plugin(&self) -> &PluginKey {
        &self.plugin
    }

    /// Returns the category identifier within the plugin.
    #[must_use]
    pub fn category(&self) -> &str {
        self.category.as_str()
    }

    /// Returns the translation catalog key for the category label.
    ///
    /// Plugins with the same category identifier share the label.
    #[must_use]
    pub fn translation_key(&self) -> String {
        category_translation_key(self.category())
    }

    /// Returns the BLAKE3 hash of the complete identifier.
    #[must_use]
    pub fn current_blake3_hash(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"PaletteCategoryKey");
        hasher.update(&self.plugin.current_blake3_hash());
        hasher.update(&self.category.current_blake3_hash());
        *hasher.finalize().as_bytes()
    }

    /// Interns the identifiers in `store` without changing the key.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.plugin.launder(store);
        self.category.launder(store);
    }
}

impl Display for PaletteCategoryKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.plugin, self.category)
    }
}

impl From<ConstPaletteCategoryKey> for PaletteCategoryKey {
    fn from(value: ConstPaletteCategoryKey) -> Self {
        Self {
            plugin: value.plugin.into(),
            category: value.category.into(),
        }
    }
}

impl From<&ConstPaletteCategoryKey> for PaletteCategoryKey {
    fn from(value: &ConstPaletteCategoryKey) -> Self {
        (*value).into()
    }
}

impl PartialEq<ConstPaletteCategoryKey> for PaletteCategoryKey {
    fn eq(&self, other: &ConstPaletteCategoryKey) -> bool {
        self.plugin == other.plugin && self.category == other.category
    }
}

impl PartialEq<PaletteCategoryKey> for ConstPaletteCategoryKey {
    fn eq(&self, other: &PaletteCategoryKey) -> bool {
        other == self
    }
}

/// Builds a compile-time palette category key from a plugin and a category.
///
/// ```
/// use hrafnix_keys::{PaletteCategoryKey, palette_category_key};
/// let key: PaletteCategoryKey = palette_category_key!("signal", "logic").into();
/// assert_eq!(key.to_string(), "signal.logic");
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::palette_category_key!("Signal", "logic");
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::palette_category_key!("signal", "invalid/category");
/// ```
#[macro_export]
macro_rules! palette_category_key {
    ($plugin:expr, $category:expr $(,)?) => {
        const {
            $crate::ConstPaletteCategoryKey::new(
                $crate::plugin_key!($plugin),
                $crate::component_key!($category),
            )
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_key;

    #[test]
    fn category_identity_is_scoped_to_the_plugin() {
        let key = palette_category_key!("signal", "sources");
        let mut runtime =
            PaletteCategoryKey::new(plugin_key!("signal").into(), "sources".into()).unwrap();
        assert_eq!(PaletteCategoryKey::from(key), runtime);
        assert_eq!(runtime, key);
        assert_eq!(runtime.category(), "sources");
        assert_eq!(runtime.to_string(), "signal.sources");
        assert_eq!(runtime.translation_key(), "palette_category_sources");
        assert_eq!(runtime.translation_key(), key.translation_key());
        assert_ne!(runtime, palette_category_key!("electric", "sources"));
        assert!(PaletteCategoryKey::new(plugin_key!("signal").into(), "bad/key".into()).is_err());

        let hash = runtime.current_blake3_hash();
        runtime.launder(&SharedStringStore::new());
        assert_eq!(runtime, key);
        assert_eq!(runtime.current_blake3_hash(), hash);
    }
}
