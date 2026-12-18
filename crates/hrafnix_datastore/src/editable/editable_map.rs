use crate::definition::{MapDefinition, MapItemDefinition};
use crate::editable::editable_helper::{edit_value, schema_mismatch};
use crate::editable::{
    BooleanEditable, ChoiceEditable, FileEditable, FolderEditable, IntegerEditable, NumberEditable,
    NumberWithUnitsEditable, StringEditable, TableEditable, TableWithUnitsEditable, UnitEditable,
};
use crate::frozen::{MapEntryFrozen, MapFrozen, MapItemFrozen};
use crate::traits::TreePrint;
use hrafnix_keys::store_key::StoreKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use std::collections::BTreeMap;

/// Represents an item within an editable map entry.
#[derive(Debug, Clone, PartialEq)]
pub enum MapItemEditable {
    /// A boolean value.
    Boolean(BooleanEditable),
    /// A choice value.
    Choice(ChoiceEditable),
    /// A file value.
    File(FileEditable),
    /// A folder value.
    Folder(FolderEditable),
    /// An integer value.
    Integer(IntegerEditable),
    /// A number value.
    Number(NumberEditable),
    /// A number with units value.
    NumberWithUnits(NumberWithUnitsEditable),
    /// A string value.
    String(StringEditable),
    /// A table value.
    Table(TableEditable),
    /// A table with units value.
    TableWithUnits(TableWithUnitsEditable),
    /// A unit value.
    Unit(UnitEditable),
}

impl MapItemEditable {
    /// Creates a new `MapItemEditable` instance from a given `MapItemFrozen` value.
    #[must_use]
    pub fn new(frozen_item: &MapItemFrozen) -> Self {
        match frozen_item {
            MapItemFrozen::Boolean(boolean) => {
                MapItemEditable::Boolean(BooleanEditable::new(boolean))
            }
            MapItemFrozen::Choice(choice) => MapItemEditable::Choice(ChoiceEditable::new(choice)),
            MapItemFrozen::File(file) => MapItemEditable::File(FileEditable::new(file)),
            MapItemFrozen::Folder(folder) => MapItemEditable::Folder(FolderEditable::new(folder)),
            MapItemFrozen::Integer(integer) => {
                MapItemEditable::Integer(IntegerEditable::new(integer))
            }
            MapItemFrozen::Number(number) => MapItemEditable::Number(NumberEditable::new(number)),
            MapItemFrozen::NumberWithUnits(number_with_units) => {
                MapItemEditable::NumberWithUnits(NumberWithUnitsEditable::new(number_with_units))
            }
            MapItemFrozen::String(basic) => MapItemEditable::String(StringEditable::new(basic)),
            MapItemFrozen::Table(table) => MapItemEditable::Table(TableEditable::new(table)),
            MapItemFrozen::TableWithUnits(table_with_units) => {
                MapItemEditable::TableWithUnits(TableWithUnitsEditable::new(table_with_units))
            }
            MapItemFrozen::Unit(unit) => MapItemEditable::Unit(UnitEditable::new(unit)),
        }
    }

    /// Converts the current `MapItemEditable` instance into a `MapItemFrozen` instance.
    #[must_use]
    pub fn freeze(&self) -> MapItemFrozen {
        match self {
            MapItemEditable::Boolean(boolean) => MapItemFrozen::Boolean(boolean.freeze()),
            MapItemEditable::Choice(choice) => MapItemFrozen::Choice(choice.freeze()),
            MapItemEditable::File(file) => MapItemFrozen::File(file.freeze()),
            MapItemEditable::Folder(folder) => MapItemFrozen::Folder(folder.freeze()),
            MapItemEditable::Integer(integer) => MapItemFrozen::Integer(integer.freeze()),
            MapItemEditable::Number(number) => MapItemFrozen::Number(number.freeze()),
            MapItemEditable::NumberWithUnits(number_with_units) => {
                MapItemFrozen::NumberWithUnits(number_with_units.freeze())
            }
            MapItemEditable::String(basic) => MapItemFrozen::String(basic.freeze()),
            MapItemEditable::Table(table) => MapItemFrozen::Table(table.freeze()),
            MapItemEditable::TableWithUnits(table_with_units) => {
                MapItemFrozen::TableWithUnits(table_with_units.freeze())
            }
            MapItemEditable::Unit(unit) => MapItemFrozen::Unit(unit.freeze()),
        }
    }

    /// Resets this map item to its definition's default value.
    pub fn reset_to_default(&mut self) {
        match self {
            MapItemEditable::Boolean(value) => value.reset_to_default(),
            MapItemEditable::Choice(value) => value.reset_to_default(),
            MapItemEditable::File(value) => value.reset_to_default(),
            MapItemEditable::Folder(value) => value.reset_to_default(),
            MapItemEditable::Integer(value) => value.reset_to_default(),
            MapItemEditable::Number(value) => value.reset_to_default(),
            MapItemEditable::NumberWithUnits(value) => value.reset_to_default(),
            MapItemEditable::String(value) => value.reset_to_default(),
            MapItemEditable::Table(value) => value.reset_to_default(),
            MapItemEditable::TableWithUnits(value) => value.reset_to_default(),
            MapItemEditable::Unit(value) => value.reset_to_default(),
        }
    }

    /// Returns the boolean value if this item is a boolean value.
    #[must_use]
    pub const fn get_boolean(&self) -> Option<&BooleanEditable> {
        match self {
            MapItemEditable::Boolean(boolean) => Some(boolean),
            MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the boolean value if this item is a boolean value.
    #[must_use]
    pub const fn get_mut_boolean(&mut self) -> Option<&mut BooleanEditable> {
        match self {
            MapItemEditable::Boolean(boolean) => Some(boolean),
            MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the choice value if this item is a choice value.
    #[must_use]
    pub const fn get_choice(&self) -> Option<&ChoiceEditable> {
        match self {
            MapItemEditable::Choice(choice) => Some(choice),
            MapItemEditable::Boolean(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the choice value if this item is a choice value.
    #[must_use]
    pub const fn get_mut_choice(&mut self) -> Option<&mut ChoiceEditable> {
        match self {
            MapItemEditable::Choice(choice) => Some(choice),
            MapItemEditable::Boolean(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the file value if this item is a file value.
    #[must_use]
    pub const fn get_file(&self) -> Option<&FileEditable> {
        match self {
            MapItemEditable::File(file) => Some(file),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the file value if this item is a file value.
    #[must_use]
    pub const fn get_mut_file(&mut self) -> Option<&mut FileEditable> {
        match self {
            MapItemEditable::File(file) => Some(file),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the folder value if this item is a folder value.
    #[must_use]
    pub const fn get_folder(&self) -> Option<&FolderEditable> {
        match self {
            MapItemEditable::Folder(folder) => Some(folder),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the folder value if this item is a folder value.
    #[must_use]
    pub const fn get_mut_folder(&mut self) -> Option<&mut FolderEditable> {
        match self {
            MapItemEditable::Folder(folder) => Some(folder),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the integer value if this item is an integer value.
    #[must_use]
    pub const fn get_integer(&self) -> Option<&IntegerEditable> {
        match self {
            MapItemEditable::Integer(integer) => Some(integer),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the integer value if this item is an integer value.
    #[must_use]
    pub const fn get_mut_integer(&mut self) -> Option<&mut IntegerEditable> {
        match self {
            MapItemEditable::Integer(integer) => Some(integer),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the number value if this item is a number value.
    #[must_use]
    pub const fn get_number(&self) -> Option<&NumberEditable> {
        match self {
            MapItemEditable::Number(number) => Some(number),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the number value if this item is a number value.
    #[must_use]
    pub const fn get_mut_number(&mut self) -> Option<&mut NumberEditable> {
        match self {
            MapItemEditable::Number(number) => Some(number),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the number-with-units value if this item is a number-with-units value.
    #[must_use]
    pub const fn get_number_with_units(&self) -> Option<&NumberWithUnitsEditable> {
        match self {
            MapItemEditable::NumberWithUnits(number_with_units) => Some(number_with_units),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the number-with-units value if this item is a number-with-units value.
    #[must_use]
    pub const fn get_mut_number_with_units(&mut self) -> Option<&mut NumberWithUnitsEditable> {
        match self {
            MapItemEditable::NumberWithUnits(number_with_units) => Some(number_with_units),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the string value if this item is a string value.
    #[must_use]
    pub const fn get_string(&self) -> Option<&StringEditable> {
        match self {
            MapItemEditable::String(string) => Some(string),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the string value if this item is a string value.
    #[must_use]
    pub const fn get_mut_string(&mut self) -> Option<&mut StringEditable> {
        match self {
            MapItemEditable::String(string) => Some(string),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the table value if this item is a table value.
    #[must_use]
    pub const fn get_table(&self) -> Option<&TableEditable> {
        match self {
            MapItemEditable::Table(table) => Some(table),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the table value if this item is a table value.
    #[must_use]
    pub const fn get_mut_table(&mut self) -> Option<&mut TableEditable> {
        match self {
            MapItemEditable::Table(table) => Some(table),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::TableWithUnits(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the table-with-units value if this item is a table-with-units value.
    #[must_use]
    pub const fn get_table_with_units(&self) -> Option<&TableWithUnitsEditable> {
        match self {
            MapItemEditable::TableWithUnits(table_with_units) => Some(table_with_units),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns a mutable reference to the table-with-units value if this item is a table-with-units value.
    #[must_use]
    pub const fn get_mut_table_with_units(&mut self) -> Option<&mut TableWithUnitsEditable> {
        match self {
            MapItemEditable::TableWithUnits(table_with_units) => Some(table_with_units),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::Unit(_) => None,
        }
    }

    /// Returns the unit value if this item is a unit value.
    #[must_use]
    pub const fn get_unit(&self) -> Option<&UnitEditable> {
        match self {
            MapItemEditable::Unit(unit) => Some(unit),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_) => None,
        }
    }

    /// Returns a mutable reference to the unit value if this item is a unit value.
    #[must_use]
    pub const fn get_mut_unit(&mut self) -> Option<&mut UnitEditable> {
        match self {
            MapItemEditable::Unit(unit) => Some(unit),
            MapItemEditable::Boolean(_)
            | MapItemEditable::Choice(_)
            | MapItemEditable::File(_)
            | MapItemEditable::Folder(_)
            | MapItemEditable::Integer(_)
            | MapItemEditable::Number(_)
            | MapItemEditable::NumberWithUnits(_)
            | MapItemEditable::String(_)
            | MapItemEditable::Table(_)
            | MapItemEditable::TableWithUnits(_) => None,
        }
    }

    /// Returns the map item definition.
    #[must_use]
    pub fn definition(&self) -> MapItemDefinition {
        match self {
            MapItemEditable::Boolean(boolean) => {
                MapItemDefinition::Boolean(boolean.definition().clone())
            }
            MapItemEditable::Choice(choice) => {
                MapItemDefinition::Choice(choice.definition().clone())
            }
            MapItemEditable::File(file) => MapItemDefinition::File(file.definition().clone()),
            MapItemEditable::Folder(folder) => {
                MapItemDefinition::Folder(folder.definition().clone())
            }
            MapItemEditable::Integer(integer) => {
                MapItemDefinition::Integer(integer.definition().clone())
            }
            MapItemEditable::Number(number) => {
                MapItemDefinition::Number(number.definition().clone())
            }
            MapItemEditable::NumberWithUnits(number_with_units) => {
                MapItemDefinition::NumberWithUnits(number_with_units.definition().clone())
            }
            MapItemEditable::String(basic) => MapItemDefinition::String(basic.definition().clone()),
            MapItemEditable::Table(table) => MapItemDefinition::Table(table.definition().clone()),
            MapItemEditable::TableWithUnits(table_with_units) => {
                MapItemDefinition::TableWithUnits(table_with_units.definition().clone())
            }
            MapItemEditable::Unit(unit) => MapItemDefinition::Unit(unit.definition().clone()),
        }
    }
}

impl PartialEq<&MapItemEditable> for MapItemEditable {
    fn eq(&self, other: &&MapItemEditable) -> bool {
        self == *other
    }
}

impl PartialEq<MapItemEditable> for &MapItemEditable {
    fn eq(&self, other: &MapItemEditable) -> bool {
        *self == other
    }
}

impl TreePrint for MapItemEditable {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        match self {
            MapItemEditable::Boolean(boolean) => boolean.tree_print(f, label, prefix, last),
            MapItemEditable::Choice(choice) => choice.tree_print(f, label, prefix, last),
            MapItemEditable::File(file) => file.tree_print(f, label, prefix, last),
            MapItemEditable::Folder(folder) => folder.tree_print(f, label, prefix, last),
            MapItemEditable::Integer(integer) => integer.tree_print(f, label, prefix, last),
            MapItemEditable::Number(number) => number.tree_print(f, label, prefix, last),
            MapItemEditable::NumberWithUnits(number_with_units) => {
                number_with_units.tree_print(f, label, prefix, last)
            }
            MapItemEditable::String(basic) => basic.tree_print(f, label, prefix, last),
            MapItemEditable::Table(table) => table.tree_print(f, label, prefix, last),
            MapItemEditable::TableWithUnits(table_with_units) => {
                table_with_units.tree_print(f, label, prefix, last)
            }
            MapItemEditable::Unit(unit) => unit.tree_print(f, label, prefix, last),
        }
    }
}

/// Represents a single entry's value within an editable map, following the map's entry schema.
#[derive(Debug, Clone, PartialEq)]
pub struct MapEntryEditable {
    /// The items in the map entry.
    items: BTreeMap<StoreKey, MapItemEditable>,
}

impl MapEntryEditable {
    /// Creates a new `MapEntryEditable` from a `MapEntryFrozen`.
    #[must_use]
    pub fn new(frozen_entry: &MapEntryFrozen) -> Self {
        Self {
            items: frozen_entry
                .iter()
                .map(|(key, value)| (key.clone(), MapItemEditable::new(value)))
                .collect(),
        }
    }

    /// Converts this `MapEntryEditable` into a `MapEntryFrozen`.
    #[must_use]
    pub fn freeze(&self) -> MapEntryFrozen {
        MapEntryFrozen::new_from_editable(self)
    }

    /// Returns a reference to the item with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&MapItemEditable> {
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
        edit: impl FnOnce(&mut MapItemEditable) -> Result<(), Message>,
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

    /// Returns `true` if the entry contains an item with the specified key.
    pub fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.items.contains_key(key.as_ref())
    }

    /// Returns the number of items in the entry.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the entry contains no items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns an iterator over the keys in the entry.
    pub fn keys(&self) -> impl Iterator<Item = &StoreKey> {
        self.items.keys()
    }

    /// Return the string value if this item is a string value.
    pub fn get_string<S: AsRef<str>>(&self, key: S) -> Option<&StringEditable> {
        self.get(key).and_then(MapItemEditable::get_string)
    }

    /// Return the table value if this item is a table value.
    pub fn get_table<S: AsRef<str>>(&self, key: S) -> Option<&TableEditable> {
        self.get(key).and_then(MapItemEditable::get_table)
    }

    /// Returns an iterator over the key-item pairs in the entry.
    pub fn iter(&self) -> impl Iterator<Item = (&StoreKey, &MapItemEditable)> {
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
        mut edit: impl FnMut(&StoreKey, &mut MapItemEditable) -> Result<(), Message>,
    ) -> Result<(), Message> {
        let mut edited = self.items.clone();
        for ((key, item), original) in edited.iter_mut().zip(self.items.values()) {
            edit(key, item)?;
            if item.definition() != original.definition() {
                return Err(schema_mismatch());
            }
        }
        self.items = edited;
        Ok(())
    }

    /// Resets all items in this entry to their definition defaults.
    pub fn reset_to_defaults(&mut self) {
        for item in self.items.values_mut() {
            item.reset_to_default();
        }
    }

    /// Returns the schema of this entry, derived from its current items.
    #[must_use]
    pub fn definition(&self) -> BTreeMap<StoreKey, MapItemDefinition> {
        self.items
            .iter()
            .map(|(k, v)| (k.clone(), v.definition()))
            .collect()
    }
}

impl PartialEq<&MapEntryEditable> for MapEntryEditable {
    fn eq(&self, other: &&MapEntryEditable) -> bool {
        self == *other
    }
}

impl PartialEq<MapEntryEditable> for &MapEntryEditable {
    fn eq(&self, other: &MapEntryEditable) -> bool {
        *self == other
    }
}

impl TreePrint for MapEntryEditable {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(f, "{}{}{}", prefix, Self::branch_char(last), label)?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut item_iter = self.items.iter().peekable();

        while let Some((key, item)) = item_iter.next() {
            let is_last = item_iter.peek().is_none();
            item.tree_print(f, key.as_str(), &child_prefix, is_last)?;
        }

        Ok(())
    }
}

/// Represents a map of parameter in the editable data.
#[derive(Debug, Clone, PartialEq)]
pub struct MapEditable {
    /// The definition of the map.
    definition: MapDefinition,
    /// The items in the map.
    items: BTreeMap<StoreKey, MapEntryEditable>,
}

impl MapEditable {
    /// Creates a new `MapEditable` from a `MapFrozen`.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new(frozen_map: &MapFrozen) -> Self {
        Self {
            definition: frozen_map.definition().clone(),
            items: frozen_map
                .iter()
                .map(|(key, value)| (key.clone(), MapEntryEditable::new(value)))
                .collect(),
        }
    }

    /// Converts this `MapEditable` into a `MapFrozen`.
    #[must_use]
    pub fn freeze(&self) -> MapFrozen {
        MapFrozen::new_from_editable(self)
    }

    /// Returns a reference to the item with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&MapEntryEditable> {
        self.items.get(key.as_ref())
    }

    /// Edits an entry without changing its schema.
    ///
    /// # Errors
    ///
    /// Returns an error if the key is missing, the callback fails, or the entry's
    /// schema changes. The entry is left unchanged on error.
    pub fn edit_entry(
        &mut self,
        key: impl AsRef<str>,
        edit: impl FnOnce(&mut MapEntryEditable) -> Result<(), Message>,
    ) -> Result<(), Message> {
        let entry = self.items.get_mut(key.as_ref()).ok_or_else(|| {
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_key_not_found",
            )
            .build()
        })?;
        edit_value(entry, edit, |_, after| {
            after.definition() == *self.definition.item_type()
        })
    }

    /// Returns `true` if the map contains an entry with the specified key.
    pub fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.items.contains_key(key.as_ref())
    }

    /// Creates a new entry in the map with the specified key.
    pub fn create<S: Into<StoreKey>>(&mut self, key: S) {
        let key = key.into();
        let frozen = MapEntryFrozen::new(self.definition.item_type());
        let entry = frozen.thaw();
        self.items.insert(key, entry);
    }

    /// Removes the entry with the specified key, returning it if it existed.
    pub fn remove<S: AsRef<str>>(&mut self, key: S) -> Option<MapEntryEditable> {
        self.items.remove(key.as_ref())
    }

    /// Removes all entries from the map.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Renames an existing entry from `old_key` to `new_key`.
    ///
    /// Returns `true` if `old_key` existed and was renamed (or if `old_key` and `new_key`
    /// refer to the same existing key). If `new_key` already exists, its entry is replaced.
    pub fn rename<S: AsRef<str>, K: Into<StoreKey>>(&mut self, old_key: S, new_key: K) -> bool {
        let new_key = new_key.into();
        if old_key.as_ref() == new_key.as_str() {
            return self.items.contains_key(old_key.as_ref());
        }
        let Some(entry) = self.items.remove(old_key.as_ref()) else {
            return false;
        };
        self.items.insert(new_key, entry);
        true
    }

    /// Resets the map entries to the definition's defaults.
    pub fn reset_to_default(&mut self) {
        *self = MapFrozen::new(self.definition.clone()).thaw();
    }

    /// Returns an iterator over the keys in the map.
    pub fn keys(&self) -> impl Iterator<Item = &StoreKey> {
        self.items.keys()
    }

    /// Returns an iterator over the key-item pairs in the map.
    pub fn iter(&self) -> impl Iterator<Item = (&StoreKey, &MapEntryEditable)> {
        self.items.iter()
    }

    /// Edits each entry in key order without changing the map's entry schema.
    ///
    /// # Errors
    ///
    /// Returns an error if a callback fails or changes an entry's schema.
    /// No entry edits are committed on error.
    pub fn edit_entries(
        &mut self,
        mut edit: impl FnMut(&StoreKey, &mut MapEntryEditable) -> Result<(), Message>,
    ) -> Result<(), Message> {
        let mut edited = self.items.clone();
        for (key, entry) in &mut edited {
            edit(key, entry)?;
            if entry.definition() != *self.definition.item_type() {
                return Err(schema_mismatch());
            }
        }
        self.items = edited;
        Ok(())
    }

    /// Returns a reference to the map definition.
    #[must_use]
    pub const fn definition(&self) -> &MapDefinition {
        &self.definition
    }

    /// Returns the number of items in the map.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if the map contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl PartialEq<&MapEditable> for MapEditable {
    fn eq(&self, other: &&MapEditable) -> bool {
        self == *other
    }
}

impl PartialEq<MapEditable> for &MapEditable {
    fn eq(&self, other: &MapEditable) -> bool {
        *self == other
    }
}

impl TreePrint for MapEditable {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}{}{} ({}) Map",
            prefix,
            Self::branch_char(last),
            label,
            self.definition.description(),
        )?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut item_iter = self.items.iter().peekable();

        while let Some((key, item)) = item_iter.next() {
            let is_last = item_iter.peek().is_none();
            item.tree_print(f, key.as_str(), &child_prefix, is_last)?;
        }

        Ok(())
    }
}
