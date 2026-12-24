use super::datastore::{PyGlobalSettings, PyParameterValues, ScalarInput};
use super::diagnostics::standalone_message_error;
use hrafnix_datastore::editable::{
    ItemEditable, MapEditable, MapItemEditable, TableEditable, TableWithUnitsEditable,
};
use hrafnix_keys::StoreKey;
use hrafnix_message::message::Message;
use pyo3::exceptions::{PyIndexError, PyKeyError, PyTypeError, PyValueError};
use pyo3::prelude::*;

/// Owns the editable datastore copy, not a live document.
#[derive(Clone)]
pub(super) enum Store {
    /// Model-global settings.
    Global(PyGlobalSettings),
    /// Component-instance parameters.
    Parameters(PyParameterValues),
}

impl From<PyGlobalSettings> for Store {
    fn from(value: PyGlobalSettings) -> Self {
        Self::Global(value)
    }
}

impl From<PyParameterValues> for Store {
    fn from(value: PyParameterValues) -> Self {
        Self::Parameters(value)
    }
}

impl Store {
    /// Reads the named item regardless of the datastore's scope.
    fn read<R>(&self, key: &str, read: impl FnOnce(&ItemEditable) -> PyResult<R>) -> PyResult<R> {
        match self {
            Self::Global(store) => store.read_item(key, read),
            Self::Parameters(store) => store.read_item(key, read),
        }
    }

    /// Applies an atomic edit to the named item.
    fn change<R>(
        &self,
        key: &str,
        edit: impl FnOnce(&mut ItemEditable) -> PyResult<R>,
    ) -> PyResult<R> {
        match self {
            Self::Global(store) => store.change_item(key, edit),
            Self::Parameters(store) => store.change_item(key, edit),
        }
    }
}

/// Reports use of a typed accessor on an item of another kind.
fn wrong_kind(key: &str, kind: &str) -> PyErr {
    PyTypeError::new_err(format!("item '{key}' is not {kind}"))
}

/// Reports a missing item, entry, field, or column.
fn missing(key: &str) -> PyErr {
    PyKeyError::new_err(key.to_owned())
}

/// Preserves a Python exception from the callback while using the datastore's checked edit API.
fn nested_edit<R>(
    edit: impl FnOnce(&mut Option<PyResult<R>>) -> Result<(), Message>,
) -> PyResult<R> {
    let mut result = None;
    edit(&mut result).map_err(standalone_message_error)?;
    result.ok_or_else(|| PyValueError::new_err("map edit was not applied"))?
}

/// Dispatches an operation shared by scalar map fields.
macro_rules! scalar_field {
    ($item:expr, $field:expr, |$value:ident| $action:expr) => {
        match $item {
            MapItemEditable::Boolean($value) => $action,
            MapItemEditable::Choice($value) => $action,
            MapItemEditable::File($value) => $action,
            MapItemEditable::Folder($value) => $action,
            MapItemEditable::Integer($value) => $action,
            MapItemEditable::Number($value) => $action,
            MapItemEditable::NumberWithUnits($value) => $action,
            MapItemEditable::String($value) => $action,
            MapItemEditable::Unit($value) => $action,
            MapItemEditable::Table(_) | MapItemEditable::TableWithUnits(_) => {
                Err(wrong_kind($field, "a scalar value"))
            }
        }
    };
}

/// An editable map bound to a parameter or settings copy.
#[pyclass(module = "hrafnix", name = "MapValues")]
#[derive(Clone)]
pub(super) struct PyMapValues {
    /// The editable copy holding the map.
    store: Store,
    /// The map's datastore key.
    key: String,
}

impl PyMapValues {
    /// Resolves a map by key without detaching it from its datastore.
    pub(super) fn new(store: Store, key: String) -> PyResult<Self> {
        let map = Self { store, key };
        map.read(|_| Ok(()))?;
        Ok(map)
    }

    /// Reads the map while its store is locked.
    fn read<R>(&self, read: impl FnOnce(&MapEditable) -> PyResult<R>) -> PyResult<R> {
        self.store.read(&self.key, |item| {
            let ItemEditable::Map(map) = item else {
                return Err(wrong_kind(&self.key, "a map"));
            };
            read(map)
        })
    }

    /// Edits the map through the datastore's checked replacement.
    fn change<R>(&self, edit: impl FnOnce(&mut MapEditable) -> PyResult<R>) -> PyResult<R> {
        self.store.change(&self.key, |item| {
            let ItemEditable::Map(map) = item else {
                return Err(wrong_kind(&self.key, "a map"));
            };
            edit(map)
        })
    }

    /// Resolves a field in a named entry.
    fn read_field<R>(
        &self,
        entry: &str,
        field: &str,
        read: impl FnOnce(&MapItemEditable) -> PyResult<R>,
    ) -> PyResult<R> {
        self.read(|map| {
            read(
                map.get(entry)
                    .ok_or_else(|| missing(entry))?
                    .get(field)
                    .ok_or_else(|| missing(field))?,
            )
        })
    }

    /// Edits one field, preserving the entry and map schemas.
    fn change_field<R>(
        &self,
        entry: &str,
        field: &str,
        edit: impl FnOnce(&mut MapItemEditable) -> PyResult<R>,
    ) -> PyResult<R> {
        self.change(|map| {
            let existing = map.get(entry).ok_or_else(|| missing(entry))?;
            if !existing.contains_key(field) {
                return Err(missing(field));
            }
            nested_edit(|result| {
                map.edit_entry(entry, |record| {
                    record.edit_item(field, |item| {
                        *result = Some(edit(item));
                        Ok(())
                    })
                })
            })
        })
    }
}

#[pymethods]
impl PyMapValues {
    /// Returns a snapshot of the entry keys.
    fn keys(&self) -> PyResult<Vec<String>> {
        self.read(|map| Ok(map.keys().map(ToString::to_string).collect()))
    }

    /// Returns the field names shared by all entries in definition order.
    fn fields(&self) -> PyResult<Vec<String>> {
        self.read(|map| {
            Ok(map
                .definition()
                .iter()
                .map(|(key, _)| key.to_string())
                .collect())
        })
    }

    /// Creates a new entry with schema defaults; rejects duplicate keys.
    fn add_entry(&self, entry: &str) -> PyResult<()> {
        self.change(|map| {
            if map.contains_key(entry) {
                return Err(PyValueError::new_err(format!(
                    "entry '{entry}' already exists"
                )));
            }
            let key = StoreKey::new(entry.into())
                .map_err(|_| PyValueError::new_err(format!("invalid map entry key: '{entry}'")))?;
            map.create(key);
            Ok(())
        })
    }

    /// Removes an entry by key.
    fn remove_entry(&self, entry: &str) -> PyResult<()> {
        self.change(|map| map.remove(entry).map(|_| ()).ok_or_else(|| missing(entry)))
    }

    /// Returns a scalar field's value or expression string.
    fn value(&self, entry: &str, field: &str) -> PyResult<String> {
        self.read_field(entry, field, |item| {
            scalar_field!(item, field, |value| Ok(value.value().to_string()))
        })
    }

    /// Sets a scalar field's value or expression.
    fn set_value(&self, entry: &str, field: &str, value: ScalarInput<'_>) -> PyResult<()> {
        self.change_field(entry, field, |item| {
            let is_float = matches!(
                item,
                MapItemEditable::Number(_) | MapItemEditable::NumberWithUnits(_)
            );
            let input = value.into_expression(field, is_float)?;
            scalar_field!(item, field, |value| {
                value.set(input);
                Ok(())
            })
        })
    }

    /// Returns the selected unit of a numeric field with units.
    fn units(&self, entry: &str, field: &str) -> PyResult<String> {
        self.read_field(entry, field, |item| {
            item.get_number_with_units()
                .map(|value| value.units().to_string())
                .ok_or_else(|| wrong_kind(field, "a number with units"))
        })
    }

    /// Sets the selected unit of a numeric field with units.
    fn set_units(&self, entry: &str, field: &str, units: String) -> PyResult<()> {
        self.change_field(entry, field, |item| {
            item.get_mut_number_with_units()
                .ok_or_else(|| wrong_kind(field, "a number with units"))?
                .set_units(units);
            Ok(())
        })
    }

    /// Returns an editable table field.
    fn table(&self, entry: String, field: String) -> PyResult<PyTableValues> {
        PyTableValues::new(TableLocation::Field(self.clone(), entry, field), false)
    }

    /// Returns an editable table field with column units.
    fn table_with_units(&self, entry: String, field: String) -> PyResult<PyTableValues> {
        PyTableValues::new(TableLocation::Field(self.clone(), entry, field), true)
    }
}

/// Identifies a table without retaining a borrow into editable state.
enum TableLocation {
    /// A value in the datastore.
    Root(Store, String),
    /// A field in a map entry.
    Field(PyMapValues, String, String),
}

/// Allows shared operations over plain and unit-bearing table references.
enum Table<T, U> {
    /// A plain table.
    Plain(T),
    /// A table with units per column.
    WithUnits(U),
}

/// Dispatches an operation available on both table types.
macro_rules! either_table {
    ($table:expr, |$value:ident| $action:expr) => {
        match $table {
            Table::Plain($value) => $action,
            Table::WithUnits($value) => $action,
        }
    };
}

/// Selects the expected table variant at either a datastore key or a map field.
macro_rules! select_table {
    ($item:expr, $kind:ident, $units:expr, $visit:expr, $error:expr) => {
        if $units {
            if let $kind::TableWithUnits(table) = $item {
                $visit(Table::WithUnits(table))
            } else {
                Err($error)
            }
        } else if let $kind::Table(table) = $item {
            $visit(Table::Plain(table))
        } else {
            Err($error)
        }
    };
}

/// An editable table bound to a parameter, settings, or map copy.
#[pyclass(module = "hrafnix", name = "TableValues")]
pub(super) struct PyTableValues {
    /// The table's location in editable state.
    location: TableLocation,
    /// The table kind chosen when the handle was created.
    with_units: bool,
}

impl PyTableValues {
    /// Resolves a top-level table.
    pub(super) fn root(store: Store, key: String, with_units: bool) -> PyResult<Self> {
        Self::new(TableLocation::Root(store, key), with_units)
    }

    /// Resolves a table and checks its expected kind.
    fn new(location: TableLocation, with_units: bool) -> PyResult<Self> {
        let table = Self {
            location,
            with_units,
        };
        table.read(|_| Ok(()))?;
        Ok(table)
    }

    /// Reports a table-kind mismatch.
    fn wrong_table(&self, key: &str) -> PyErr {
        wrong_kind(
            key,
            if self.with_units {
                "a table with units"
            } else {
                "a plain table"
            },
        )
    }

    /// Reads a table through its owner.
    fn read<R>(
        &self,
        read: impl FnOnce(Table<&TableEditable, &TableWithUnitsEditable>) -> PyResult<R>,
    ) -> PyResult<R> {
        match &self.location {
            TableLocation::Root(store, key) => store.read(key, |item| {
                select_table!(
                    item,
                    ItemEditable,
                    self.with_units,
                    read,
                    self.wrong_table(key)
                )
            }),
            TableLocation::Field(map, entry, field) => map.read_field(entry, field, |item| {
                select_table!(
                    item,
                    MapItemEditable,
                    self.with_units,
                    read,
                    self.wrong_table(field)
                )
            }),
        }
    }

    /// Edits a table through its owner's checked mutation.
    fn change<R>(
        &self,
        edit: impl FnOnce(Table<&mut TableEditable, &mut TableWithUnitsEditable>) -> PyResult<R>,
    ) -> PyResult<R> {
        match &self.location {
            TableLocation::Root(store, key) => store.change(key, |item| {
                select_table!(
                    item,
                    ItemEditable,
                    self.with_units,
                    edit,
                    self.wrong_table(key)
                )
            }),
            TableLocation::Field(map, entry, field) => map.change_field(entry, field, |item| {
                select_table!(
                    item,
                    MapItemEditable,
                    self.with_units,
                    edit,
                    self.wrong_table(field)
                )
            }),
        }
    }
}

/// Reports a unit operation applied to a plain table.
fn requires_units() -> PyErr {
    PyTypeError::new_err("this table has no column units")
}

#[pymethods]
impl PyTableValues {
    /// Returns column names in definition order.
    fn columns(&self) -> PyResult<Vec<String>> {
        self.read(|table| {
            either_table!(table, |value| Ok(value
                .definition()
                .iter()
                .map(|(key, _)| key.to_string())
                .collect()))
        })
    }

    /// Returns a detached copy of the rows. Use `set_rows()` or `set_cell()` to edit.
    fn rows(&self) -> PyResult<Vec<Vec<String>>> {
        self.read(|table| {
            either_table!(table, |value| Ok(value
                .rows()
                .iter()
                .map(|row| row.iter().map(ToString::to_string).collect())
                .collect()))
        })
    }

    /// Replaces all rows, requiring exactly one expression per column.
    fn set_rows(&self, rows: Vec<Vec<String>>) -> PyResult<()> {
        self.change(|table| {
            either_table!(table, |value| {
                let columns = value.column_count();
                if let Some((index, _)) = rows
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.len() != columns)
                {
                    return Err(PyValueError::new_err(format!(
                        "row {index} must have {columns} cells"
                    )));
                }
                value.set_rows(rows);
                Ok(())
            })
        })
    }

    /// Sets one cell by zero-based row number and column name.
    fn set_cell(&self, row: usize, column: &str, value: ScalarInput<'_>) -> PyResult<()> {
        self.change(|table| {
            either_table!(table, |data| {
                let index = data
                    .definition()
                    .get_column_index_by_name(column)
                    .ok_or_else(|| missing(column))?;
                data.set_cell_by_index(row, index, value.into_expression(column, true)?)
                    .map_err(|_| PyIndexError::new_err(format!("row {row} out of range")))
            })
        })
    }

    /// Returns the parameter expression associated with the table.
    fn parameter(&self) -> PyResult<String> {
        self.read(|table| either_table!(table, |value| Ok(value.parameter().to_string())))
    }

    /// Sets the parameter expression associated with the table.
    fn set_parameter(&self, parameter: String) -> PyResult<()> {
        self.change(|table| {
            either_table!(table, |value| {
                value.set_parameter(parameter);
                Ok(())
            })
        })
    }

    /// Returns the selected unit for a named column.
    fn units(&self, column: &str) -> PyResult<String> {
        self.read(|table| match table {
            Table::WithUnits(table) => table
                .unit_by_name(column)
                .map(ToString::to_string)
                .ok_or_else(|| missing(column)),
            Table::Plain(_) => Err(requires_units()),
        })
    }

    /// Returns the unit IDs allowed for a named column.
    fn allowed_units(&self, column: &str) -> PyResult<Vec<String>> {
        self.read(|table| match table {
            Table::WithUnits(table) => Ok(table
                .definition()
                .get_str(column)
                .ok_or_else(|| missing(column))?
                .unit_keys()
                .iter()
                .map(ToString::to_string)
                .collect()),
            Table::Plain(_) => Err(requires_units()),
        })
    }

    /// Sets the unit for a named column.
    fn set_units(&self, column: &str, units: String) -> PyResult<()> {
        self.change(|table| match table {
            Table::WithUnits(table) => table
                .set_unit_by_name(column, units)
                .map_err(|_| missing(column)),
            Table::Plain(_) => Err(requires_units()),
        })
    }
}
