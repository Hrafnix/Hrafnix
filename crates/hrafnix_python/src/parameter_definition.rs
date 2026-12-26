use super::diagnostics::{message_error, standalone_message_error};
use hrafnix_datastore::definition::{
    BooleanDefinition, ChoiceDefinition, ChoiceItemDefinition, FileDefinition, FolderDefinition,
    IntegerConstraint, IntegerConstraintEnum, IntegerDefinition, ItemDefinitionType, MapDefinition,
    MapItemDefault, MapItemDefinition, NumberConstraint, NumberConstraintEnum, NumberDefinition,
    NumberWithUnitsDefinition, ParameterObjectDefinition, SeparatorDefinition, StringDefinition,
    TableColumnRequirement, TableDefinition, TableWithUnitsDefinition, UnitDefinition,
    VariableObjectDefinition,
};
use hrafnix_keys::{ParameterKey, StoreKey};
use hrafnix_message::message::{MessageCategory, MessageLevel};
use hrafnix_message::message_builder::MessageBuilder;
use hrafnix_shareable_string::{ShareableString, SharedStringTranslationMap};
use hrafnix_units::UnitId;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::collections::{BTreeMap, BTreeSet};

/// A scalar expression or table rows used to override a map field's default.
#[derive(FromPyObject, IntoPyObject)]
enum MapDefault {
    /// A scalar expression.
    Scalar(String),
    /// Rows for a table field.
    Rows(Vec<Vec<String>>),
}

/// An inclusive or exclusive numeric bound.
type BoundValue<T> = (T, bool);

/// Builds a datastore constraint from two optional bounds.
macro_rules! constraint_from_bounds {
    ($constraint:ident, $minimum:expr, $maximum:expr) => {
        match ($minimum, $maximum) {
            (Some((min, min_inclusive)), Some((max, max_inclusive))) => {
                $constraint::range(min, max, min_inclusive, max_inclusive)
            }
            (Some((value, inclusive)), None) => $constraint::min(value, inclusive),
            (None, Some((value, inclusive))) => $constraint::max(value, inclusive),
            (None, None) => $constraint::none(),
        }
    };
}

/// Extracts either integer or floating-point constraint bounds.
macro_rules! bounds_from_constraint {
    ($constraint:ident, $value:expr) => {
        match $value {
            $constraint::None => (None, None),
            $constraint::Min { min, inclusive } => (Some((min, inclusive)), None),
            $constraint::Max { max, inclusive } => (None, Some((max, inclusive))),
            $constraint::Range {
                min,
                max,
                min_inclusive,
                max_inclusive,
            } => (Some((min, min_inclusive)), Some((max, max_inclusive))),
        }
    };
}

/// Rejects inverted or empty integer bounds before passing them to the datastore.
fn integer_constraint(
    minimum: Option<BoundValue<i64>>,
    maximum: Option<BoundValue<i64>>,
) -> PyResult<IntegerConstraint> {
    if let (Some((min, min_inclusive)), Some((max, max_inclusive))) = (minimum, maximum) {
        if min > max {
            return Err(PyValueError::new_err(
                "minimum bound must not exceed maximum bound",
            ));
        }
        let contains_value = match (min_inclusive, max_inclusive) {
            (true, true) => true,
            (false, false) => min.checked_add(1).is_some_and(|next| next < max),
            _ => min < max,
        };
        if !contains_value {
            return Err(PyValueError::new_err(
                "numeric bounds define an empty range",
            ));
        }
    } else if matches!(minimum, Some((i64::MAX, false)))
        || matches!(maximum, Some((i64::MIN, false)))
    {
        return Err(PyValueError::new_err(
            "numeric bounds define an empty range",
        ));
    }
    Ok(constraint_from_bounds!(IntegerConstraint, minimum, maximum))
}

/// Rejects non-finite, inverted, or empty float bounds before passing them to the datastore.
fn number_constraint(
    minimum: Option<BoundValue<f64>>,
    maximum: Option<BoundValue<f64>>,
) -> PyResult<NumberConstraint> {
    if [minimum, maximum]
        .into_iter()
        .flatten()
        .any(|(value, _)| !value.is_finite())
    {
        return Err(PyValueError::new_err("numeric bounds must be finite"));
    }
    if let (Some((min, min_inclusive)), Some((max, max_inclusive))) = (minimum, maximum) {
        if min > max {
            return Err(PyValueError::new_err(
                "minimum bound must not exceed maximum bound",
            ));
        }
        let contains_value = match (min_inclusive, max_inclusive) {
            (true, true) => true,
            (false, false) => min.next_up() < max,
            _ => min < max,
        };
        if !contains_value {
            return Err(PyValueError::new_err(
                "numeric bounds define an empty range",
            ));
        }
    } else if matches!(minimum, Some((min, false)) if !min.next_up().is_finite())
        || matches!(maximum, Some((max, false)) if !max.next_down().is_finite())
    {
        return Err(PyValueError::new_err(
            "numeric bounds define an empty range",
        ));
    }
    Ok(constraint_from_bounds!(NumberConstraint, minimum, maximum))
}

/// Resolves a runtime unit ID such as `u_length_meter`.
fn unit_id(key: &str) -> PyResult<UnitId> {
    UnitId::from_unit_id_str(key)
        .ok_or_else(|| PyValueError::new_err(format!("unknown unit ID: '{key}'")))
}

/// Validates a field, entry, column, or choice key.
fn store_key(key: &str) -> PyResult<StoreKey> {
    StoreKey::new(key.into()).map_err(standalone_message_error)
}

/// Rejects duplicate named children rather than letting builders overwrite them.
fn check_unique<'a>(keys: impl IntoIterator<Item = &'a str>, kind: &str) -> PyResult<()> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            return Err(PyValueError::new_err(format!("duplicate {kind}: '{key}'")));
        }
    }
    Ok(())
}

/// Validates the width of each default table row.
fn check_rows(rows: &[Vec<String>], columns: usize) -> PyResult<()> {
    if let Some((row, _)) = rows
        .iter()
        .enumerate()
        .find(|(_, cells)| cells.len() != columns)
    {
        return Err(PyValueError::new_err(format!(
            "default row {row} must have {columns} cells"
        )));
    }
    Ok(())
}

/// Copies expression strings from a Rust table.
fn copy_rows(rows: &[Vec<ShareableString>]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(ToString::to_string).collect())
        .collect()
}

/// Maps the Python spelling of a row ordering requirement to its native type.
fn column_requirement(requirement: &str) -> PyResult<TableColumnRequirement> {
    match requirement {
        "none" => Ok(TableColumnRequirement::None),
        "constant_or_increasing" => Ok(TableColumnRequirement::ConstantOrIncreasing),
        "increasing" => Ok(TableColumnRequirement::Increasing),
        "constant_or_decreasing" => Ok(TableColumnRequirement::ConstantOrDecreasing),
        "decreasing" => Ok(TableColumnRequirement::Decreasing),
        "constant" => Ok(TableColumnRequirement::Constant),
        _ => Err(PyValueError::new_err(format!(
            "unknown column requirement: '{requirement}'"
        ))),
    }
}

/// Returns the Python spelling of a native row ordering requirement.
const fn requirement_name(requirement: TableColumnRequirement) -> &'static str {
    match requirement {
        TableColumnRequirement::None => "none",
        TableColumnRequirement::ConstantOrIncreasing => "constant_or_increasing",
        TableColumnRequirement::Increasing => "increasing",
        TableColumnRequirement::ConstantOrDecreasing => "constant_or_decreasing",
        TableColumnRequirement::Decreasing => "decreasing",
        TableColumnRequirement::Constant => "constant",
    }
}

/// Returns the default a map entry inherits for an omitted field.
fn field_default(field: &MapItemDefinition) -> MapDefault {
    let scalar = match field {
        MapItemDefinition::Boolean(item) => item.default_value_ref(),
        MapItemDefinition::Choice(item) => item.default_value_ref(),
        MapItemDefinition::File(item) => item.default_value_ref(),
        MapItemDefinition::Folder(item) => item.default_value_ref(),
        MapItemDefinition::Integer(item) => item.default_value_ref(),
        MapItemDefinition::Number(item) => item.default_value_ref(),
        MapItemDefinition::NumberWithUnits(item) => item.default_value_ref(),
        MapItemDefinition::String(item) => item.default_value_ref(),
        MapItemDefinition::Unit(item) => item.default_value_ref(),
        MapItemDefinition::Table(item) => {
            return MapDefault::Rows(item.default_table().map(copy_rows).unwrap_or_default());
        }
        MapItemDefinition::TableWithUnits(item) => {
            return MapDefault::Rows(item.default_table().map(copy_rows).unwrap_or_default());
        }
    };
    MapDefault::Scalar(scalar.to_string())
}

/// Converts between top-level and map field definitions.
macro_rules! convert_map_field {
    ($value:expr, $from:ident, $to:ident $(, $pattern:pat => $error:expr)?) => {
        match $value {
            $from::Boolean(value) => $to::Boolean(value),
            $from::Choice(value) => $to::Choice(value),
            $from::File(value) => $to::File(value),
            $from::Folder(value) => $to::Folder(value),
            $from::Integer(value) => $to::Integer(value),
            $from::Number(value) => $to::Number(value),
            $from::NumberWithUnits(value) => $to::NumberWithUnits(value),
            $from::String(value) => $to::String(value),
            $from::Table(value) => $to::Table(value),
            $from::TableWithUnits(value) => $to::TableWithUnits(value),
            $from::Unit(value) => $to::Unit(value),
            $($pattern => return Err($error),)?
        }
    };
}

/// An immutable, named definition backed by the native datastore.
#[pyclass(
    module = "hrafnix",
    name = "ParameterDefinition",
    frozen,
    eq,
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PyParameterDefinition {
    /// Key in the component, map, or table that owns this definition.
    #[pyo3(get)]
    key: String,
    /// Owned native definition.
    inner: ItemDefinitionType,
}

/// Renders a numeric `(minimum, maximum)` pair as JSON-native nested lists.
fn describe_bound_pair<'py, T: IntoPyObject<'py>>(
    py: Python<'py>,
    bounds: (Option<BoundValue<T>>, Option<BoundValue<T>>),
) -> PyResult<Py<PyAny>> {
    use pyo3::IntoPyObjectExt as _;
    let render = |bound: Option<BoundValue<T>>| -> PyResult<Py<PyAny>> {
        match bound {
            Some((value, inclusive)) => {
                let list = PyList::empty(py);
                list.append(value.into_py_any(py)?)?;
                list.append(inclusive)?;
                Ok(list.into_any().into())
            }
            None => Ok(py.None()),
        }
    };
    let pair = PyList::empty(py);
    pair.append(render(bounds.0)?)?;
    pair.append(render(bounds.1)?)?;
    Ok(pair.into_any().into())
}

impl PyParameterDefinition {
    /// Renders numeric bounds as nested lists, or `None` for non-numeric kinds.
    fn describe_bounds(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        match &self.inner {
            ItemDefinitionType::Integer(item) => describe_bound_pair(
                py,
                bounds_from_constraint!(IntegerConstraintEnum, item.constraint()),
            ),
            ItemDefinitionType::Number(item) => describe_bound_pair(
                py,
                bounds_from_constraint!(NumberConstraintEnum, item.constraint()),
            ),
            ItemDefinitionType::NumberWithUnits(item) => describe_bound_pair(
                py,
                bounds_from_constraint!(NumberConstraintEnum, item.constraint()),
            ),
            ItemDefinitionType::Boolean(_)
            | ItemDefinitionType::Choice(_)
            | ItemDefinitionType::File(_)
            | ItemDefinitionType::Folder(_)
            | ItemDefinitionType::Map(_)
            | ItemDefinitionType::Separator(_)
            | ItemDefinitionType::String(_)
            | ItemDefinitionType::Table(_)
            | ItemDefinitionType::TableWithUnits(_)
            | ItemDefinitionType::Unit(_) => Ok(py.None()),
        }
    }

    /// Renders all definition properties, recursively describing map fields and table columns.
    fn describe(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("key", self.key.as_str())?;
        dict.set_item("kind", self.kind())?;
        dict.set_item("description", self.description())?;
        dict.set_item("default", self.default())?;
        dict.set_item("bounds", self.describe_bounds(py)?)?;
        dict.set_item("unit_id", self.unit_id())?;
        dict.set_item("boolean_labels", self.boolean_labels().map(|(t, f)| [t, f]))?;
        dict.set_item(
            "choices",
            self.choices().map(|choices| {
                choices
                    .into_iter()
                    .map(|(id, desc)| [id, desc])
                    .collect::<Vec<_>>()
            }),
        )?;
        dict.set_item("is_input", self.is_input())?;
        dict.set_item("extension_filter", self.extension_filter())?;
        dict.set_item(
            "fields",
            self.fields()
                .map(|fields| {
                    fields
                        .iter()
                        .map(|field| field.describe(py))
                        .collect::<PyResult<Vec<_>>>()
                })
                .transpose()?,
        )?;
        dict.set_item("default_entries", self.default_entries())?;
        dict.set_item(
            "columns",
            self.columns()
                .map(|columns| {
                    columns
                        .iter()
                        .map(|column| column.describe(py))
                        .collect::<PyResult<Vec<_>>>()
                })
                .transpose()?,
        )?;
        dict.set_item("requirements", self.requirements())?;
        dict.set_item("default_rows", self.default_rows())?;
        Ok(dict.into())
    }

    /// Associates a key with a native definition.
    fn from_item(key: String, inner: impl Into<ItemDefinitionType>) -> Self {
        Self {
            key,
            inner: inner.into(),
        }
    }

    /// Copies the native definitions in component order.
    pub(super) fn from_domain(definition: &ParameterObjectDefinition) -> Vec<Self> {
        definition
            .iter()
            .map(|(key, item)| Self::from_item(key.to_string(), item.clone()))
            .collect()
    }

    /// Converts to a native definition, rejecting invalid or duplicate parameter keys.
    pub(super) fn to_domain(
        definitions: Vec<Self>,
        translations: &SharedStringTranslationMap,
    ) -> PyResult<ParameterObjectDefinition> {
        let mut builder = ParameterObjectDefinition::builder();
        let mut seen = BTreeSet::new();
        for definition in definitions {
            let key = ParameterKey::new(definition.key.into())
                .map_err(|error| message_error(&error, translations))?;
            if !seen.insert(key.clone()) {
                let error = MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_duplicate_parameter_key",
                )
                .with_param("key", key.as_str())
                .build();
                return Err(message_error(&error, translations));
            }
            builder.insert(key, definition.inner);
        }
        Ok(builder.finish())
    }

    /// Collects typed column definitions and validates their associated requirements.
    fn table_columns<T>(
        columns: Vec<Self>,
        mut requirements: BTreeMap<String, String>,
        extract: impl Fn(ItemDefinitionType) -> Option<T>,
        expected: &str,
    ) -> PyResult<Vec<(StoreKey, T, TableColumnRequirement)>> {
        check_unique(
            columns.iter().map(|column| column.key.as_str()),
            "column key",
        )?;
        let columns = columns
            .into_iter()
            .map(|column| {
                let key = store_key(&column.key)?;
                let requirement = requirements
                    .remove(&column.key)
                    .as_deref()
                    .map(column_requirement)
                    .transpose()?
                    .unwrap_or(TableColumnRequirement::None);
                let definition = extract(column.inner).ok_or_else(|| {
                    PyTypeError::new_err(format!("column '{}' must be {expected}", column.key))
                })?;
                Ok((key, definition, requirement))
            })
            .collect::<PyResult<_>>()?;
        if let Some((key, _)) = requirements.first_key_value() {
            return Err(PyValueError::new_err(format!(
                "requirement for unknown column '{key}'"
            )));
        }
        Ok(columns)
    }
}

#[pymethods]
impl PyParameterDefinition {
    /// Defines a string parameter or map field.
    #[staticmethod]
    #[pyo3(signature = (key, description, default = ""))]
    fn string(key: String, description: &str, default: &str) -> Self {
        Self::from_item(
            key,
            StringDefinition::new_with_default(description, default),
        )
    }

    /// Defines a boolean expression with labels for its two states.
    #[staticmethod]
    #[pyo3(signature = (key, description, default = "false", *, true_description = "True", false_description = "False"))]
    fn boolean(
        key: String,
        description: &str,
        default: &str,
        true_description: &str,
        false_description: &str,
    ) -> Self {
        Self::from_item(
            key,
            BooleanDefinition::new_with_descriptions_and_default(
                description,
                true_description,
                false_description,
                default,
            ),
        )
    }

    /// Defines a choice using ordered `(id, description)` pairs.
    #[staticmethod]
    fn choice(
        key: String,
        description: &str,
        choices: Vec<(String, String)>,
        default: &str,
    ) -> PyResult<Self> {
        check_unique(choices.iter().map(|(key, _)| key.as_str()), "choice ID")?;
        let choices = choices
            .into_iter()
            .map(|(key, description)| Ok(ChoiceItemDefinition::new(store_key(&key)?, description)))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(Self::from_item(
            key,
            ChoiceDefinition::new_with_default(description, choices, default),
        ))
    }

    /// Defines a file expression and optional file-dialog filter.
    #[staticmethod]
    #[pyo3(signature = (key, description, default = "", *, extension_filter = "", is_input = false))]
    fn file(
        key: String,
        description: &str,
        default: &str,
        extension_filter: &str,
        is_input: bool,
    ) -> Self {
        Self::from_item(
            key,
            FileDefinition::new_with_default(description, extension_filter, is_input, default),
        )
    }

    /// Defines a folder expression.
    #[staticmethod]
    #[pyo3(signature = (key, description, default = "", *, is_input = false))]
    fn folder(key: String, description: &str, default: &str, is_input: bool) -> Self {
        Self::from_item(
            key,
            FolderDefinition::new_with_default(description, is_input, default),
        )
    }

    /// Defines an integer expression with optional `(value, inclusive)` bounds.
    #[staticmethod]
    #[pyo3(signature = (key, description, default = "0", *, minimum = None, maximum = None))]
    fn integer(
        key: String,
        description: &str,
        default: &str,
        minimum: Option<BoundValue<i64>>,
        maximum: Option<BoundValue<i64>>,
    ) -> PyResult<Self> {
        Ok(Self::from_item(
            key,
            IntegerDefinition::new_with_constraint_and_default(
                description,
                integer_constraint(minimum, maximum)?,
                default,
            ),
        ))
    }

    /// Defines a number expression with optional `(value, inclusive)` bounds.
    #[staticmethod]
    #[pyo3(signature = (key, description, default = "0.0", *, minimum = None, maximum = None))]
    fn number(
        key: String,
        description: &str,
        default: &str,
        minimum: Option<BoundValue<f64>>,
        maximum: Option<BoundValue<f64>>,
    ) -> PyResult<Self> {
        Ok(Self::from_item(
            key,
            NumberDefinition::new_with_constraint_and_default(
                description,
                number_constraint(minimum, maximum)?,
                default,
            ),
        ))
    }

    /// Defines a number with a preferred unit; bounds are in the family's base unit.
    #[staticmethod]
    #[pyo3(signature = (key, description, preferred_unit, default = "0.0", *, minimum = None, maximum = None))]
    fn number_with_units(
        key: String,
        description: &str,
        preferred_unit: &str,
        default: &str,
        minimum: Option<BoundValue<f64>>,
        maximum: Option<BoundValue<f64>>,
    ) -> PyResult<Self> {
        Ok(Self::from_item(
            key,
            NumberWithUnitsDefinition::new_with_constraint_and_default(
                description,
                number_constraint(minimum, maximum)?,
                default,
                unit_id(preferred_unit)?,
            ),
        ))
    }

    /// Defines a unit selector. `family_unit` is any runtime unit ID in the desired family.
    #[staticmethod]
    #[pyo3(signature = (key, description, family_unit, default = None))]
    fn unit(
        key: String,
        description: &str,
        family_unit: &str,
        default: Option<&str>,
    ) -> PyResult<Self> {
        let unit = unit_id(family_unit)?;
        if let Some(selected) = default.and_then(UnitId::from_unit_id_str)
            && selected.family_id() != unit.family_id()
        {
            return Err(PyValueError::new_err(format!(
                "default unit '{}' is not in the same family as '{family_unit}'",
                selected.string_id()
            )));
        }
        Ok(Self::from_item(
            key,
            UnitDefinition::new_with_default(
                description,
                unit.family_id(),
                default.unwrap_or(family_unit),
            ),
        ))
    }

    /// Defines an ordered display separator.
    #[staticmethod]
    fn separator(key: String, description: &str) -> Self {
        Self::from_item(key, SeparatorDefinition::new(description))
    }

    /// Defines a table of numeric expression columns.
    #[staticmethod]
    #[pyo3(signature = (key, description, columns, *, default_rows = None, requirements = None))]
    fn table(
        key: String,
        description: &str,
        columns: Vec<Self>,
        default_rows: Option<Vec<Vec<String>>>,
        requirements: Option<BTreeMap<String, String>>,
    ) -> PyResult<Self> {
        let columns = Self::table_columns(
            columns,
            requirements.unwrap_or_default(),
            |item| {
                let ItemDefinitionType::Number(number) = item else {
                    return None;
                };
                Some(number)
            },
            "a number",
        )?;
        let table = if let Some(rows) = default_rows {
            check_rows(&rows, columns.len())?;
            TableDefinition::new_with_column_requirements_and_default(description, columns, rows)
        } else {
            TableDefinition::new_with_column_requirements(description, columns)
        };
        Ok(Self::from_item(key, table))
    }

    /// Defines a table whose numeric columns each carry a unit.
    #[staticmethod]
    #[pyo3(signature = (key, description, columns, *, default_rows = None, requirements = None))]
    fn table_with_units(
        key: String,
        description: &str,
        columns: Vec<Self>,
        default_rows: Option<Vec<Vec<String>>>,
        requirements: Option<BTreeMap<String, String>>,
    ) -> PyResult<Self> {
        let columns = Self::table_columns(
            columns,
            requirements.unwrap_or_default(),
            |item| {
                let ItemDefinitionType::NumberWithUnits(number) = item else {
                    return None;
                };
                Some(number)
            },
            "a number with units",
        )?;
        let table = if let Some(rows) = default_rows {
            check_rows(&rows, columns.len())?;
            TableWithUnitsDefinition::new_with_column_requirements_and_default(
                description,
                columns,
                rows,
            )
        } else {
            TableWithUnitsDefinition::new_with_column_requirements(description, columns)
        };
        Ok(Self::from_item(key, table))
    }

    /// Defines a map with named fields shared by all entries.
    #[staticmethod]
    #[pyo3(signature = (key, description, fields, *, default_entries = None))]
    fn map(
        key: String,
        description: &str,
        fields: Vec<Self>,
        default_entries: Option<BTreeMap<String, Vec<MapDefault>>>,
    ) -> PyResult<Self> {
        check_unique(fields.iter().map(|field| field.key.as_str()), "field key")?;
        let fields = fields.into_iter().map(|field| {
            let name = store_key(&field.key)?;
            let definition = convert_map_field!(field.inner, ItemDefinitionType, MapItemDefinition,
                ItemDefinitionType::Map(_) | ItemDefinitionType::Separator(_) =>
                    PyTypeError::new_err(format!("'{}' cannot be used as a map field", field.key)));
            Ok((name, definition))
        }).collect::<PyResult<Vec<_>>>()?;
        let map = if let Some(entries) = default_entries {
            let entries = entries
                .into_iter()
                .map(|(key, values)| {
                    if values.len() > fields.len() {
                        return Err(PyValueError::new_err(format!(
                            "too many default values for entry '{key}'"
                        )));
                    }
                    let defaults = values
                        .into_iter()
                        .zip(&fields)
                        .map(|(default, (field, kind))| match (default, kind) {
                            (MapDefault::Rows(rows), MapItemDefinition::Table(table)) => {
                                check_rows(&rows, table.count())?;
                                Ok(MapItemDefault::table(rows))
                            }
                            (MapDefault::Rows(rows), MapItemDefinition::TableWithUnits(table)) => {
                                check_rows(&rows, table.count())?;
                                Ok(MapItemDefault::table(rows))
                            }
                            (MapDefault::Scalar(value), kind)
                                if !matches!(
                                    kind,
                                    MapItemDefinition::Table(_)
                                        | MapItemDefinition::TableWithUnits(_)
                                ) =>
                            {
                                Ok(MapItemDefault::scalar(value))
                            }
                            _ => Err(PyTypeError::new_err(format!(
                                "wrong default value kind for '{key}/{field}'"
                            ))),
                        })
                        .collect::<PyResult<_>>()?;
                    Ok((store_key(&key)?, defaults))
                })
                .collect::<PyResult<_>>()?;
            MapDefinition::new_with_default(description, fields, entries)
        } else {
            MapDefinition::new(description, fields)
        };
        Ok(Self::from_item(key, map))
    }

    /// Identifies which factory created this kind of definition.
    #[getter]
    const fn kind(&self) -> &'static str {
        item_kind(&self.inner)
    }

    /// Returns the definition's description.
    #[getter]
    fn description(&self) -> String {
        item_description(&self.inner)
    }

    /// Returns the default expression of a scalar, or `None` for structured kinds and separators.
    #[getter]
    fn default(&self) -> Option<String> {
        item_default(&self.inner)
    }

    /// Returns `(minimum, maximum)` with `(value, inclusive)` for each present bound.
    #[getter]
    fn bounds(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        use pyo3::IntoPyObjectExt as _;
        match &self.inner {
            ItemDefinitionType::Integer(item) => {
                bounds_from_constraint!(IntegerConstraintEnum, item.constraint()).into_py_any(py)
            }
            ItemDefinitionType::Number(item) => {
                bounds_from_constraint!(NumberConstraintEnum, item.constraint()).into_py_any(py)
            }
            ItemDefinitionType::NumberWithUnits(item) => {
                bounds_from_constraint!(NumberConstraintEnum, item.constraint()).into_py_any(py)
            }
            ItemDefinitionType::Boolean(_)
            | ItemDefinitionType::Choice(_)
            | ItemDefinitionType::File(_)
            | ItemDefinitionType::Folder(_)
            | ItemDefinitionType::Map(_)
            | ItemDefinitionType::Separator(_)
            | ItemDefinitionType::String(_)
            | ItemDefinitionType::Table(_)
            | ItemDefinitionType::TableWithUnits(_)
            | ItemDefinitionType::Unit(_) => Ok(py.None()),
        }
    }

    /// Returns a numeric preferred unit or any representative unit for a unit selector.
    #[getter]
    fn unit_id(&self) -> Option<String> {
        let unit = match &self.inner {
            ItemDefinitionType::NumberWithUnits(item) => item.preferred_units(),
            ItemDefinitionType::Unit(item) => *item.unit_family().unit_ids().first()?,
            ItemDefinitionType::Boolean(_)
            | ItemDefinitionType::Choice(_)
            | ItemDefinitionType::File(_)
            | ItemDefinitionType::Folder(_)
            | ItemDefinitionType::Integer(_)
            | ItemDefinitionType::Map(_)
            | ItemDefinitionType::Number(_)
            | ItemDefinitionType::Separator(_)
            | ItemDefinitionType::String(_)
            | ItemDefinitionType::Table(_)
            | ItemDefinitionType::TableWithUnits(_) => return None,
        };
        Some(unit.string_id().to_string())
    }

    /// Returns the boolean labels, in true/false order, if present.
    #[getter]
    fn boolean_labels(&self) -> Option<(String, String)> {
        let ItemDefinitionType::Boolean(item) = &self.inner else {
            return None;
        };
        Some((
            item.true_description_ref().to_string(),
            item.false_description_ref().to_string(),
        ))
    }

    /// Returns choice IDs and descriptions in definition order if present.
    #[getter]
    fn choices(&self) -> Option<Vec<(String, String)>> {
        let ItemDefinitionType::Choice(item) = &self.inner else {
            return None;
        };
        Some(
            item.choices()
                .iter()
                .map(|choice| {
                    (
                        choice.id().to_string(),
                        choice.description_ref().to_string(),
                    )
                })
                .collect(),
        )
    }

    /// Returns whether a file or folder is marked as an input.
    #[getter]
    const fn is_input(&self) -> Option<bool> {
        if let ItemDefinitionType::File(item) = &self.inner {
            Some(item.is_input())
        } else if let ItemDefinitionType::Folder(item) = &self.inner {
            Some(item.is_input())
        } else {
            None
        }
    }

    /// Returns the file-dialog filter, if applicable.
    #[getter]
    fn extension_filter(&self) -> Option<String> {
        let ItemDefinitionType::File(item) = &self.inner else {
            return None;
        };
        Some(item.extension_filter_ref().to_string())
    }

    /// Returns the ordered map fields, if applicable.
    #[getter]
    fn fields(&self) -> Option<Vec<Self>> {
        let ItemDefinitionType::Map(item) = &self.inner else {
            return None;
        };
        Some(
            item.iter()
                .map(|(key, field)| {
                    Self::from_item(
                        key.to_string(),
                        convert_map_field!(field.clone(), MapItemDefinition, ItemDefinitionType),
                    )
                })
                .collect(),
        )
    }

    /// Returns the default map entries, if set.
    #[getter]
    fn default_entries(&self) -> Option<BTreeMap<String, Vec<MapDefault>>> {
        let ItemDefinitionType::Map(item) = &self.inner else {
            return None;
        };
        let fields: Vec<_> = item.iter().map(|(_, field)| field).collect();
        Some(
            item.default_map()?
                .iter()
                .map(|(key, values)| {
                    let given = values.iter().map(|value| match value {
                        MapItemDefault::Scalar(value) => MapDefault::Scalar(value.to_string()),
                        MapItemDefault::Table(rows) => MapDefault::Rows(copy_rows(rows)),
                    });
                    let inherited = fields
                        .iter()
                        .skip(values.len())
                        .map(|field| field_default(field));
                    (key.to_string(), given.chain(inherited).collect())
                })
                .collect(),
        )
    }

    /// Returns the ordered table columns, if applicable.
    #[getter]
    fn columns(&self) -> Option<Vec<Self>> {
        if let ItemDefinitionType::Table(item) = &self.inner {
            Some(
                item.iter()
                    .map(|(key, column)| Self::from_item(key.to_string(), column.clone()))
                    .collect(),
            )
        } else if let ItemDefinitionType::TableWithUnits(item) = &self.inner {
            Some(
                item.iter()
                    .map(|(key, column)| Self::from_item(key.to_string(), column.clone()))
                    .collect(),
            )
        } else {
            None
        }
    }

    /// Returns the table's adjacent-row requirements by column key, if applicable.
    #[getter]
    fn requirements(&self) -> Option<BTreeMap<String, &'static str>> {
        let pairs = if let ItemDefinitionType::Table(item) = &self.inner {
            item.column_requirements().collect::<Vec<_>>()
        } else if let ItemDefinitionType::TableWithUnits(item) = &self.inner {
            item.column_requirements().collect()
        } else {
            return None;
        };
        Some(
            pairs
                .into_iter()
                .map(|(key, requirement)| (key.to_string(), requirement_name(requirement)))
                .collect(),
        )
    }

    /// Returns the default table rows, if set.
    #[getter]
    fn default_rows(&self) -> Option<Vec<Vec<String>>> {
        if let ItemDefinitionType::Table(item) = &self.inner {
            item.default_table().map(copy_rows)
        } else if let ItemDefinitionType::TableWithUnits(item) = &self.inner {
            item.default_table().map(copy_rows)
        } else {
            None
        }
    }

    /// Shows the key and kind for interactive use.
    fn __repr__(&self) -> String {
        format!(
            "ParameterDefinition(key={:?}, kind={:?})",
            self.key,
            self.kind()
        )
    }
}

/// Renders a datastore definition using the same properties as Python definition accessors.
pub(super) fn describe_item_definition(
    py: Python<'_>,
    key: &str,
    item: &ItemDefinitionType,
) -> PyResult<Py<PyDict>> {
    PyParameterDefinition::from_item(key.to_owned(), item.clone()).describe(py)
}

/// Returns the stable `ItemKind` identifier for a datastore item definition.
const fn item_kind(item: &ItemDefinitionType) -> &'static str {
    match item {
        ItemDefinitionType::Boolean(_) => "boolean",
        ItemDefinitionType::Choice(_) => "choice",
        ItemDefinitionType::File(_) => "file",
        ItemDefinitionType::Folder(_) => "folder",
        ItemDefinitionType::Integer(_) => "integer",
        ItemDefinitionType::Map(_) => "map",
        ItemDefinitionType::Number(_) => "number",
        ItemDefinitionType::NumberWithUnits(_) => "number_with_units",
        ItemDefinitionType::Separator(_) => "separator",
        ItemDefinitionType::String(_) => "string",
        ItemDefinitionType::Table(_) => "table",
        ItemDefinitionType::TableWithUnits(_) => "table_with_units",
        ItemDefinitionType::Unit(_) => "unit",
    }
}

/// Returns the description string for a datastore item definition.
fn item_description(item: &ItemDefinitionType) -> String {
    let description = match item {
        ItemDefinitionType::Boolean(item) => item.description_ref(),
        ItemDefinitionType::Choice(item) => item.description_ref(),
        ItemDefinitionType::File(item) => item.description_ref(),
        ItemDefinitionType::Folder(item) => item.description_ref(),
        ItemDefinitionType::Integer(item) => item.description_ref(),
        ItemDefinitionType::Map(item) => item.description_ref(),
        ItemDefinitionType::Number(item) => item.description_ref(),
        ItemDefinitionType::NumberWithUnits(item) => item.description_ref(),
        ItemDefinitionType::Separator(item) => item.description_ref(),
        ItemDefinitionType::String(item) => item.description_ref(),
        ItemDefinitionType::Table(item) => item.description_ref(),
        ItemDefinitionType::TableWithUnits(item) => item.description_ref(),
        ItemDefinitionType::Unit(item) => item.description_ref(),
    };
    description.to_string()
}

/// Returns the default expression of a scalar definition, or `None` for structured kinds and separators.
fn item_default(item: &ItemDefinitionType) -> Option<String> {
    let default = match item {
        ItemDefinitionType::Boolean(item) => item.default_value_ref(),
        ItemDefinitionType::Choice(item) => item.default_value_ref(),
        ItemDefinitionType::File(item) => item.default_value_ref(),
        ItemDefinitionType::Folder(item) => item.default_value_ref(),
        ItemDefinitionType::Integer(item) => item.default_value_ref(),
        ItemDefinitionType::Number(item) => item.default_value_ref(),
        ItemDefinitionType::NumberWithUnits(item) => item.default_value_ref(),
        ItemDefinitionType::String(item) => item.default_value_ref(),
        ItemDefinitionType::Unit(item) => item.default_value_ref(),
        ItemDefinitionType::Map(_)
        | ItemDefinitionType::Separator(_)
        | ItemDefinitionType::Table(_)
        | ItemDefinitionType::TableWithUnits(_) => return None,
    };
    Some(default.to_string())
}

/// A read-only variable definition exposing the same schema properties as `ParameterDefinition`.
#[pyclass(module = "hrafnix", name = "VariableDefinition", frozen, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PyVariableDefinition {
    /// Underlying item definition backing all read-only schema getters.
    inner: PyParameterDefinition,
}

impl PyVariableDefinition {
    /// Builds a Python variable definition from one datastore item.
    pub(super) fn from_item(key: String, item: &ItemDefinitionType) -> Self {
        Self {
            inner: PyParameterDefinition::from_item(key, item.clone()),
        }
    }

    /// Copies the native variable definitions in declaration order.
    pub(super) fn from_domain(definition: &VariableObjectDefinition) -> Vec<Self> {
        definition
            .iter()
            .map(|(key, item)| Self::from_item(key.to_string(), item))
            .collect()
    }
}

#[pymethods]
impl PyVariableDefinition {
    /// Variable key within its object.
    #[getter]
    fn key(&self) -> String {
        self.inner.key.clone()
    }

    /// Stable `ItemKind` identifier.
    #[getter]
    const fn kind(&self) -> &'static str {
        self.inner.kind()
    }

    /// Human-readable description.
    #[getter]
    fn description(&self) -> String {
        self.inner.description()
    }

    /// Default expression for scalar items, or `None` for structured/separator items.
    #[getter]
    fn default(&self) -> Option<String> {
        self.inner.default()
    }

    /// Returns `(minimum, maximum)` with `(value, inclusive)` for each present bound.
    #[getter]
    fn bounds(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.inner.bounds(py)
    }

    /// Returns a numeric preferred unit or any representative unit for a unit selector.
    #[getter]
    fn unit_id(&self) -> Option<String> {
        self.inner.unit_id()
    }

    /// Returns the boolean labels, in true/false order, if present.
    #[getter]
    fn boolean_labels(&self) -> Option<(String, String)> {
        self.inner.boolean_labels()
    }

    /// Returns choice IDs and descriptions in definition order if present.
    #[getter]
    fn choices(&self) -> Option<Vec<(String, String)>> {
        self.inner.choices()
    }

    /// Returns whether a file or folder is marked as an input.
    #[getter]
    const fn is_input(&self) -> Option<bool> {
        self.inner.is_input()
    }

    /// Returns the file-dialog filter, if applicable.
    #[getter]
    fn extension_filter(&self) -> Option<String> {
        self.inner.extension_filter()
    }

    /// Returns the ordered map fields, if applicable.
    #[getter]
    fn fields(&self) -> Option<Vec<PyParameterDefinition>> {
        self.inner.fields()
    }

    /// Returns the default map entries, if set.
    #[getter]
    fn default_entries(&self) -> Option<BTreeMap<String, Vec<MapDefault>>> {
        self.inner.default_entries()
    }

    /// Returns the ordered table columns, if applicable.
    #[getter]
    fn columns(&self) -> Option<Vec<PyParameterDefinition>> {
        self.inner.columns()
    }

    /// Returns the table's adjacent-row requirements by column key, if applicable.
    #[getter]
    fn requirements(&self) -> Option<BTreeMap<String, &'static str>> {
        self.inner.requirements()
    }

    /// Returns the default table rows, if set.
    #[getter]
    fn default_rows(&self) -> Option<Vec<Vec<String>>> {
        self.inner.default_rows()
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        let default = self.inner.default();
        format!(
            "VariableDefinition(key={:?}, kind={:?}, default={})",
            self.inner.key,
            self.inner.kind(),
            super::repr_option(default.as_deref())
        )
    }
}
