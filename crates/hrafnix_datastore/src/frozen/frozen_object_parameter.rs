use crate::definition::{ItemDefinitionType, ParameterObjectDefinition};
use crate::editable::ParameterObjectEditable;
use crate::frozen::{
    FileFrozen, ItemFrozen, MapFrozen, StringFrozen, TableFrozen, TableWithUnitsFrozen, UnitFrozen,
};
use crate::traits::{ObjectFrozen, TreePrint};
use hrafnix_keys::parameter_key::ParameterKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

/// Represents a set of items for an object in the frozen data.
#[derive(Debug, Clone)]
pub struct ParameterObjectFrozen {
    /// The definition of the object.
    definition: ParameterObjectDefinition,
    /// The items of the object.
    items: BTreeMap<ParameterKey, ItemFrozen>,
    /// The pre-calculated BLAKE3 hash of the object's content.
    hash: [u8; 32],
}

impl ParameterObjectFrozen {
    /// Creates a new `ParameterObjectFrozen` with a definition.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new(definition: ParameterObjectDefinition) -> Self {
        let mut items = BTreeMap::new();
        for (item_key, item_definition_type) in definition.iter() {
            let key = item_key.clone();
            match item_definition_type {
                ItemDefinitionType::Boolean(boolean_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Boolean(crate::frozen::BooleanFrozen::new(boolean_def.clone())),
                    );
                }
                ItemDefinitionType::Choice(choice_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Choice(crate::frozen::ChoiceFrozen::new(choice_def.clone())),
                    );
                }
                ItemDefinitionType::File(file_def) => {
                    items.insert(key, ItemFrozen::File(FileFrozen::new(file_def.clone())));
                }
                ItemDefinitionType::Folder(folder_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Folder(crate::frozen::FolderFrozen::new(folder_def.clone())),
                    );
                }
                ItemDefinitionType::Integer(integer_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Integer(crate::frozen::IntegerFrozen::new(integer_def.clone())),
                    );
                }
                ItemDefinitionType::Map(map_def) => {
                    items.insert(key, ItemFrozen::Map(MapFrozen::new(map_def.clone())));
                }
                ItemDefinitionType::Number(number_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Number(crate::frozen::NumberFrozen::new(number_def.clone())),
                    );
                }
                ItemDefinitionType::NumberWithUnits(number_with_units_def) => {
                    items.insert(
                        key,
                        ItemFrozen::NumberWithUnits(crate::frozen::NumberWithUnitsFrozen::new(
                            number_with_units_def.clone(),
                        )),
                    );
                }
                ItemDefinitionType::String(basic_def) => {
                    items.insert(
                        key,
                        ItemFrozen::String(StringFrozen::new(basic_def.clone())),
                    );
                }
                ItemDefinitionType::Table(table_def) => {
                    items.insert(key, ItemFrozen::Table(TableFrozen::new(table_def.clone())));
                }
                ItemDefinitionType::TableWithUnits(table_with_units_def) => {
                    items.insert(
                        key,
                        ItemFrozen::TableWithUnits(TableWithUnitsFrozen::new(
                            table_with_units_def.clone(),
                        )),
                    );
                }
                ItemDefinitionType::Unit(unit_def) => {
                    items.insert(key, ItemFrozen::Unit(UnitFrozen::new(unit_def.clone())));
                }
                ItemDefinitionType::Tab(tab_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Tab(crate::frozen::TabFrozen::new(tab_def.clone())),
                    );
                }
                ItemDefinitionType::Separator(separator_def) => {
                    items.insert(
                        key,
                        ItemFrozen::Separator(crate::frozen::SeparatorFrozen::new(
                            separator_def.clone(),
                        )),
                    );
                }
            }
        }

        let mut s = Self {
            definition,
            items,
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }

    /// Creates a new `ParameterObjectFrozen` that keeps `definition`, including its item order.
    ///
    /// The definition is not rebuilt from the items.
    ///
    /// # Errors
    ///
    /// Returns a schema-mismatch error unless `items` holds exactly one item for each defined
    /// key and every item's definition equals the corresponding item definition.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new_with_items(
        definition: ParameterObjectDefinition,
        items: BTreeMap<ParameterKey, ItemFrozen>,
    ) -> Result<Self, Message> {
        let matches = items.len() == definition.count()
            && definition.iter().all(|(key, item_definition)| {
                items
                    .get(key)
                    .is_some_and(|item| item.definition() == *item_definition)
            });
        if !matches {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_schema_mismatch",
            )
            .build());
        }
        let mut s = Self {
            definition,
            items,
            hash: [0u8; 32],
        };
        s.update_hash();
        Ok(s)
    }

    /// Creates a new `ParameterObjectFrozen` from a given `ParameterObjectEditable` value.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new_from_editable(editable_object: &ParameterObjectEditable) -> Self {
        let definition = editable_object.definition().clone();
        let items = editable_object
            .iter()
            .map(|(key, value)| (key.clone(), value.freeze()))
            .collect();
        let mut s = Self {
            definition,
            items,
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }

    /// Converts the current `ParameterObjectFrozen` instance into a `ParameterObjectEditable` instance.
    #[must_use]
    pub fn thaw(&self) -> ParameterObjectEditable {
        ParameterObjectEditable::new_from_frozen(self)
    }

    /// Recomputes and stores the BLAKE3 hash of all items in this parameter object.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn update_hash(&mut self) {
        let mut h = blake3::Hasher::new();

        h.update(&[0x01]);
        h.update(b"ParameterObject");

        h.update(
            &u64::try_from(self.items.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );

        for (key, item) in &self.items {
            h.update(&key.current_blake3_hash());
            h.update(&item.hash());
        }

        let digest = h.finalize();
        self.hash = *digest.as_bytes();
    }

    /// Returns the pre-calculated BLAKE3 hash of the object.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    /// Returns a reference to the parameter with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemFrozen> {
        self.items.get(key.as_ref())
    }

    /// Returns `true` if the object contains a parameter with the specified key.
    pub fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.items.contains_key(key.as_ref())
    }

    /// Returns the number of parameters in the object.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the object contains no parameters.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns an iterator over the keys in definition order.
    pub fn keys(&self) -> impl Iterator<Item = &ParameterKey> {
        self.definition.keys()
    }

    /// Returns an iterator over the key-parameter pairs in the object.
    pub fn iter(&self) -> impl Iterator<Item = (&ParameterKey, &ItemFrozen)> {
        self.items.iter()
    }

    /// Returns an iterator over the key-item pairs in definition order.
    pub fn ordered_iter(&self) -> impl Iterator<Item = (&ParameterKey, &ItemFrozen)> {
        self.definition
            .keys()
            .filter_map(|key| self.items.get(key).map(|item| (key, item)))
    }

    /// Returns a reference to the object definition.
    #[must_use]
    pub const fn definition(&self) -> &ParameterObjectDefinition {
        &self.definition
    }

    /// Merges `other` into this `ParameterObjectFrozen` at the top level.
    ///
    /// Replaces items whose keys exist in both objects and whose definitions are merge compatible
    /// (see [`ItemDefinitionType::is_merge_compatible`]). Only values are copied; existing items
    /// keep their own definitions.
    /// Keys found in only one object and items with incompatible definitions are left unchanged.
    /// Map entries are replaced by `other`'s entries, rebuilt against the existing map definition.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn merge_from(&mut self, other: &Self) {
        let mut changed = false;
        for (key, item) in &other.items {
            if let Some(existing) = self.items.get_mut(key) {
                changed |= existing.update_value_from(item);
            }
        }

        if changed {
            self.update_hash();
        }
    }

    /// Interns all strings in `store` in place, preserving values, hashes, and ordering.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.definition.launder(store);
        self.items = std::mem::take(&mut self.items)
            .into_iter()
            .map(|(mut key, mut value)| {
                key.launder(store);
                value.launder(store);
                (key, value)
            })
            .collect();
    }
}

impl ObjectFrozen for ParameterObjectFrozen {
    fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemFrozen> {
        self.get(key)
    }

    fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.contains_key(key)
    }

    fn count(&self) -> usize {
        self.count()
    }

    fn hash(&self) -> [u8; 32] {
        self.hash()
    }
}

impl PartialEq for ParameterObjectFrozen {
    fn eq(&self, other: &Self) -> bool {
        self.items.len() == other.items.len()
            && self.hash == other.hash
            && self.definition == other.definition
            && self.items == other.items
    }
}

impl PartialEq<&ParameterObjectFrozen> for ParameterObjectFrozen {
    fn eq(&self, other: &&ParameterObjectFrozen) -> bool {
        self == *other
    }
}

impl PartialEq<ParameterObjectFrozen> for &ParameterObjectFrozen {
    fn eq(&self, other: &ParameterObjectFrozen) -> bool {
        *self == other
    }
}

impl TreePrint for ParameterObjectFrozen {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        _label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(f, "Parameter Object Frozen")?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut item_iter = self.ordered_iter().peekable();

        while let Some((key, item)) = item_iter.next() {
            let is_last = item_iter.peek().is_none();
            item.tree_print(f, key.as_str(), &child_prefix, is_last)?;
        }

        Ok(())
    }
}

impl std::fmt::Display for ParameterObjectFrozen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.tree_print(f, "", "", true)
    }
}
