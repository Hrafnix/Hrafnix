use crate::definition::{MapDefinition, MapItemDefault, MapItemDefinition};
use crate::editable::{MapEditable, MapEntryEditable, MapItemEditable};
use crate::frozen::{
    BooleanFrozen, ChoiceFrozen, FileFrozen, FolderFrozen, IntegerFrozen, NumberFrozen,
    NumberWithUnitsFrozen, StringFrozen, TableFrozen, TableWithUnitsFrozen, UnitFrozen,
};
use crate::traits::TreePrint;
use hrafnix_keys::store_key::StoreKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

/// Represents an item within a frozen map entry.
#[derive(Debug, Clone, PartialEq)]
pub enum MapItemFrozen {
    /// A boolean value.
    Boolean(BooleanFrozen),
    /// A choice value.
    Choice(ChoiceFrozen),
    /// A file value.
    File(FileFrozen),
    /// A folder value.
    Folder(FolderFrozen),
    /// An integer value.
    Integer(IntegerFrozen),
    /// A number value.
    Number(NumberFrozen),
    /// A number value with associated units.
    NumberWithUnits(NumberWithUnitsFrozen),
    /// A string value.
    String(StringFrozen),
    /// A table value.
    Table(TableFrozen),
    /// A table value with associated units.
    TableWithUnits(TableWithUnitsFrozen),
    /// A unit value.
    Unit(UnitFrozen),
}

impl MapItemFrozen {
    /// Creates a map item initialized from its definition's default value.
    #[must_use]
    pub fn new(definition: &MapItemDefinition) -> Self {
        match definition {
            MapItemDefinition::Boolean(value) => Self::Boolean(BooleanFrozen::new(value.clone())),
            MapItemDefinition::Choice(value) => Self::Choice(ChoiceFrozen::new(value.clone())),
            MapItemDefinition::File(value) => Self::File(FileFrozen::new(value.clone())),
            MapItemDefinition::Folder(value) => Self::Folder(FolderFrozen::new(value.clone())),
            MapItemDefinition::Integer(value) => Self::Integer(IntegerFrozen::new(value.clone())),
            MapItemDefinition::Number(value) => Self::Number(NumberFrozen::new(value.clone())),
            MapItemDefinition::NumberWithUnits(value) => {
                Self::NumberWithUnits(NumberWithUnitsFrozen::new(value.clone()))
            }
            MapItemDefinition::String(value) => Self::String(StringFrozen::new(value.clone())),
            MapItemDefinition::Table(value) => Self::Table(TableFrozen::new(value.clone())),
            MapItemDefinition::TableWithUnits(value) => {
                Self::TableWithUnits(TableWithUnitsFrozen::new(value.clone()))
            }
            MapItemDefinition::Unit(value) => Self::Unit(UnitFrozen::new(value.clone())),
        }
    }

    /// Creates a map item initialized from an entry-specific default value.
    #[must_use]
    fn new_with_default(definition: &MapItemDefinition, default: &MapItemDefault) -> Self {
        match (definition, default) {
            (MapItemDefinition::Boolean(definition), MapItemDefault::Scalar(value)) => {
                Self::Boolean(BooleanFrozen::new_with_value(
                    definition.clone(),
                    value.clone(),
                ))
            }
            (MapItemDefinition::Choice(definition), MapItemDefault::Scalar(value)) => Self::Choice(
                ChoiceFrozen::new_with_value(definition.clone(), value.clone()),
            ),
            (MapItemDefinition::File(definition), MapItemDefault::Scalar(value)) => Self::File(
                FileFrozen::new_with_value(definition.clone(), value.clone()),
            ),
            (MapItemDefinition::Folder(definition), MapItemDefault::Scalar(value)) => Self::Folder(
                FolderFrozen::new_with_value(definition.clone(), value.clone()),
            ),
            (MapItemDefinition::Integer(definition), MapItemDefault::Scalar(value)) => {
                Self::Integer(IntegerFrozen::new_with_value(
                    definition.clone(),
                    value.clone(),
                ))
            }
            (MapItemDefinition::Number(definition), MapItemDefault::Scalar(value)) => Self::Number(
                NumberFrozen::new_with_value(definition.clone(), value.clone()),
            ),
            (MapItemDefinition::NumberWithUnits(definition), MapItemDefault::Scalar(value)) => {
                Self::NumberWithUnits(NumberWithUnitsFrozen::new_with_value(
                    definition.clone(),
                    value.clone(),
                    definition.preferred_units().string_id(),
                ))
            }
            (MapItemDefinition::String(definition), MapItemDefault::Scalar(value)) => Self::String(
                StringFrozen::new_with_value(definition.clone(), value.clone()),
            ),
            (MapItemDefinition::Table(definition), MapItemDefault::Table(rows)) => {
                Self::Table(TableFrozen::new_from_rows(definition.clone(), rows.clone()))
            }
            (MapItemDefinition::TableWithUnits(definition), MapItemDefault::Table(rows)) => {
                let units = definition
                    .iter()
                    .map(|(_, column)| column.preferred_units().string_id().into())
                    .collect();
                Self::TableWithUnits(TableWithUnitsFrozen::new_from_rows(
                    definition.clone(),
                    rows.clone(),
                    units,
                ))
            }
            (MapItemDefinition::Unit(definition), MapItemDefault::Scalar(value)) => Self::Unit(
                UnitFrozen::new_with_value(definition.clone(), value.clone()),
            ),
            _ => Self::new(definition),
        }
    }

    /// Returns the boolean value if this item is a boolean value.
    #[must_use]
    pub const fn get_boolean(&self) -> Option<&BooleanFrozen> {
        match self {
            MapItemFrozen::Boolean(boolean) => Some(boolean),
            MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the choice value if this item is a choice value.
    #[must_use]
    pub const fn get_choice(&self) -> Option<&ChoiceFrozen> {
        match self {
            MapItemFrozen::Choice(choice) => Some(choice),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the file value if this item is a file value.
    #[must_use]
    pub const fn get_file(&self) -> Option<&FileFrozen> {
        match self {
            MapItemFrozen::File(file) => Some(file),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the folder value if this item is a folder value.
    #[must_use]
    pub const fn get_folder(&self) -> Option<&FolderFrozen> {
        match self {
            MapItemFrozen::Folder(folder) => Some(folder),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the integer value if this item is an integer value.
    #[must_use]
    pub const fn get_integer(&self) -> Option<&IntegerFrozen> {
        match self {
            MapItemFrozen::Integer(integer) => Some(integer),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the number value if this item is a number value.
    #[must_use]
    pub const fn get_number(&self) -> Option<&NumberFrozen> {
        match self {
            MapItemFrozen::Number(number) => Some(number),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the number-with-units value if this item is a number-with-units value.
    #[must_use]
    pub const fn get_number_with_units(&self) -> Option<&NumberWithUnitsFrozen> {
        match self {
            MapItemFrozen::NumberWithUnits(number_with_units) => Some(number_with_units),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the string value if this item is a string value.
    #[must_use]
    pub const fn get_string(&self) -> Option<&StringFrozen> {
        match self {
            MapItemFrozen::String(string) => Some(string),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the table value if this item is a table value.
    #[must_use]
    pub const fn get_table(&self) -> Option<&TableFrozen> {
        match self {
            MapItemFrozen::Table(table) => Some(table),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::TableWithUnits(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the table-with-units value if this item is a table-with-units value.
    #[must_use]
    pub const fn get_table_with_units(&self) -> Option<&TableWithUnitsFrozen> {
        match self {
            MapItemFrozen::TableWithUnits(table_with_units) => Some(table_with_units),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::Unit(_) => None,
        }
    }

    /// Returns the unit value if this item is a unit value.
    #[must_use]
    pub const fn get_unit(&self) -> Option<&UnitFrozen> {
        match self {
            MapItemFrozen::Unit(unit) => Some(unit),
            MapItemFrozen::Boolean(_)
            | MapItemFrozen::Choice(_)
            | MapItemFrozen::File(_)
            | MapItemFrozen::Folder(_)
            | MapItemFrozen::Integer(_)
            | MapItemFrozen::Number(_)
            | MapItemFrozen::NumberWithUnits(_)
            | MapItemFrozen::String(_)
            | MapItemFrozen::Table(_)
            | MapItemFrozen::TableWithUnits(_) => None,
        }
    }

    /// Returns the map item definition.
    #[must_use]
    pub fn definition(&self) -> MapItemDefinition {
        match self {
            MapItemFrozen::Boolean(boolean) => {
                MapItemDefinition::Boolean(boolean.definition().clone())
            }
            MapItemFrozen::Choice(choice) => MapItemDefinition::Choice(choice.definition().clone()),
            MapItemFrozen::File(file) => MapItemDefinition::File(file.definition().clone()),
            MapItemFrozen::Folder(folder) => MapItemDefinition::Folder(folder.definition().clone()),
            MapItemFrozen::Integer(integer) => {
                MapItemDefinition::Integer(integer.definition().clone())
            }
            MapItemFrozen::Number(number) => MapItemDefinition::Number(number.definition().clone()),
            MapItemFrozen::NumberWithUnits(number_with_units) => {
                MapItemDefinition::NumberWithUnits(number_with_units.definition().clone())
            }
            MapItemFrozen::String(basic) => MapItemDefinition::String(basic.definition().clone()),
            MapItemFrozen::Table(table) => MapItemDefinition::Table(table.definition().clone()),
            MapItemFrozen::TableWithUnits(table_with_units) => {
                MapItemDefinition::TableWithUnits(table_with_units.definition().clone())
            }
            MapItemFrozen::Unit(unit) => MapItemDefinition::Unit(unit.definition().clone()),
        }
    }

    /// Returns the pre-calculated BLAKE3 hash of the item.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        match self {
            MapItemFrozen::Boolean(boolean) => boolean.hash(),
            MapItemFrozen::Choice(choice) => choice.hash(),
            MapItemFrozen::File(file) => file.hash(),
            MapItemFrozen::Folder(folder) => folder.hash(),
            MapItemFrozen::Integer(integer) => integer.hash(),
            MapItemFrozen::Number(number) => number.hash(),
            MapItemFrozen::NumberWithUnits(number_with_units) => number_with_units.hash(),
            MapItemFrozen::String(basic) => basic.hash(),
            MapItemFrozen::Table(table) => table.hash(),
            MapItemFrozen::TableWithUnits(table_with_units) => table_with_units.hash(),
            MapItemFrozen::Unit(unit) => unit.hash(),
        }
    }

    /// Creates a new `MapItemFrozen` instance from a given `MapItemEditable` value.
    #[must_use]
    pub fn new_from_editable(item: &MapItemEditable) -> Self {
        match item {
            MapItemEditable::Boolean(boolean) => {
                MapItemFrozen::Boolean(BooleanFrozen::new_from_editable(boolean))
            }
            MapItemEditable::Choice(choice) => {
                MapItemFrozen::Choice(ChoiceFrozen::new_from_editable(choice))
            }
            MapItemEditable::File(file) => MapItemFrozen::File(FileFrozen::new_from_editable(file)),
            MapItemEditable::Folder(folder) => {
                MapItemFrozen::Folder(FolderFrozen::new_from_editable(folder))
            }
            MapItemEditable::Integer(integer) => {
                MapItemFrozen::Integer(IntegerFrozen::new_from_editable(integer))
            }
            MapItemEditable::Number(number) => {
                MapItemFrozen::Number(NumberFrozen::new_from_editable(number))
            }
            MapItemEditable::NumberWithUnits(number_with_units) => MapItemFrozen::NumberWithUnits(
                NumberWithUnitsFrozen::new_from_editable(number_with_units),
            ),
            MapItemEditable::String(basic) => {
                MapItemFrozen::String(StringFrozen::new_from_editable(basic))
            }
            MapItemEditable::Table(table) => {
                MapItemFrozen::Table(TableFrozen::new_from_editable(table))
            }
            MapItemEditable::TableWithUnits(table_with_units) => MapItemFrozen::TableWithUnits(
                TableWithUnitsFrozen::new_from_editable(table_with_units),
            ),
            MapItemEditable::Unit(unit) => MapItemFrozen::Unit(UnitFrozen::new_from_editable(unit)),
        }
    }

    /// Converts the current `MapItemFrozen` instance into a `MapItemEditable` instance.
    #[must_use]
    pub fn thaw(&self) -> MapItemEditable {
        MapItemEditable::new(self)
    }

    /// Copies values from `other` into `self` if the variants match and their definitions are
    /// merge compatible.
    ///
    /// `self` keeps its own definition. Returns true if `self` was modified.
    pub(crate) fn update_value_from(&mut self, other: &Self) -> bool {
        match (self, other) {
            (Self::Boolean(a), Self::Boolean(b)) => a.update_value_from(b),
            (Self::Choice(a), Self::Choice(b)) => a.update_value_from(b),
            (Self::File(a), Self::File(b)) => a.update_value_from(b),
            (Self::Folder(a), Self::Folder(b)) => a.update_value_from(b),
            (Self::Integer(a), Self::Integer(b)) => a.update_value_from(b),
            (Self::Number(a), Self::Number(b)) => a.update_value_from(b),
            (Self::NumberWithUnits(a), Self::NumberWithUnits(b)) => a.update_value_from(b),
            (Self::String(a), Self::String(b)) => a.update_value_from(b),
            (Self::Table(a), Self::Table(b)) => a.update_value_from(b),
            (Self::TableWithUnits(a), Self::TableWithUnits(b)) => a.update_value_from(b),
            (Self::Unit(a), Self::Unit(b)) => a.update_value_from(b),
            _ => false,
        }
    }

    /// Interns all strings in `store` in place, preserving values, hashes, and ordering.
    pub fn launder(&mut self, store: &SharedStringStore) {
        match self {
            Self::Boolean(value) => value.launder(store),
            Self::Choice(value) => value.launder(store),
            Self::File(value) => value.launder(store),
            Self::Folder(value) => value.launder(store),
            Self::Integer(value) => value.launder(store),
            Self::Number(value) => value.launder(store),
            Self::NumberWithUnits(value) => value.launder(store),
            Self::String(value) => value.launder(store),
            Self::Table(value) => value.launder(store),
            Self::TableWithUnits(value) => value.launder(store),
            Self::Unit(value) => value.launder(store),
        }
    }
}

impl PartialEq<&MapItemFrozen> for MapItemFrozen {
    fn eq(&self, other: &&MapItemFrozen) -> bool {
        self == *other
    }
}

impl PartialEq<MapItemFrozen> for &MapItemFrozen {
    fn eq(&self, other: &MapItemFrozen) -> bool {
        *self == other
    }
}

impl TreePrint for MapItemFrozen {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        match self {
            MapItemFrozen::Boolean(boolean) => boolean.tree_print(f, label, prefix, last),
            MapItemFrozen::Choice(choice) => choice.tree_print(f, label, prefix, last),
            MapItemFrozen::File(file) => file.tree_print(f, label, prefix, last),
            MapItemFrozen::Folder(folder) => folder.tree_print(f, label, prefix, last),
            MapItemFrozen::Integer(integer) => integer.tree_print(f, label, prefix, last),
            MapItemFrozen::Number(number) => number.tree_print(f, label, prefix, last),
            MapItemFrozen::NumberWithUnits(number_with_units) => {
                number_with_units.tree_print(f, label, prefix, last)
            }
            MapItemFrozen::String(basic) => basic.tree_print(f, label, prefix, last),
            MapItemFrozen::Table(table) => table.tree_print(f, label, prefix, last),
            MapItemFrozen::TableWithUnits(table_with_units) => {
                table_with_units.tree_print(f, label, prefix, last)
            }
            MapItemFrozen::Unit(unit) => unit.tree_print(f, label, prefix, last),
        }
    }
}

/// Represents a single entry's value within a frozen map, following the map's entry schema.
#[derive(Debug, Clone)]
pub struct MapEntryFrozen {
    /// The items in the map entry.
    items: BTreeMap<StoreKey, MapItemFrozen>,
    /// The pre-calculated BLAKE3 hash of the entry's content.
    hash: [u8; 32],
}

impl MapEntryFrozen {
    /// Creates a new `MapEntryFrozen` from the map's entry schema.
    #[must_use]
    pub fn new(item_type: &BTreeMap<StoreKey, MapItemDefinition>) -> Self {
        Self::new_from_items(
            item_type
                .iter()
                .map(|(key, definition)| (key.clone(), MapItemFrozen::new(definition)))
                .collect(),
        )
    }

    /// Creates a new map entry with entry-specific defaults overlaid on schema defaults.
    #[must_use]
    fn new_with_defaults(definition: &MapDefinition, defaults: &[MapItemDefault]) -> Self {
        Self::new_from_items(
            definition
                .iter()
                .enumerate()
                .map(|(index, (key, item_definition))| {
                    let item = defaults.get(index).map_or_else(
                        || MapItemFrozen::new(item_definition),
                        |default| MapItemFrozen::new_with_default(item_definition, default),
                    );
                    (key.clone(), item)
                })
                .collect(),
        )
    }

    /// Creates a new `MapEntryFrozen` from a set of items.
    #[must_use]
    pub fn new_from_items(items: BTreeMap<StoreKey, MapItemFrozen>) -> Self {
        let mut s = Self {
            items,
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }

    /// Creates a new `MapEntryFrozen` from a given `MapEntryEditable` value.
    #[must_use]
    pub fn new_from_editable(editable_entry: &MapEntryEditable) -> Self {
        let items = editable_entry
            .iter()
            .map(|(key, value)| (key.clone(), MapItemFrozen::new_from_editable(value)))
            .collect();
        Self::new_from_items(items)
    }

    /// Converts the current `MapEntryFrozen` instance into a `MapEntryEditable` instance.
    #[must_use]
    pub fn thaw(&self) -> MapEntryEditable {
        MapEntryEditable::new(self)
    }

    /// Recomputes and stores the BLAKE3 hash of all items in this map entry.
    fn update_hash(&mut self) {
        let mut h = blake3::Hasher::new();

        h.update(&[0x01]);
        h.update(b"MapEntry");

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

    /// Returns the pre-calculated BLAKE3 hash of the entry.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    /// Returns a reference to the item with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&MapItemFrozen> {
        self.items.get(key.as_ref())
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
    pub fn get_string<S: AsRef<str>>(&self, key: S) -> Option<&StringFrozen> {
        self.get(key).and_then(MapItemFrozen::get_string)
    }

    /// Return the table value if this item is a table value.
    pub fn get_table<S: AsRef<str>>(&self, key: S) -> Option<&TableFrozen> {
        self.get(key).and_then(MapItemFrozen::get_table)
    }

    /// Return the unit value if this item is a unit value.
    pub fn get_unit<S: AsRef<str>>(&self, key: S) -> Option<&UnitFrozen> {
        self.get(key).and_then(MapItemFrozen::get_unit)
    }

    /// Returns an iterator over the key-item pairs in the entry.
    pub fn iter(&self) -> impl Iterator<Item = (&StoreKey, &MapItemFrozen)> {
        self.items.iter()
    }

    /// Returns the schema of this entry, derived from its current items.
    #[must_use]
    pub fn definition(&self) -> BTreeMap<StoreKey, MapItemDefinition> {
        self.items
            .iter()
            .map(|(k, v)| (k.clone(), v.definition()))
            .collect()
    }

    /// Merges the values of items present in both entries.
    ///
    /// `self` keeps its own definition. Returns true if `self` was modified.
    pub(crate) fn update_value_from(&mut self, other: &Self) -> bool {
        let mut changed = false;
        for (key, other_item) in &other.items {
            if let Some(item) = self.items.get_mut(key) {
                changed |= item.update_value_from(other_item);
            }
        }
        if changed {
            self.update_hash();
        }
        changed
    }

    /// Interns all strings in `store` in place, preserving values, hashes, and ordering.
    pub fn launder(&mut self, store: &SharedStringStore) {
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

impl PartialEq for MapEntryFrozen {
    fn eq(&self, other: &Self) -> bool {
        self.items.len() == other.items.len()
            && self.hash == other.hash
            && self.items == other.items
    }
}

impl PartialEq<&MapEntryFrozen> for MapEntryFrozen {
    fn eq(&self, other: &&MapEntryFrozen) -> bool {
        self == *other
    }
}

impl PartialEq<MapEntryFrozen> for &MapEntryFrozen {
    fn eq(&self, other: &MapEntryFrozen) -> bool {
        *self == other
    }
}

impl TreePrint for MapEntryFrozen {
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

/// Represents a map of parameter in the frozen data.
#[derive(Debug, Clone)]
pub struct MapFrozen {
    /// The definition of the map.
    definition: MapDefinition,
    /// The items in the map.
    items: BTreeMap<StoreKey, MapEntryFrozen>,
    /// The pre-calculated BLAKE3 hash of the map's content.
    hash: [u8; 32],
}

impl MapFrozen {
    /// Creates a new `MapFrozen` with a definition.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new(definition: MapDefinition) -> Self {
        let items = definition
            .default_map()
            .map(|entries| {
                entries
                    .iter()
                    .map(|(key, defaults)| {
                        (
                            key.clone(),
                            MapEntryFrozen::new_with_defaults(&definition, defaults),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut s = Self {
            definition,
            items,
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }

    /// Creates a new `MapFrozen` that keeps `definition`, including its description and item
    /// order. `items` may be empty.
    ///
    /// # Errors
    ///
    /// Returns a schema-mismatch error if any entry's schema differs from the definition's.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new_with_items(
        definition: MapDefinition,
        items: BTreeMap<StoreKey, MapEntryFrozen>,
    ) -> Result<Self, Message> {
        if items
            .values()
            .any(|entry| entry.definition() != *definition.item_type())
        {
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

    /// Creates a new `MapFrozen` from a given `MapEditable` value.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new_from_editable(editable_map: &MapEditable) -> Self {
        let definition = editable_map.definition().clone();
        let items = editable_map
            .iter()
            .map(|(key, value)| (key.clone(), MapEntryFrozen::new_from_editable(value)))
            .collect();
        let mut s = Self {
            definition,
            items,
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }

    /// Converts the current `MapFrozen` instance into a `MapEditable` instance.
    #[must_use]
    pub fn thaw(&self) -> MapEditable {
        MapEditable::new(self)
    }

    /// Recomputes and stores the BLAKE3 hash of all entries in this map.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn update_hash(&mut self) {
        let mut h = blake3::Hasher::new();

        h.update(&[0x01]);
        h.update(b"Map");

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

    /// Returns the pre-calculated BLAKE3 hash of the map.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    /// Returns a reference to the item with the specified key if it exists.
    pub fn get<S: AsRef<str>>(&self, key: S) -> Option<&MapEntryFrozen> {
        self.items.get(key.as_ref())
    }

    /// Returns `true` if the map contains an entry with the specified key.
    pub fn contains_key<S: AsRef<str>>(&self, key: S) -> bool {
        self.items.contains_key(key.as_ref())
    }

    /// Returns an iterator over the keys in the map.
    pub fn keys(&self) -> impl Iterator<Item = &StoreKey> {
        self.items.keys()
    }

    /// Returns an iterator over the key-item pairs in the map.
    pub fn iter(&self) -> impl Iterator<Item = (&StoreKey, &MapEntryFrozen)> {
        self.items.iter()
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

    /// Replaces the entries of `self` with those of `other` if their definitions are merge compatible.
    ///
    /// Entries are rebuilt from `self`'s definition, then each item's value is merged from `other`.
    ///
    /// `self` keeps its own definition. Returns true if `self` was modified.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub(crate) fn update_value_from(&mut self, other: &Self) -> bool {
        if !self.definition.is_merge_compatible(&other.definition) {
            return false;
        }

        let items: BTreeMap<StoreKey, MapEntryFrozen> = other
            .items
            .iter()
            .map(|(key, other_entry)| {
                let mut entry = self
                    .items
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| MapEntryFrozen::new(self.definition.item_type()));
                entry.update_value_from(other_entry);
                (key.clone(), entry)
            })
            .collect();

        if items == self.items {
            return false;
        }
        self.items = items;
        self.update_hash();
        true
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

impl PartialEq for MapFrozen {
    fn eq(&self, other: &Self) -> bool {
        self.items.len() == other.items.len()
            && self.hash == other.hash
            && self.definition == other.definition
            && self.items == other.items
    }
}

impl PartialEq<&MapFrozen> for MapFrozen {
    fn eq(&self, other: &&MapFrozen) -> bool {
        self == *other
    }
}

impl PartialEq<MapFrozen> for &MapFrozen {
    fn eq(&self, other: &MapFrozen) -> bool {
        *self == other
    }
}

impl TreePrint for MapFrozen {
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
