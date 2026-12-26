use super::structured::{PyMapValues, PyTableValues, Store};
use hrafnix_datastore::editable::{GlobalObjectEditable, ItemEditable, ParameterObjectEditable};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen};
use pyo3::exceptions::{PyKeyError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{IntoPyDict, PyDict, PyInt, PyIterator};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Returns the stable Python kind name for an editable datastore item.
const fn editable_item_kind(item: &ItemEditable) -> &'static str {
    match item {
        ItemEditable::Boolean(_) => "boolean",
        ItemEditable::Choice(_) => "choice",
        ItemEditable::File(_) => "file",
        ItemEditable::Folder(_) => "folder",
        ItemEditable::Integer(_) => "integer",
        ItemEditable::Map(_) => "map",
        ItemEditable::Number(_) => "number",
        ItemEditable::NumberWithUnits(_) => "number_with_units",
        ItemEditable::String(_) => "string",
        ItemEditable::Table(_) => "table",
        ItemEditable::TableWithUnits(_) => "table_with_units",
        ItemEditable::Unit(_) => "unit",
        ItemEditable::Separator(_) => "separator",
    }
}

/// Extracts the string expression or value from a scalar editable item.
fn editable_scalar_value(item: &ItemEditable) -> Option<String> {
    let value = match item {
        ItemEditable::Boolean(v) => v.value(),
        ItemEditable::Choice(v) => v.value(),
        ItemEditable::File(v) => v.value(),
        ItemEditable::Folder(v) => v.value(),
        ItemEditable::Integer(v) => v.value(),
        ItemEditable::Number(v) => v.value(),
        ItemEditable::NumberWithUnits(v) => v.value(),
        ItemEditable::String(v) => v.value(),
        ItemEditable::Unit(v) => v.value(),
        ItemEditable::Map(_)
        | ItemEditable::Table(_)
        | ItemEditable::TableWithUnits(_)
        | ItemEditable::Separator(_) => return None,
    };
    Some(value.to_string())
}

/// Extracts the selected unit identifier from a unit-bearing editable item.
fn editable_item_units(item: &ItemEditable) -> Option<String> {
    match item {
        ItemEditable::NumberWithUnits(v) => Some(v.units().to_string()),
        ItemEditable::Boolean(_)
        | ItemEditable::Choice(_)
        | ItemEditable::File(_)
        | ItemEditable::Folder(_)
        | ItemEditable::Integer(_)
        | ItemEditable::Map(_)
        | ItemEditable::Number(_)
        | ItemEditable::String(_)
        | ItemEditable::Table(_)
        | ItemEditable::TableWithUnits(_)
        | ItemEditable::Unit(_)
        | ItemEditable::Separator(_) => None,
    }
}

/// Sets a scalar editable item's string value or expression.
fn set_scalar_value(key: &str, item: &mut ItemEditable, value: String) -> PyResult<()> {
    match item {
        ItemEditable::Boolean(v) => v.set(value),
        ItemEditable::Choice(v) => v.set(value),
        ItemEditable::File(v) => v.set(value),
        ItemEditable::Folder(v) => v.set(value),
        ItemEditable::Integer(v) => v.set(value),
        ItemEditable::Number(v) => v.set(value),
        ItemEditable::NumberWithUnits(v) => v.set(value),
        ItemEditable::String(v) => v.set(value),
        ItemEditable::Unit(v) => v.set(value),
        ItemEditable::Map(_)
        | ItemEditable::Table(_)
        | ItemEditable::TableWithUnits(_)
        | ItemEditable::Separator(_) => {
            return Err(PyTypeError::new_err(format!(
                "item '{key}' is not a scalar value"
            )));
        }
    }
    Ok(())
}

/// A scalar value accepted from Python: an expression string or a plain literal.
#[derive(FromPyObject)]
pub(super) enum ScalarInput<'py> {
    /// A Python `bool`, written as `true` or `false`.
    Bool(bool),
    /// A Python `int`.
    Int(Bound<'py, PyInt>),
    /// A Python `float`.
    Float(f64),
    /// An expression string, stored verbatim.
    Expression(String),
}

impl ScalarInput<'_> {
    /// Converts this value into an expression string suited to `item`'s kind.
    pub(super) fn into_expression(self, key: &str, is_float_item: bool) -> PyResult<String> {
        match self {
            Self::Bool(value) => Ok(value.to_string()),
            Self::Int(value) => {
                let value = value.extract::<i64>()?;
                if is_float_item {
                    Ok(format!("{value}.0"))
                } else if value == i64::MIN {
                    // The expression parser reads the positive magnitude before applying unary
                    // minus, which would overflow i64 and fall back to a float literal.
                    Ok(format!("{} - 1", i64::MIN + 1))
                } else {
                    Ok(value.to_string())
                }
            }
            Self::Float(value) if value.is_finite() => Ok(format!("{value:?}")),
            Self::Float(value) => Err(PyValueError::new_err(format!(
                "item '{key}' cannot be set to non-finite value {value}"
            ))),
            Self::Expression(value) => Ok(value),
        }
    }
}

/// Returns an editable item's human-readable description.
fn editable_item_description(item: &ItemEditable) -> String {
    let description = match item {
        ItemEditable::Boolean(v) => v.definition().description(),
        ItemEditable::Choice(v) => v.definition().description(),
        ItemEditable::File(v) => v.definition().description(),
        ItemEditable::Folder(v) => v.definition().description(),
        ItemEditable::Integer(v) => v.definition().description(),
        ItemEditable::Map(v) => v.definition().description(),
        ItemEditable::Number(v) => v.definition().description(),
        ItemEditable::NumberWithUnits(v) => v.definition().description(),
        ItemEditable::String(v) => v.definition().description(),
        ItemEditable::Table(v) => v.definition().description(),
        ItemEditable::TableWithUnits(v) => v.definition().description(),
        ItemEditable::Unit(v) => v.definition().description(),
        ItemEditable::Separator(v) => v.definition().description(),
    };
    description.to_string()
}

/// Returns the unit identifiers accepted by a unit-bearing editable item.
fn editable_item_allowed_units(key: &str, item: &ItemEditable) -> PyResult<Vec<String>> {
    match item {
        ItemEditable::NumberWithUnits(v) => Ok(v
            .definition()
            .unit_keys()
            .iter()
            .map(ToString::to_string)
            .collect()),
        ItemEditable::Unit(v) => Ok(v
            .definition()
            .ids()
            .iter()
            .map(|id| id.string_id().to_string())
            .collect()),
        ItemEditable::Boolean(_)
        | ItemEditable::Choice(_)
        | ItemEditable::File(_)
        | ItemEditable::Folder(_)
        | ItemEditable::Integer(_)
        | ItemEditable::Map(_)
        | ItemEditable::Number(_)
        | ItemEditable::String(_)
        | ItemEditable::Table(_)
        | ItemEditable::TableWithUnits(_)
        | ItemEditable::Separator(_) => Err(PyTypeError::new_err(format!(
            "item '{key}' does not have units"
        ))),
    }
}

/// Returns the choice identifiers accepted by a choice editable item.
fn editable_item_choices(key: &str, item: &ItemEditable) -> PyResult<Vec<String>> {
    match item {
        ItemEditable::Choice(v) => Ok(v
            .definition()
            .ids()
            .iter()
            .map(ToString::to_string)
            .collect()),
        ItemEditable::Boolean(_)
        | ItemEditable::File(_)
        | ItemEditable::Folder(_)
        | ItemEditable::Integer(_)
        | ItemEditable::Map(_)
        | ItemEditable::Number(_)
        | ItemEditable::NumberWithUnits(_)
        | ItemEditable::String(_)
        | ItemEditable::Table(_)
        | ItemEditable::TableWithUnits(_)
        | ItemEditable::Unit(_)
        | ItemEditable::Separator(_) => Err(PyTypeError::new_err(format!(
            "item '{key}' is not a choice"
        ))),
    }
}

/// Sets the selected unit identifier on a unit-bearing editable item.
fn set_item_units(key: &str, item: &mut ItemEditable, units: String) -> PyResult<()> {
    match item {
        ItemEditable::NumberWithUnits(v) => {
            v.set_units(units);
            Ok(())
        }
        ItemEditable::Boolean(_)
        | ItemEditable::Choice(_)
        | ItemEditable::File(_)
        | ItemEditable::Folder(_)
        | ItemEditable::Integer(_)
        | ItemEditable::Map(_)
        | ItemEditable::Number(_)
        | ItemEditable::String(_)
        | ItemEditable::Table(_)
        | ItemEditable::TableWithUnits(_)
        | ItemEditable::Unit(_)
        | ItemEditable::Separator(_) => Err(PyTypeError::new_err(format!(
            "item '{key}' does not have units"
        ))),
    }
}

/// Locks a mutex, recovering the inner value if a previous thread panicked.
fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Defines an editable `PyO3` datastore wrapper that internally thaws from and freezes to its
/// corresponding frozen datastore object.
macro_rules! define_datastore_object {
    (
        $py_type:ident,
        $frozen_rs:ty,
        $editable_rs:ty,
        $py_name:literal,
        $doc:literal
    ) => {
        #[doc = $doc]
        #[pyclass(module = "hrafnix", name = $py_name, eq)]
        #[derive(Debug, Clone)]
        pub(super) struct $py_type {
            /// Shared editable state so `owner.parameters[key] = value` mutates `owner` in place.
            inner: Arc<Mutex<$editable_rs>>,
        }

        impl PartialEq for $py_type {
            fn eq(&self, other: &Self) -> bool {
                if Arc::ptr_eq(&self.inner, &other.inner) {
                    return true;
                }
                let left = lock_unpoisoned(&self.inner).clone();
                left == *lock_unpoisoned(&other.inner)
            }
        }

        impl $py_type {
            /// Reads one item under the datastore lock.
            pub(super) fn read_item<R>(
                &self,
                key: &str,
                read: impl FnOnce(&ItemEditable) -> PyResult<R>,
            ) -> PyResult<R> {
                let guard = lock_unpoisoned(&self.inner);
                read(
                    guard
                        .get(key)
                        .ok_or_else(|| PyKeyError::new_err(key.to_owned()))?,
                )
            }

            /// Applies an edit atomically without changing the item's schema.
            pub(super) fn change_item<R>(
                &self,
                key: &str,
                change: impl FnOnce(&mut ItemEditable) -> PyResult<R>,
            ) -> PyResult<R> {
                let mut guard = lock_unpoisoned(&self.inner);
                let mut value = guard
                    .get(key)
                    .cloned()
                    .ok_or_else(|| PyKeyError::new_err(key.to_owned()))?;
                let result = change(&mut value)?;
                guard
                    .edit_item(key, |target| {
                        *target = value;
                        Ok(())
                    })
                    .map_err(|_| {
                        PyValueError::new_err(format!("cannot replace the schema of '{key}'"))
                    })?;
                Ok(result)
            }

            /// Thaws a frozen datastore object into an editable Python handle.
            #[allow(dead_code, reason = "Shared macro across all datastore object types")]
            pub(super) fn from_frozen(frozen: &$frozen_rs) -> Self {
                Self {
                    inner: Arc::new(Mutex::new(frozen.thaw())),
                }
            }

            /// Returns an independent editable copy that shares no state with `self`.
            pub(super) fn detached(&self) -> Self {
                Self {
                    inner: Arc::new(Mutex::new(lock_unpoisoned(&self.inner).clone())),
                }
            }

            /// Freezes the current editable state into a frozen datastore object for submission.
            #[allow(dead_code, reason = "Shared macro across all datastore object types")]
            pub(super) fn to_frozen(&self) -> $frozen_rs {
                lock_unpoisoned(&self.inner).freeze()
            }

            /// Merges values from `other` into this editable object while preserving its schema.
            #[allow(dead_code, reason = "Shared macro across all datastore object types")]
            pub(super) fn merge_from(&self, other: &Self) {
                if Arc::ptr_eq(&self.inner, &other.inner) {
                    return;
                }
                let incoming = other.to_frozen();
                let mut target = lock_unpoisoned(&self.inner);
                let mut merged = target.freeze();
                merged.merge_from(&incoming);
                *target = merged.thaw();
            }
        }

        #[pymethods]
        impl $py_type {
            /// Returns an editable map bound to this datastore copy.
            fn map(&self, key: String) -> PyResult<PyMapValues> {
                PyMapValues::new(Store::from(self.clone()), key)
            }

            /// Returns an editable plain or unit-bearing table bound to this datastore copy.
            fn table(&self, key: String) -> PyResult<PyTableValues> {
                PyTableValues::root(Store::from(self.clone()), key)
            }

            /// Returns all item keys in definition order.
            fn keys(&self) -> Vec<String> {
                lock_unpoisoned(&self.inner)
                    .keys()
                    .map(ToString::to_string)
                    .collect()
            }

            /// Returns the item kind identifier for the given key.
            fn item_kind(&self, key: &str) -> PyResult<&'static str> {
                let guard = lock_unpoisoned(&self.inner);
                let Some(item) = guard.get(key) else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                Ok(editable_item_kind(item))
            }

            /// Returns the scalar expression or value string for the given key.
            fn value(&self, key: &str) -> PyResult<String> {
                let guard = lock_unpoisoned(&self.inner);
                let Some(item) = guard.get(key) else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                editable_scalar_value(item).ok_or_else(|| {
                    PyTypeError::new_err(format!("item '{key}' is not a scalar value"))
                })
            }

            /// Updates the value for the given key from an expression string, `bool`, `int`, or
            /// `float`.
            fn set_value(&self, key: &str, value: ScalarInput<'_>) -> PyResult<()> {
                let mut guard = lock_unpoisoned(&self.inner);
                let Some(mut item) = guard.get(key).cloned() else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                let is_float = matches!(
                    item,
                    ItemEditable::Number(_) | ItemEditable::NumberWithUnits(_)
                );
                let value = value.into_expression(key, is_float)?;
                set_scalar_value(key, &mut item, value)?;
                guard
                    .edit_item(key, |target| {
                        *target = item;
                        Ok(())
                    })
                    .map_err(|_| PyKeyError::new_err(key.to_owned()))
            }

            /// Returns the selected unit ID for a unit-bearing item, or `None` otherwise.
            fn units(&self, key: &str) -> PyResult<Option<String>> {
                let guard = lock_unpoisoned(&self.inner);
                let Some(item) = guard.get(key) else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                Ok(editable_item_units(item))
            }

            /// Updates the selected unit ID on a unit-bearing item.
            fn set_units(&self, key: &str, units: String) -> PyResult<()> {
                let mut guard = lock_unpoisoned(&self.inner);
                let Some(mut item) = guard.get(key).cloned() else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                set_item_units(key, &mut item, units)?;
                guard
                    .edit_item(key, |target| {
                        *target = item;
                        Ok(())
                    })
                    .map_err(|_| PyKeyError::new_err(key.to_owned()))
            }

            /// Returns the human-readable description for the given key.
            fn description(&self, key: &str) -> PyResult<String> {
                let guard = lock_unpoisoned(&self.inner);
                let Some(item) = guard.get(key) else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                Ok(editable_item_description(item))
            }

            /// Returns the unit IDs accepted by a unit-bearing item.
            fn allowed_units(&self, key: &str) -> PyResult<Vec<String>> {
                let guard = lock_unpoisoned(&self.inner);
                let Some(item) = guard.get(key) else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                editable_item_allowed_units(key, item)
            }

            /// Returns the choice IDs accepted by a choice item.
            fn choices(&self, key: &str) -> PyResult<Vec<String>> {
                let guard = lock_unpoisoned(&self.inner);
                let Some(item) = guard.get(key) else {
                    return Err(PyKeyError::new_err(key.to_owned()));
                };
                editable_item_choices(key, item)
            }

            /// Returns the scalar value for `key`, or `default` if the key is missing.
            #[pyo3(signature = (key, default = None))]
            fn get(&self, key: &str, default: Option<String>) -> PyResult<Option<String>> {
                if !self.__contains__(key) {
                    return Ok(default);
                }
                self.value(key).map(Some)
            }

            /// Returns all scalar item values in definition order.
            fn values(&self) -> Vec<String> {
                self.items().into_iter().map(|(_, value)| value).collect()
            }

            /// Returns `(key, value)` pairs for all scalar items in definition order.
            fn items(&self) -> Vec<(String, String)> {
                let guard = lock_unpoisoned(&self.inner);
                guard
                    .keys()
                    .filter_map(|key| {
                        let value = editable_scalar_value(guard.get(key.as_str())?)?;
                        Some((key.to_string(), value))
                    })
                    .collect()
            }

            /// Returns a dictionary of all scalar item values in definition order.
            fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
                self.items().into_py_dict(py)
            }

            /// Returns a mapping of selected unit IDs for unit-bearing items.
            fn unit_values(&self) -> BTreeMap<String, String> {
                lock_unpoisoned(&self.inner)
                    .iter()
                    .filter_map(|(key, item)| Some((key.to_string(), editable_item_units(item)?)))
                    .collect()
            }

            /// Resets a single item to its definition default.
            fn reset_item(&self, key: &str) -> PyResult<()> {
                let mut guard = lock_unpoisoned(&self.inner);
                if !guard.contains_key(key) {
                    return Err(PyKeyError::new_err(key.to_owned()));
                }
                guard
                    .edit_item(key, |target| {
                        target.reset_to_default();
                        Ok(())
                    })
                    .map_err(|_| PyKeyError::new_err(key.to_owned()))
            }

            /// Resets all items to their definition defaults.
            fn reset_to_defaults(&self) {
                lock_unpoisoned(&self.inner).reset_to_defaults();
            }

            /// Returns the scalar expression or value string for `key`.
            fn __getitem__(&self, key: &str) -> PyResult<String> {
                self.value(key)
            }

            /// Updates the value for `key` from an expression string, `bool`, `int`, or `float`.
            fn __setitem__(&self, key: &str, value: ScalarInput<'_>) -> PyResult<()> {
                self.set_value(key, value)
            }

            /// Iterates over item keys in definition order.
            fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
                pyo3::types::PyList::new(py, self.keys())?.try_iter()
            }

            /// Returns whether `key` exists in this object.
            fn __contains__(&self, key: &str) -> bool {
                lock_unpoisoned(&self.inner).contains_key(key)
            }

            /// Returns the number of items in this object.
            fn __len__(&self) -> usize {
                lock_unpoisoned(&self.inner).count()
            }

            /// Returns a concise debug representation.
            fn __repr__(&self) -> String {
                let values: BTreeMap<_, _> = self.items().into_iter().collect();
                format!("{}({values:?})", $py_name)
            }
        }
    };
}

define_datastore_object!(
    PyGlobalSettings,
    GlobalObjectFrozen,
    GlobalObjectEditable,
    "GlobalSettings",
    "Editable global settings for a model. Submit changes via `model.update_global_settings()`."
);

define_datastore_object!(
    PyParameterValues,
    ParameterObjectFrozen,
    ParameterObjectEditable,
    "ParameterValues",
    "Editable parameter values for a component instance. Submit via `update_component()` or `update_component_parameters()`."
);
