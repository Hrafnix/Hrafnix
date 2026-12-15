use crate::definition::ParameterObjectDefinition;
use crate::editable::ItemEditable;
use crate::frozen::ParameterObjectFrozen;
use crate::traits::{ObjectEditable, TreePrint};
use hrafnix_keys::parameter_key::ParameterKey;
use std::collections::BTreeMap;

/// Represents a set of items for an object in the editable data.
#[derive(Debug, Clone, PartialEq)]
pub struct ParameterObjectEditable {
    /// The definition of the object.
    definition: ParameterObjectDefinition,
    /// The items of the object.
    items: BTreeMap<ParameterKey, ItemEditable>,
}

impl ParameterObjectEditable {
    /// Creates a new `ParameterObjectEditable` from a `ParameterObjectFrozen`.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new_from_frozen(frozen_object: &ParameterObjectFrozen) -> Self {
        Self {
            definition: frozen_object.definition().clone(),
            items: frozen_object
                .iter()
                .map(|(key, value)| (key.clone(), ItemEditable::new_from_frozen(value)))
                .collect(),
        }
    }

    /// Creates a new `ParameterObjectFrozen` from this `ParameterObjectEditable`.
    #[must_use]
    pub fn freeze(&self) -> ParameterObjectFrozen {
        ParameterObjectFrozen::new_from_editable(self)
    }

    /// Returns a reference to the parameter with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemEditable> {
        self.items.get(key.as_ref())
    }

    /// Returns a mutable reference to the parameter with the specified key if it exists.
    pub fn get_mut<S: AsRef<str>>(&mut self, key: S) -> Option<&mut ItemEditable> {
        self.items.get_mut(key.as_ref())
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
    pub fn iter(&self) -> impl Iterator<Item = (&ParameterKey, &ItemEditable)> {
        self.items.iter()
    }

    /// Returns a mutable iterator over the key-parameter pairs in the object.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&ParameterKey, &mut ItemEditable)> {
        self.items.iter_mut()
    }

    /// Returns an iterator over the key-item pairs in definition order.
    pub fn ordered_iter(&self) -> impl Iterator<Item = (&ParameterKey, &ItemEditable)> {
        self.definition
            .keys()
            .filter_map(|key| self.items.get(key).map(|item| (key, item)))
    }

    /// Resets all parameters in this object to their definition defaults.
    pub fn reset_to_defaults(&mut self) {
        for item in self.items.values_mut() {
            item.reset_to_default();
        }
    }

    /// Returns a reference to the object definition.
    #[must_use]
    pub const fn definition(&self) -> &ParameterObjectDefinition {
        &self.definition
    }
}

impl ObjectEditable for ParameterObjectEditable {
    /// Returns a reference to the parameter with the specified key if it exists.
    fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemEditable> {
        self.get(key)
    }

    /// Returns a mutable reference to the parameter with the specified key if it exists.
    fn get_mut<S: AsRef<str>>(&mut self, key: S) -> Option<&mut ItemEditable> {
        self.get_mut(key)
    }

    fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.contains_key(key)
    }

    fn count(&self) -> usize {
        self.count()
    }
}

impl PartialEq<&ParameterObjectEditable> for ParameterObjectEditable {
    fn eq(&self, other: &&ParameterObjectEditable) -> bool {
        self == *other
    }
}

impl PartialEq<ParameterObjectEditable> for &ParameterObjectEditable {
    fn eq(&self, other: &ParameterObjectEditable) -> bool {
        *self == other
    }
}

impl TreePrint for ParameterObjectEditable {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        _label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(f, "Parameter Object Editable")?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut item_iter = self.ordered_iter().peekable();

        while let Some((key, item)) = item_iter.next() {
            let is_last = item_iter.peek().is_none();
            item.tree_print(f, key.as_str(), &child_prefix, is_last)?;
        }

        Ok(())
    }
}

impl std::fmt::Display for ParameterObjectEditable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.tree_print(f, "", "", true)
    }
}
