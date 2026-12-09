use crate::{ComponentKey, ConstComponentKey, ConstPluginKey, PluginKey};
use hrafnix_shareable_string::SharedStringStore;
use std::fmt::Display;

/// A compile-time built-in component identifier: plugin, component key, and version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstBuiltinComponentKey {
    /// Plugin supplying the component.
    plugin: ConstPluginKey,
    /// Component identifier within the plugin.
    component_key: ConstComponentKey,
    /// Built-in component version.
    version: u32,
}

impl ConstBuiltinComponentKey {
    /// Creates an identifier from validated compile-time keys and a version.
    #[must_use]
    pub const fn new(
        plugin: ConstPluginKey,
        component_key: ConstComponentKey,
        version: u32,
    ) -> Self {
        Self {
            plugin,
            component_key,
            version,
        }
    }

    /// Returns the plugin identifier.
    #[must_use]
    pub const fn plugin(&self) -> ConstPluginKey {
        self.plugin
    }

    /// Returns the component identifier within the plugin.
    #[must_use]
    pub const fn component_key(&self) -> ConstComponentKey {
        self.component_key
    }

    /// Returns the built-in component version.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }
}

impl Display for ConstBuiltinComponentKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}@{}", self.plugin, self.component_key, self.version)
    }
}

/// A built-in component identifier containing validated keys and a `u32` version.
///
/// Display uses `plugin.component_key@version`. All three fields contribute to
/// equality, ordering, and hashing. Laundering preserves the identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BuiltinComponentKey {
    /// Plugin supplying the component.
    plugin: PluginKey,
    /// Component identifier within the plugin.
    component_key: ComponentKey,
    /// Built-in component version.
    version: u32,
}

impl BuiltinComponentKey {
    /// Creates an identifier from validated runtime keys and a version.
    #[must_use]
    pub const fn new(plugin: PluginKey, component_key: ComponentKey, version: u32) -> Self {
        Self {
            plugin,
            component_key,
            version,
        }
    }

    /// Returns the plugin identifier.
    #[must_use]
    pub const fn plugin(&self) -> &PluginKey {
        &self.plugin
    }

    /// Returns the component identifier within the plugin.
    #[must_use]
    pub const fn component_key(&self) -> &ComponentKey {
        &self.component_key
    }

    /// Returns the built-in component version.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Returns the BLAKE3 hash of the complete identifier.
    #[must_use]
    pub fn current_blake3_hash(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"BuiltinComponentKey");
        hasher.update(&self.plugin.current_blake3_hash());
        hasher.update(&self.component_key.current_blake3_hash());
        hasher.update(&self.version.to_le_bytes());
        *hasher.finalize().as_bytes()
    }

    /// Interns both identifiers in `store`, preserving their contents and hashes.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.plugin.launder(store);
        self.component_key.launder(store);
    }
}

impl Display for BuiltinComponentKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}@{}", self.plugin, self.component_key, self.version)
    }
}

impl From<ConstBuiltinComponentKey> for BuiltinComponentKey {
    fn from(value: ConstBuiltinComponentKey) -> Self {
        Self::new(
            value.plugin.into(),
            value.component_key.into(),
            value.version,
        )
    }
}

impl From<&ConstBuiltinComponentKey> for BuiltinComponentKey {
    fn from(value: &ConstBuiltinComponentKey) -> Self {
        (*value).into()
    }
}

impl PartialEq<ConstBuiltinComponentKey> for BuiltinComponentKey {
    fn eq(&self, other: &ConstBuiltinComponentKey) -> bool {
        self.plugin == other.plugin
            && self.component_key == other.component_key
            && self.version == other.version
    }
}

impl PartialEq<BuiltinComponentKey> for ConstBuiltinComponentKey {
    fn eq(&self, other: &BuiltinComponentKey) -> bool {
        other == self
    }
}

impl PartialOrd<ConstBuiltinComponentKey> for BuiltinComponentKey {
    fn partial_cmp(&self, other: &ConstBuiltinComponentKey) -> Option<std::cmp::Ordering> {
        Some(
            self.plugin
                .as_str()
                .cmp(other.plugin.as_str())
                .then_with(|| {
                    self.component_key
                        .as_str()
                        .cmp(other.component_key.as_str())
                })
                .then_with(|| self.version.cmp(&other.version)),
        )
    }
}

impl PartialOrd<BuiltinComponentKey> for ConstBuiltinComponentKey {
    fn partial_cmp(&self, other: &BuiltinComponentKey) -> Option<std::cmp::Ordering> {
        other.partial_cmp(self).map(std::cmp::Ordering::reverse)
    }
}

/// Creates a compile-time built-in component key from plugin and component
/// literals and a `u32` version.
///
/// ```
/// use hrafnix_keys::{BuiltinComponentKey, ConstBuiltinComponentKey, builtin_component_key};
/// const KEY: ConstBuiltinComponentKey = builtin_component_key!("builtin", "clock", 1);
/// let key: BuiltinComponentKey = KEY.into();
/// assert_eq!(key.plugin().as_str(), "builtin");
/// assert_eq!(key.component_key().as_str(), "clock");
/// assert_eq!(key.version(), 1);
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::builtin_component_key!("Invalid", "clock", 1);
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::builtin_component_key!("builtin", "a_clock", 1);
/// ```
///
/// ```compile_fail
/// let _ = hrafnix_keys::builtin_component_key!("builtin", "clock", 4294967296_u64);
/// ```
#[macro_export]
macro_rules! builtin_component_key {
    ($plugin:expr, $component_key:expr, $version:expr $(,)?) => {
        const {
            $crate::builtin_component_key::ConstBuiltinComponentKey::new(
                $crate::plugin_key!($plugin),
                $crate::component_key!($component_key),
                $version,
            )
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{component_key, plugin_key};

    #[test]
    fn constructors_getters_and_conversions() {
        const KEY: ConstBuiltinComponentKey = builtin_component_key!("builtin", "clock", u32::MAX);
        const TYPED: ConstBuiltinComponentKey = ConstBuiltinComponentKey::new(
            plugin_key!("builtin"),
            component_key!("clock"),
            u32::MAX,
        );
        assert_eq!(KEY, TYPED);
        assert_eq!(KEY.plugin(), plugin_key!("builtin"));
        assert_eq!(KEY.component_key(), component_key!("clock"));
        assert_eq!(KEY.version(), u32::MAX);
        let key: BuiltinComponentKey = KEY.into();
        assert_eq!(key, BuiltinComponentKey::from(&KEY));
        assert_eq!(
            key,
            BuiltinComponentKey::new(
                PluginKey::new("builtin".into()).unwrap(),
                ComponentKey::new("clock".into()).unwrap(),
                u32::MAX,
            )
        );
        assert_eq!(key.plugin().as_str(), "builtin");
        assert_eq!(key.component_key().as_str(), "clock");
        assert_eq!(key.version(), u32::MAX);
        assert_eq!(format!("{KEY}"), "builtin.clock@4294967295");
        assert_eq!(format!("{key}"), format!("{KEY}"));
    }

    #[test]
    fn every_field_contributes_to_identity_ordering_and_hashes() {
        let base = builtin_component_key!("builtin", "clock", 0);
        let key: BuiltinComponentKey = base.into();
        assert_eq!(key, base);
        assert_eq!(base, key);
        assert_eq!(key.partial_cmp(&base), Some(std::cmp::Ordering::Equal));
        assert_eq!(base.partial_cmp(&key), Some(std::cmp::Ordering::Equal));
        let mut set = std::collections::HashSet::new();
        set.insert(key.clone());
        for other in [
            builtin_component_key!("other", "clock", 0),
            builtin_component_key!("builtin", "other", 0),
            builtin_component_key!("builtin", "clock", 1),
            builtin_component_key!("builtin", "clock", u32::MAX),
        ] {
            let runtime: BuiltinComponentKey = other.into();
            assert_ne!(base, other);
            assert_ne!(key, runtime);
            assert!(base < other);
            assert!(key < other);
            assert!(base < runtime);
            assert!(key < runtime);
            assert_ne!(key.current_blake3_hash(), runtime.current_blake3_hash());
            assert!(set.insert(runtime));
        }
        assert_eq!(set.len(), 5);
        let left: BuiltinComponentKey = builtin_component_key!("ab", "c", 1).into();
        let right: BuiltinComponentKey = builtin_component_key!("a", "bc", 1).into();
        assert_ne!(left.current_blake3_hash(), right.current_blake3_hash());
    }

    #[test]
    fn laundering_interns_both_keys_without_changing_identity() {
        let store = SharedStringStore::new();
        let plugin = store.get("builtin");
        let component = store.get("clock");
        let mut key = BuiltinComponentKey::new(
            PluginKey::new("builtin".into()).unwrap(),
            ComponentKey::new("clock".into()).unwrap(),
            1,
        );
        let original = key.clone();
        let hash = key.current_blake3_hash();
        assert!(!key.plugin().as_shareable_string().ptr_eq(&plugin));
        assert!(!key.component_key().as_shareable_string().ptr_eq(&component));
        for _ in 0..2 {
            key.launder(&store);
            assert_eq!(key, original);
            assert_eq!(key.current_blake3_hash(), hash);
            assert!(key.plugin().as_shareable_string().ptr_eq(&plugin));
            assert!(key.component_key().as_shareable_string().ptr_eq(&component));
        }
        assert!(!original.plugin().as_shareable_string().ptr_eq(&plugin));
        assert!(
            !original
                .component_key()
                .as_shareable_string()
                .ptr_eq(&component)
        );
    }
}
