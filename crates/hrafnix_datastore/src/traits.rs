use crate::editable::ItemEditable;
use crate::frozen::ItemFrozen;
use hrafnix_message::message::Message;
use std::fmt;

/// Trait for types that can be printed as a tree for debugging.
pub trait TreePrint {
    /// Prints the object as a tree with the given label and prefix.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to the formatter fails.
    fn tree_print(
        &self,
        f: &mut fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> fmt::Result;

    /// Helper to get the correct prefix for the next level.
    #[must_use]
    fn child_prefix(prefix: &str, last: bool) -> String {
        format!("{}{}", prefix, if last { "    " } else { "│   " })
    }

    /// Helper to get the branch character.
    #[must_use]
    fn branch_char(last: bool) -> &'static str {
        if last { "└── " } else { "├── " }
    }
}

/// Trait for editable objects that can be accessed by a key.
pub trait ObjectEditable {
    /// Returns a reference to the item with the specified key if it exists.
    fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemEditable>;

    /// Edits an item without changing its definition.
    ///
    /// # Errors
    ///
    /// Returns an error if the key is missing, the callback fails, or the item's
    /// definition changes. The item is left unchanged on error.
    fn edit_item<S: AsRef<str>, F>(&mut self, key: S, edit: F) -> Result<(), Message>
    where
        F: FnOnce(&mut ItemEditable) -> Result<(), Message>;

    /// Returns `true` if the object contains an item with the specified key.
    fn contains_key<S: AsRef<str>>(&self, key: S) -> bool;

    /// Returns the number of items in the object.
    #[must_use]
    fn count(&self) -> usize;

    /// Returns `true` if the object contains no items.
    #[must_use]
    fn is_empty(&self) -> bool {
        self.count() == 0
    }
}

/// Trait for frozen objects that can be accessed by a key.
pub trait ObjectFrozen {
    /// Returns a reference to the item with the specified key if it exists.
    fn get<S: AsRef<str>>(&self, key: S) -> Option<&ItemFrozen>;

    /// Returns `true` if the object contains an item with the specified key.
    fn contains_key<S: AsRef<str>>(&self, key: S) -> bool;

    /// Returns the number of items in the object.
    #[must_use]
    fn count(&self) -> usize;

    /// Returns `true` if the object contains no items.
    #[must_use]
    fn is_empty(&self) -> bool {
        self.count() == 0
    }

    /// Returns the pre-calculated BLAKE3 hash of the object.
    #[must_use]
    fn hash(&self) -> [u8; 32];
}
