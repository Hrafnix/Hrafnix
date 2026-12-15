use crate::definition::ItemDefinitionType;
use crate::editable::ItemEditable;
use crate::frozen::{
    BooleanFrozen, ChoiceFrozen, FileFrozen, FolderFrozen, IntegerFrozen, MapFrozen, NumberFrozen,
    NumberWithUnitsFrozen, SeparatorFrozen, StringFrozen, TabFrozen, TableFrozen,
    TableWithUnitsFrozen, UnitFrozen,
};
use crate::traits::TreePrint;
use hrafnix_shareable_string::SharedStringStore;

/// Represents a parameter value in the frozen data.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemFrozen {
    /// A boolean parameter.
    Boolean(BooleanFrozen),
    /// A choice parameter.
    Choice(ChoiceFrozen),
    /// A file parameter.
    File(FileFrozen),
    /// A folder parameter.
    Folder(FolderFrozen),
    /// An integer parameter.
    Integer(IntegerFrozen),
    /// A map parameter.
    Map(MapFrozen),
    /// A number parameter.
    Number(NumberFrozen),
    /// A number parameter with units.
    NumberWithUnits(NumberWithUnitsFrozen),
    /// A string parameter.
    String(StringFrozen),
    /// A table parameter.
    Table(TableFrozen),
    /// A table parameter with units.
    TableWithUnits(TableWithUnitsFrozen),
    /// A unit parameter.
    Unit(UnitFrozen),
    /// A tab structural element.
    Tab(TabFrozen),
    /// A separator structural element.
    Separator(SeparatorFrozen),
}

impl ItemFrozen {
    /// Returns the parameter definition.
    #[must_use]
    pub fn definition(&self) -> ItemDefinitionType {
        match self {
            ItemFrozen::Boolean(b) => ItemDefinitionType::Boolean(b.definition().clone()),
            ItemFrozen::Choice(c) => ItemDefinitionType::Choice(c.definition().clone()),
            ItemFrozen::File(f) => ItemDefinitionType::File(f.definition().clone()),
            ItemFrozen::Folder(f) => ItemDefinitionType::Folder(f.definition().clone()),
            ItemFrozen::Integer(i) => ItemDefinitionType::Integer(i.definition().clone()),
            ItemFrozen::Map(m) => ItemDefinitionType::Map(m.definition().clone()),
            ItemFrozen::Number(n) => ItemDefinitionType::Number(n.definition().clone()),
            ItemFrozen::NumberWithUnits(nwu) => {
                ItemDefinitionType::NumberWithUnits(nwu.definition().clone())
            }
            ItemFrozen::String(s) => ItemDefinitionType::String(s.definition().clone()),
            ItemFrozen::Table(t) => ItemDefinitionType::Table(t.definition().clone()),
            ItemFrozen::TableWithUnits(twu) => {
                ItemDefinitionType::TableWithUnits(twu.definition().clone())
            }
            ItemFrozen::Unit(u) => ItemDefinitionType::Unit(u.definition().clone()),
            ItemFrozen::Tab(t) => ItemDefinitionType::Tab(t.definition().clone()),
            ItemFrozen::Separator(s) => ItemDefinitionType::Separator(s.definition().clone()),
        }
    }

    /// Returns the pre-calculated BLAKE3 hash of the parameter.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        match self {
            Self::Boolean(b) => b.hash(),
            Self::Choice(c) => c.hash(),
            Self::File(f) => f.hash(),
            Self::Folder(f) => f.hash(),
            Self::Integer(i) => i.hash(),
            Self::Map(m) => m.hash(),
            Self::Number(n) => n.hash(),
            Self::NumberWithUnits(nwu) => nwu.hash(),
            Self::String(s) => s.hash(),
            Self::Table(t) => t.hash(),
            Self::TableWithUnits(twu) => twu.hash(),
            Self::Unit(u) => u.hash(),
            Self::Tab(t) => t.hash(),
            Self::Separator(s) => s.hash(),
        }
    }

    /// Converts the current `ItemFrozen` instance into an `ItemEditable` instance.
    #[must_use]
    pub fn thaw(&self) -> ItemEditable {
        ItemEditable::new_from_frozen(self)
    }

    /// Returns the boolean value if this parameter is a boolean parameter.
    #[must_use]
    pub const fn get_boolean(&self) -> Option<&BooleanFrozen> {
        match self {
            Self::Boolean(b) => Some(b),
            Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the choice value if this parameter is a choice parameter.
    #[must_use]
    pub const fn get_choice(&self) -> Option<&ChoiceFrozen> {
        match self {
            Self::Choice(c) => Some(c),
            Self::Boolean(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the unit value if this parameter is a unit parameter.
    #[must_use]
    pub const fn get_unit(&self) -> Option<&UnitFrozen> {
        match self {
            Self::Unit(unit) => Some(unit),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::TableWithUnits(_) => None,
        }
    }

    /// Returns the file value if this parameter is a file parameter.
    #[must_use]
    pub const fn get_file(&self) -> Option<&FileFrozen> {
        match self {
            Self::File(f) => Some(f),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the folder value if this parameter is a folder parameter.
    #[must_use]
    pub const fn get_folder(&self) -> Option<&FolderFrozen> {
        match self {
            Self::Folder(folder) => Some(folder),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the integer value if this parameter is an integer parameter.
    #[must_use]
    pub const fn get_integer(&self) -> Option<&IntegerFrozen> {
        match self {
            Self::Integer(integer) => Some(integer),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the map value if this parameter is a map parameter.
    #[must_use]
    pub const fn get_map(&self) -> Option<&MapFrozen> {
        match self {
            Self::Map(m) => Some(m),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the number value if this parameter is a number parameter.
    #[must_use]
    pub const fn get_number(&self) -> Option<&NumberFrozen> {
        match self {
            Self::Number(n) => Some(n),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the number-with-units value if this parameter is a number-with-units parameter.
    #[must_use]
    pub const fn get_number_with_units(&self) -> Option<&NumberWithUnitsFrozen> {
        match self {
            Self::NumberWithUnits(nwu) => Some(nwu),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the string value if this parameter is a string parameter.
    #[must_use]
    pub const fn get_string(&self) -> Option<&StringFrozen> {
        match self {
            Self::String(s) => Some(s),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the table value if this parameter is a table parameter.
    #[must_use]
    pub const fn get_table(&self) -> Option<&TableFrozen> {
        match self {
            Self::Table(t) => Some(t),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the table-with-units value if this parameter is a table-with-units parameter.
    #[must_use]
    pub const fn get_table_with_units(&self) -> Option<&TableWithUnitsFrozen> {
        match self {
            Self::TableWithUnits(twu) => Some(twu),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::Tab(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the tab element if this item is a tab.
    #[must_use]
    pub const fn get_tab(&self) -> Option<&TabFrozen> {
        match self {
            Self::Tab(tab) => Some(tab),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Separator(_)
            | Self::Unit(_) => None,
        }
    }

    /// Returns the separator element if this item is a separator.
    #[must_use]
    pub const fn get_separator(&self) -> Option<&SeparatorFrozen> {
        match self {
            Self::Separator(separator) => Some(separator),
            Self::Boolean(_)
            | Self::Choice(_)
            | Self::File(_)
            | Self::Folder(_)
            | Self::Integer(_)
            | Self::Map(_)
            | Self::Number(_)
            | Self::NumberWithUnits(_)
            | Self::String(_)
            | Self::Table(_)
            | Self::TableWithUnits(_)
            | Self::Tab(_)
            | Self::Unit(_) => None,
        }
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
            (Self::Map(a), Self::Map(b)) => a.update_value_from(b),
            (Self::Number(a), Self::Number(b)) => a.update_value_from(b),
            (Self::NumberWithUnits(a), Self::NumberWithUnits(b)) => a.update_value_from(b),
            (Self::String(a), Self::String(b)) => a.update_value_from(b),
            (Self::Table(a), Self::Table(b)) => a.update_value_from(b),
            (Self::TableWithUnits(a), Self::TableWithUnits(b)) => a.update_value_from(b),
            (Self::Unit(a), Self::Unit(b)) => a.update_value_from(b),
            (Self::Tab(a), Self::Tab(b)) => a.update_value_from(b),
            (Self::Separator(a), Self::Separator(b)) => a.update_value_from(b),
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
            Self::Map(value) => value.launder(store),
            Self::Number(value) => value.launder(store),
            Self::NumberWithUnits(value) => value.launder(store),
            Self::String(value) => value.launder(store),
            Self::Table(value) => value.launder(store),
            Self::TableWithUnits(value) => value.launder(store),
            Self::Unit(value) => value.launder(store),
            Self::Tab(value) => value.launder(store),
            Self::Separator(value) => value.launder(store),
        }
    }
}

impl TreePrint for ItemFrozen {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        match self {
            Self::Boolean(boolean) => boolean.tree_print(f, label, prefix, last),
            Self::Choice(choice) => choice.tree_print(f, label, prefix, last),
            Self::File(file) => file.tree_print(f, label, prefix, last),
            Self::Folder(folder) => folder.tree_print(f, label, prefix, last),
            Self::Integer(integer) => integer.tree_print(f, label, prefix, last),
            Self::Map(map) => map.tree_print(f, label, prefix, last),
            Self::Number(number) => number.tree_print(f, label, prefix, last),
            Self::NumberWithUnits(number_with_units) => {
                number_with_units.tree_print(f, label, prefix, last)
            }
            Self::String(basic) => basic.tree_print(f, label, prefix, last),
            Self::Table(table) => table.tree_print(f, label, prefix, last),
            Self::TableWithUnits(table_with_units) => {
                table_with_units.tree_print(f, label, prefix, last)
            }
            Self::Unit(unit) => unit.tree_print(f, label, prefix, last),
            Self::Tab(tab) => tab.tree_print(f, label, prefix, last),
            Self::Separator(separator) => separator.tree_print(f, label, prefix, last),
        }
    }
}
