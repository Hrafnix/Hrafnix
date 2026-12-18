use crate::definition::GlobalObjectDefinition;
use crate::editable::ItemEditable;
use crate::editable::editable_helper::{edit_object_items, edit_value};
use crate::frozen::GlobalObjectFrozen;
use crate::traits::{ObjectEditable, TreePrint};
use hrafnix_keys::global_key::GlobalKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use std::collections::BTreeMap;

/// Represents a set of items for an object in the editable data.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalObjectEditable {
    /// The definition of the object.
    definition: GlobalObjectDefinition,
    /// The items of the object.
    items: BTreeMap<GlobalKey, ItemEditable>,
}

impl GlobalObjectEditable {
    /// Creates a new `GlobalObjectEditable` from an `GlobalObjectFrozen`.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new_from_frozen(frozen_object: &GlobalObjectFrozen) -> Self {
        Self {
            definition: frozen_object.definition().clone(),
            items: frozen_object
                .iter()
                .map(|(key, value)| (key.clone(), ItemEditable::new_from_frozen(value)))
                .collect(),
        }
    }

    /// Creates a new `GlobalObjectFrozen` from this `GlobalObjectEditable`.
    #[must_use]
    pub fn freeze(&self) -> GlobalObjectFrozen {
        GlobalObjectFrozen::new_from_editable(self)
    }

    /// Returns a reference to the item with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemEditable> {
        self.items.get(key.as_ref())
    }

    /// Edits an item without changing its definition.
    ///
    /// # Errors
    ///
    /// Returns an error if the key is missing, the callback fails, or the item's
    /// definition changes. The item is left unchanged on error.
    pub fn edit_item(
        &mut self,
        key: impl AsRef<str>,
        edit: impl FnOnce(&mut ItemEditable) -> Result<(), Message>,
    ) -> Result<(), Message> {
        let item = self.items.get_mut(key.as_ref()).ok_or_else(|| {
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_key_not_found",
            )
            .build()
        })?;
        edit_value(item, edit, |before, after| {
            before.definition() == after.definition()
        })
    }

    /// Returns `true` if the object contains an item with the specified key.
    pub fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.items.contains_key(key.as_ref())
    }

    /// Returns the number of items in the object.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the object contains no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns an iterator over the keys in definition order.
    pub fn keys(&self) -> impl Iterator<Item = &GlobalKey> {
        self.definition.keys()
    }

    /// Returns an iterator over the key-item pairs in the object.
    pub fn iter(&self) -> impl Iterator<Item = (&GlobalKey, &ItemEditable)> {
        self.items.iter()
    }

    /// Edits each item in key order without changing its definition.
    ///
    /// # Errors
    ///
    /// Returns an error if a callback fails or changes an item's definition.
    /// No item edits are committed on error.
    pub fn edit_items(
        &mut self,
        edit: impl FnMut(&GlobalKey, &mut ItemEditable) -> Result<(), Message>,
    ) -> Result<(), Message> {
        edit_object_items(&mut self.items, edit)
    }

    /// Returns an iterator over the key-item pairs in definition order.
    pub fn ordered_iter(&self) -> impl Iterator<Item = (&GlobalKey, &ItemEditable)> {
        self.definition
            .keys()
            .filter_map(|key| self.items.get(key).map(|item| (key, item)))
    }

    /// Resets all items in this object to their definition defaults.
    pub fn reset_to_defaults(&mut self) {
        for item in self.items.values_mut() {
            item.reset_to_default();
        }
    }

    /// Returns a reference to the object definition.
    #[must_use]
    pub const fn definition(&self) -> &GlobalObjectDefinition {
        &self.definition
    }
}

impl ObjectEditable for GlobalObjectEditable {
    /// Returns a reference to the item with the specified key if it exists.
    fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemEditable> {
        self.get(key)
    }

    /// Edits the item with the specified key without changing its definition.
    fn edit_item<S: AsRef<str>, F>(&mut self, key: S, edit: F) -> Result<(), Message>
    where
        F: FnOnce(&mut ItemEditable) -> Result<(), Message>,
    {
        self.edit_item(key, edit)
    }

    fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.contains_key(key)
    }

    fn count(&self) -> usize {
        self.count()
    }
}

impl PartialEq<&GlobalObjectEditable> for GlobalObjectEditable {
    fn eq(&self, other: &&GlobalObjectEditable) -> bool {
        self == *other
    }
}

impl PartialEq<GlobalObjectEditable> for &GlobalObjectEditable {
    fn eq(&self, other: &GlobalObjectEditable) -> bool {
        *self == other
    }
}

impl TreePrint for GlobalObjectEditable {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        _label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(f, "Global Object Editable")?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut item_iter = self.ordered_iter().peekable();

        while let Some((key, item)) = item_iter.next() {
            let is_last = item_iter.peek().is_none();
            item.tree_print(f, key.as_str(), &child_prefix, is_last)?;
        }

        Ok(())
    }
}

impl std::fmt::Display for GlobalObjectEditable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.tree_print(f, "", "", true)
    }
}
