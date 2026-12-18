use crate::definition::ItemDefinitionType;
use crate::traits::TreePrint;
use hrafnix_keys::parameter_key::ParameterKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Builder for creating a `ParameterObjectDefinition`.
#[derive(Debug, Clone, Default)]
pub struct ParameterObjectDefinitionBuilder {
    /// Keys in insertion order, used to preserve deterministic iteration.
    ordered_keys: Vec<ParameterKey>,
    /// Map of item definitions keyed by their parameter key.
    items: BTreeMap<ParameterKey, ItemDefinitionType>,
}

impl ParameterObjectDefinitionBuilder {
    /// Creates a new `ParameterObjectDefinitionBuilder`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ordered_keys: Vec::new(),
            items: BTreeMap::new(),
        }
    }

    /// Returns a new builder inherited from an existing `ParameterObjectDefinition`.
    ///
    /// This method will overwrite existing items with the same keys.
    /// Will keep the order of the existing keys and append new keys at the end.
    #[must_use]
    pub fn inherit(mut self, definition: &ParameterObjectDefinition) -> Self {
        for key in definition.items.keys() {
            if !self.items.contains_key(key) {
                self.ordered_keys.push(key.clone());
            }
        }

        self.items
            .extend(definition.items.iter().map(|(k, v)| (k.clone(), v.clone())));

        self
    }

    /// Returns a new builder inherited from an existing `ParameterObjectDefinition`,
    /// checking for conflicts.
    ///
    /// This method will overwrite existing items with the same keys.
    /// Will keep the order of the existing keys and append new keys at the end.
    ///
    /// # Errors
    ///
    /// Returns an error message if any key already exists in the builder.
    pub fn inherit_with_check(
        mut self,
        definition: &ParameterObjectDefinition,
    ) -> Result<Self, Message> {
        for key in definition.items.keys() {
            if self.items.contains_key(key) {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Datastore,
                    "datastore_key_conflict",
                )
                .with_param("key", key.as_str().to_string())
                .build());
            }
        }

        for key in definition.items.keys() {
            if !self.items.contains_key(key) {
                self.ordered_keys.push(key.clone());
            }
        }

        self.items
            .extend(definition.items.iter().map(|(k, v)| (k.clone(), v.clone())));

        Ok(self)
    }

    /// Returns a new builder inherited from another builder.
    ///
    /// This method will overwrite existing items with the same keys.
    /// Will keep the order of the existing keys and append new keys at the end.
    #[must_use]
    pub fn inherit_from_builder(mut self, builder: ParameterObjectDefinitionBuilder) -> Self {
        for key in builder.items.keys() {
            if !self.items.contains_key(key) {
                self.ordered_keys.push(key.clone());
            }
        }

        self.items.extend(builder.items);

        self
    }

    /// Returns a new builder inherited from another builder, checking for conflicts.
    ///
    /// This method will overwrite existing items with the same keys.
    /// Will keep the order of the existing keys and append new keys at the end.
    ///
    /// # Errors
    ///
    /// Returns an error message if any key already exists in the builder.
    pub fn inherit_from_builder_with_check(
        mut self,
        builder: ParameterObjectDefinitionBuilder,
    ) -> Result<Self, Message> {
        for key in builder.items.keys() {
            if self.items.contains_key(key) {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Datastore,
                    "datastore_key_conflict",
                )
                .with_param("key", key.as_str().to_string())
                .build());
            }
        }

        for key in builder.items.keys() {
            if !self.items.contains_key(key) {
                self.ordered_keys.push(key.clone());
            }
        }

        self.items.extend(builder.items);

        Ok(self)
    }

    /// Returns a new builder with the item inserted.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the key does not exist, it will be appended to the end of the ordered keys.
    #[must_use]
    pub fn with<K: Into<ParameterKey>, T: Into<ItemDefinitionType>>(
        mut self,
        key: K,
        parameter: T,
    ) -> Self {
        self.insert(key, parameter.into());
        self
    }

    /// Inserts an item into the current builder.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the key does not exist, it will be appended to the end of the ordered keys.
    pub fn insert<K: Into<ParameterKey>, T: Into<ItemDefinitionType>>(
        &mut self,
        key: K,
        parameter: T,
    ) {
        let key = key.into();

        if !self.items.contains_key(&key) {
            self.ordered_keys.push(key.clone());
        }

        self.items.insert(key, parameter.into());
    }

    /// Returns a new builder with the item inserted at the specified index.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the key already exists, its previous position is removed before
    /// inserting it at the requested index. The index is clamped to the
    /// current number of keys.
    #[must_use]
    pub fn with_at<K: Into<ParameterKey>, T: Into<ItemDefinitionType>>(
        mut self,
        index: usize,
        key: K,
        parameter: T,
    ) -> Self {
        self.insert_at(index, key, parameter);
        self
    }

    /// Inserts an item into the current builder at the specified index.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the key already exists, its previous position is removed before
    /// inserting it at the requested index. The index is clamped to the
    /// current number of keys.
    pub fn insert_at<K: Into<ParameterKey>, T: Into<ItemDefinitionType>>(
        &mut self,
        index: usize,
        key: K,
        parameter: T,
    ) {
        let key = key.into();

        if let Some(pos) = self.ordered_keys.iter().position(|k| k == &key) {
            self.ordered_keys.remove(pos);
        }

        let index = index.min(self.ordered_keys.len());
        self.ordered_keys.insert(index, key.clone());

        self.items.insert(key, parameter.into());
    }

    /// Returns a new builder with the item inserted before the reference key.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the reference key does not exist, the item is appended to the end
    /// of the ordered keys.
    #[must_use]
    pub fn with_before<
        R: Into<ParameterKey>,
        K: Into<ParameterKey>,
        T: Into<ItemDefinitionType>,
    >(
        mut self,
        reference: R,
        key: K,
        parameter: T,
    ) -> Self {
        self.insert_before(reference, key, parameter);
        self
    }

    /// Inserts an item into the current builder before the reference key.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the reference key does not exist, the item is appended to the end
    /// of the ordered keys.
    pub fn insert_before<
        R: Into<ParameterKey>,
        K: Into<ParameterKey>,
        T: Into<ItemDefinitionType>,
    >(
        &mut self,
        reference: R,
        key: K,
        parameter: T,
    ) {
        let reference = reference.into();
        let index = self
            .ordered_keys
            .iter()
            .position(|k| k == &reference)
            .unwrap_or(self.ordered_keys.len());

        self.insert_at(index, key, parameter);
    }

    /// Returns a new builder with the item inserted after the reference key.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the reference key does not exist, the item is appended to the end
    /// of the ordered keys.
    #[must_use]
    pub fn with_after<R: Into<ParameterKey>, K: Into<ParameterKey>, T: Into<ItemDefinitionType>>(
        mut self,
        reference: R,
        key: K,
        parameter: T,
    ) -> Self {
        self.insert_after(reference, key, parameter);
        self
    }

    /// Inserts an item into the current builder after the reference key.
    ///
    /// This method will overwrite existing items with the same keys.
    /// If the reference key does not exist, the item is appended to the end
    /// of the ordered keys.
    pub fn insert_after<
        R: Into<ParameterKey>,
        K: Into<ParameterKey>,
        T: Into<ItemDefinitionType>,
    >(
        &mut self,
        reference: R,
        key: K,
        parameter: T,
    ) {
        let reference = reference.into();
        let index = self
            .ordered_keys
            .iter()
            .position(|k| k == &reference)
            .map_or(self.ordered_keys.len(), |pos| pos.saturating_add(1));

        self.insert_at(index, key, parameter);
    }

    /// Returns a new builder with the item removed.
    #[must_use]
    pub fn without<S: Into<ShareableString>>(mut self, key: S) -> Self {
        self.remove(key);
        self
    }

    /// Removes an item from the current builder.
    pub fn remove<S: Into<ShareableString>>(&mut self, key: S) {
        let key = key.into();
        self.ordered_keys.retain(|k| k != &key);
        self.items.remove(&key);
    }

    /// Builds the `ParameterObjectDefinition`.
    #[must_use]
    pub fn finish(self) -> ParameterObjectDefinition {
        let mut s = ParameterObjectDefinition {
            ordered_keys: self.ordered_keys,
            items: Arc::new(self.items),
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }
}

/// Definition for an object, which is a collection of named parameters.
#[derive(Debug, Clone)]
pub struct ParameterObjectDefinition {
    /// Keys in insertion order, used to preserve deterministic iteration.
    ordered_keys: Vec<ParameterKey>,
    /// Map of item definitions keyed by their parameter key.
    items: Arc<BTreeMap<ParameterKey, ItemDefinitionType>>,
    /// Pre-computed BLAKE3 hash of this definition.
    hash: [u8; 32],
}

impl Default for ParameterObjectDefinition {
    fn default() -> Self {
        Self::builder().finish()
    }
}

impl ParameterObjectDefinition {
    /// Computes and stores the BLAKE3 hash of this definition.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn update_hash(&mut self) {
        debug_assert_eq!(self.ordered_keys.len(), self.items.len());
        debug_assert!(
            self.ordered_keys
                .iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .eq(self.items.keys()),
            "ordered parameter keys must contain every item key exactly once",
        );
        let mut h = blake3::Hasher::new();

        h.update(&[0x01]);
        h.update(b"ParameterObjectDefinition");
        h.update(
            &u64::try_from(self.ordered_keys.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        for (key, item) in self.iter() {
            h.update(&key.current_blake3_hash());
            h.update(&item.hash());
        }

        self.hash = *h.finalize().as_bytes();
    }

    /// Returns the pre-calculated BLAKE3 hash of the definition.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }
    /// Returns a new `ParameterObjectDefinitionBuilder`.
    #[must_use]
    pub const fn builder() -> ParameterObjectDefinitionBuilder {
        ParameterObjectDefinitionBuilder::new()
    }

    /// Returns a new `ParameterObjectDefinitionBuilder` initialized with the items of this definition.
    ///
    /// The new builder will have a copy of the current items.
    #[must_use]
    pub fn inherit(&self) -> ParameterObjectDefinitionBuilder {
        ParameterObjectDefinitionBuilder {
            ordered_keys: self.ordered_keys.clone(),
            items: BTreeMap::clone(&self.items),
        }
    }

    /// Returns the number of items in the object.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns true if the object contains an item with the specified key.
    pub fn contains<S: Into<ShareableString>>(&self, key: S) -> bool {
        self.items.contains_key(&key.into())
    }

    /// Returns true if the object contains an item with the specified key string.
    #[must_use]
    pub fn contains_str(&self, key: &str) -> bool {
        self.items.contains_key(key)
    }

    /// Returns a reference to the item definition for the specified key.
    pub fn get<S: Into<ShareableString>>(&self, key: S) -> Option<&ItemDefinitionType> {
        self.items.get(&key.into())
    }

    /// Returns a reference to the item definition for the specified key string.
    #[must_use]
    pub fn get_str(&self, key: &str) -> Option<&ItemDefinitionType> {
        self.items.get(key)
    }

    /// Returns an iterator over the keys of the items.
    pub fn keys(&self) -> impl Iterator<Item = &ParameterKey> {
        self.ordered_keys.iter()
    }

    /// Returns an iterator over the item definitions.
    pub fn iter(&self) -> impl Iterator<Item = (&ParameterKey, &ItemDefinitionType)> {
        self.ordered_keys
            .iter()
            .filter_map(move |k| self.items.get(k).map(|v| (k, v)))
    }

    /// Interns all strings in `store` in place, preserving values, hashes, and ordering.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn launder(&mut self, store: &SharedStringStore) {
        for value in &mut self.ordered_keys {
            value.launder(store);
        }
        let items = Arc::make_mut(&mut self.items);
        *items = std::mem::take(items)
            .into_iter()
            .map(|(mut key, mut value)| {
                key.launder(store);
                value.launder(store);
                (key, value)
            })
            .collect();
    }
}

impl PartialEq for ParameterObjectDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
            && self.ordered_keys == other.ordered_keys
            && self.items == other.items
    }
}

impl PartialEq<&ParameterObjectDefinition> for ParameterObjectDefinition {
    fn eq(&self, other: &&ParameterObjectDefinition) -> bool {
        self == *other
    }
}

impl PartialEq<ParameterObjectDefinition> for &ParameterObjectDefinition {
    fn eq(&self, other: &ParameterObjectDefinition) -> bool {
        *self == other
    }
}

impl TreePrint for ParameterObjectDefinition {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        _label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(f, "Parameter Object Definition")?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut item_iter = self.ordered_keys.iter().peekable();

        while let Some(key) = item_iter.next() {
            let is_last = item_iter.peek().is_none();
            if let Some(item) = self.items.get(key) {
                item.tree_print(f, key.as_str(), &child_prefix, is_last)?;
            }
        }

        Ok(())
    }
}

impl std::fmt::Display for ParameterObjectDefinition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.tree_print(f, "", "", true)
    }
}
