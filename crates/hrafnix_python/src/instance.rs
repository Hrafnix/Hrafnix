use super::diagnostics::message_error;
use hrafnix_built_in_registry::registry;
use hrafnix_datastore::editable::ItemEditable;
use hrafnix_datastore::frozen::ItemFrozen;
use hrafnix_design::component::ComponentEditError;
use hrafnix_domain::constant::{self, ConnectionEndpoint, Position, Rotation};
use hrafnix_domain::editable;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey, PortKey};
use hrafnix_message::message::Message;
use hrafnix_shareable_string::SharedStringTranslationMap;
use pyo3::exceptions::{PyKeyError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use std::collections::BTreeMap;

/// Metadata describing a registered built-in component definition.
#[pyclass(module = "hrafnix", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BuiltinComponentInfo {
    /// Plugin identifier.
    plugin: String,
    /// Component identifier within the plugin.
    component_key: String,
    /// Built-in definition version.
    version: u32,
    /// Palette category identifier.
    category: String,
    /// English display name.
    display_name: String,
    /// English description.
    description: String,
    /// Ordered functional port identifiers.
    port_ids: Vec<String>,
    /// Ordered parameter identifiers.
    parameter_keys: Vec<String>,
}

/// Lists all registered built-in components, optionally filtered by plugin name.
#[pyfunction]
#[pyo3(signature = (plugin = None))]
pub(super) fn list_builtin_components(plugin: Option<&str>) -> Vec<BuiltinComponentInfo> {
    registry::definitions()
        .filter(|definition| plugin.is_none_or(|name| definition.key().plugin().as_str() == name))
        .map(|definition| {
            let key = definition.key();
            let parameter_keys = definition
                .parameters()
                .into_definition()
                .iter()
                .map(|(param_key, _)| param_key.to_string())
                .collect();
            BuiltinComponentInfo {
                plugin: key.plugin().as_str().to_owned(),
                component_key: key.component_key().as_str().to_owned(),
                version: key.version(),
                category: definition.category_key().category().to_owned(),
                display_name: definition.display_name().to_owned(),
                description: definition.description().to_owned(),
                port_ids: definition
                    .ports()
                    .iter()
                    .map(|port| port.id().as_str().to_owned())
                    .collect(),
                parameter_keys,
            }
        })
        .collect()
}

/// An immutable snapshot of a placed component instance.
#[pyclass(module = "hrafnix", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ComponentInstance {
    /// Instance identifier within the document.
    id: String,
    /// Source kind: `"builtin"`, `"file"`, or `"external_file"`.
    source_kind: String,
    /// Built-in plugin key, if `source_kind == "builtin"`.
    plugin: Option<String>,
    /// Built-in component key, if `source_kind == "builtin"`.
    component_key: Option<String>,
    /// Built-in component version, if `source_kind == "builtin"`.
    version: Option<u32>,
    /// Relative component file path, if `source_kind` is `"file"` or `"external_file"`.
    source_path: Option<String>,
    /// Position in drawing coordinates.
    position: (i32, i32),
    /// Clockwise rotation in degrees (`0`, `90`, `180`, or `270`).
    rotation: u16,
    /// Ordered functional port identifiers.
    port_ids: Vec<String>,
    /// Scalar parameter expressions and values keyed by parameter ID.
    parameters: BTreeMap<String, String>,
}

/// Extracts the string expression or value from a scalar frozen item.
pub(super) fn scalar_item_value(item: &ItemFrozen) -> Option<String> {
    let value = match item {
        ItemFrozen::Boolean(v) => v.value(),
        ItemFrozen::Choice(v) => v.value(),
        ItemFrozen::File(v) => v.value(),
        ItemFrozen::Folder(v) => v.value(),
        ItemFrozen::Integer(v) => v.value(),
        ItemFrozen::Number(v) => v.value(),
        ItemFrozen::NumberWithUnits(v) => v.value(),
        ItemFrozen::String(v) => v.value(),
        ItemFrozen::Unit(v) => v.value(),
        ItemFrozen::Map(_)
        | ItemFrozen::Table(_)
        | ItemFrozen::TableWithUnits(_)
        | ItemFrozen::Separator(_) => return None,
    };
    Some(value.to_string())
}

/// Extracts the selected unit identifier from a unit-bearing frozen item.
pub(super) fn item_units(item: &ItemFrozen) -> Option<String> {
    match item {
        ItemFrozen::NumberWithUnits(v) => Some(v.units().to_string()),
        ItemFrozen::Boolean(_)
        | ItemFrozen::Choice(_)
        | ItemFrozen::File(_)
        | ItemFrozen::Folder(_)
        | ItemFrozen::Integer(_)
        | ItemFrozen::Map(_)
        | ItemFrozen::Number(_)
        | ItemFrozen::String(_)
        | ItemFrozen::Table(_)
        | ItemFrozen::TableWithUnits(_)
        | ItemFrozen::Unit(_)
        | ItemFrozen::Separator(_) => None,
    }
}

/// Sets a scalar editable item's string value or expression.
pub(super) fn set_scalar_item_value(
    key: &str,
    item: &mut ItemEditable,
    value: String,
) -> PyResult<()> {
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
                "setting '{key}' is not a scalar value"
            )));
        }
    }
    Ok(())
}

/// Sets the selected unit identifier on a unit-bearing editable item.
pub(super) fn set_item_units(key: &str, item: &mut ItemEditable, units: String) -> PyResult<()> {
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

impl ComponentInstance {
    /// Converts a domain component instance snapshot into its Python representation.
    pub(super) fn from_domain(instance: &constant::ComponentInstance) -> Self {
        let (source_kind, plugin, component_key, version, source_path) = match instance.source() {
            ComponentSource::Builtin { key } => (
                "builtin".to_owned(),
                Some(key.plugin().to_string()),
                Some(key.component_key().to_string()),
                Some(key.version()),
                None,
            ),
            ComponentSource::File { path } => {
                ("file".to_owned(), None, None, None, Some(path.to_string()))
            }
            ComponentSource::ExternalFile { path, .. } => (
                "external_file".to_owned(),
                None,
                None,
                None,
                Some(path.to_string()),
            ),
        };
        let parameters = instance
            .parameters()
            .iter()
            .filter_map(|(key, item)| Some((key.to_string(), scalar_item_value(item)?)))
            .collect();
        Self {
            id: instance.id().to_string(),
            source_kind,
            plugin,
            component_key,
            version,
            source_path,
            position: (instance.position().x(), instance.position().y()),
            rotation: instance.rotation().degrees(),
            port_ids: instance
                .ports()
                .iter()
                .map(|port| port.id().to_string())
                .collect(),
            parameters,
        }
    }
}

/// Parses an exact quarter-turn clockwise rotation in degrees.
pub(super) fn rotation_from_degrees(degrees: i32) -> PyResult<Rotation> {
    match degrees {
        0 => Ok(Rotation::Degrees0),
        90 => Ok(Rotation::Degrees90),
        180 => Ok(Rotation::Degrees180),
        270 => Ok(Rotation::Degrees270),
        _ => Err(PyValueError::new_err("rotation must be 0, 90, 180, or 270")),
    }
}

/// Applies numeric expression overrides to a component instance before inserting it.
pub(super) fn with_numeric_parameters(
    instance: constant::ComponentInstance,
    overrides: BTreeMap<String, String>,
) -> Result<constant::ComponentInstance, ComponentEditError> {
    if overrides.is_empty() {
        return Ok(instance);
    }
    let mut parameters = instance.parameters().thaw();
    for (key, expression) in overrides {
        let Some(mut item) = parameters.get(&key).cloned() else {
            return Err(ComponentEditError::UnknownParameter(key));
        };
        match &mut item {
            ItemEditable::Integer(integer) => integer.set(expression),
            ItemEditable::Number(number) => number.set(expression),
            ItemEditable::NumberWithUnits(number) => number.set(expression),
            ItemEditable::Boolean(_)
            | ItemEditable::Choice(_)
            | ItemEditable::File(_)
            | ItemEditable::Folder(_)
            | ItemEditable::Map(_)
            | ItemEditable::String(_)
            | ItemEditable::Table(_)
            | ItemEditable::TableWithUnits(_)
            | ItemEditable::Unit(_)
            | ItemEditable::Separator(_) => {
                return Err(ComponentEditError::NonNumericParameter(key));
            }
        }
        parameters.edit_item(key, |value| {
            *value = item;
            Ok(())
        })?;
    }
    let mut edited: editable::ComponentInstance = instance.into();
    edited.merge_parameters(&parameters.freeze());
    Ok(edited.into())
}

/// An editable detached directed connection between two ports. Submit edits via `update_connection()`.
#[pyclass(module = "hrafnix", eq)]
#[derive(Debug, Clone)]
pub(super) struct Connection {
    /// Original source endpoint when fetched or last submitted, used to locate the wire on update.
    original_source: (String, String),
    /// Original destination endpoint when fetched or last submitted.
    original_destination: (String, String),
    /// Source endpoint as `(component_id, port_id)`.
    source: (String, String),
    /// Destination endpoint as `(component_id, port_id)`.
    destination: (String, String),
    /// Ordered intermediate drawing points.
    midpoints: Vec<(i32, i32)>,
}

impl PartialEq for Connection {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
            && self.destination == other.destination
            && self.midpoints == other.midpoints
    }
}

impl Eq for Connection {}

impl Connection {
    /// Converts a domain connection snapshot into its Python representation.
    pub(super) fn from_domain(connection: &constant::Connection) -> Self {
        let source = (
            connection.source_component().to_string(),
            connection.source_port().to_string(),
        );
        let destination = (
            connection.destination_component().to_string(),
            connection.destination_port().to_string(),
        );
        Self {
            original_source: source.clone(),
            original_destination: destination.clone(),
            source,
            destination,
            midpoints: connection
                .line()
                .midpoints()
                .iter()
                .map(|point| (point.x(), point.y()))
                .collect(),
        }
    }

    /// Builds a Python connection with empty midpoints directly from `(source, destination)`.
    pub(super) fn from_endpoints(source: (String, String), destination: (String, String)) -> Self {
        Self {
            original_source: source.clone(),
            original_destination: destination.clone(),
            source,
            destination,
            midpoints: Vec::new(),
        }
    }

    /// Returns the original `(source, destination)` endpoints used to locate this connection.
    pub(super) fn original_endpoints(&self) -> ((String, String), (String, String)) {
        (
            self.original_source.clone(),
            self.original_destination.clone(),
        )
    }

    /// Returns the current `(source, destination)` endpoints.
    pub(super) fn current_endpoints(&self) -> ((String, String), (String, String)) {
        (self.source.clone(), self.destination.clone())
    }

    /// Returns the current drawing midpoints.
    pub(super) fn current_midpoints(&self) -> Vec<(i32, i32)> {
        self.midpoints.clone()
    }

    /// Marks the current endpoints as committed after a successful `update_connection()`.
    pub(super) fn mark_committed(&mut self) {
        self.original_source = self.source.clone();
        self.original_destination = self.destination.clone();
    }
}

#[pymethods]
impl Connection {
    /// Source endpoint as `(component_id, port_id)`.
    #[getter]
    fn source(&self) -> (String, String) {
        self.source.clone()
    }

    /// Sets the source endpoint as `(component_id, port_id)`.
    #[setter]
    fn set_source(&mut self, source: (String, String)) {
        self.source = source;
    }

    /// Destination endpoint as `(component_id, port_id)`.
    #[getter]
    fn destination(&self) -> (String, String) {
        self.destination.clone()
    }

    /// Sets the destination endpoint as `(component_id, port_id)`.
    #[setter]
    fn set_destination(&mut self, destination: (String, String)) {
        self.destination = destination;
    }

    /// Ordered intermediate drawing points.
    #[getter]
    fn midpoints(&self) -> Vec<(i32, i32)> {
        self.midpoints.clone()
    }

    /// Sets the ordered intermediate drawing points.
    #[setter]
    fn set_midpoints(&mut self, midpoints: Vec<(i32, i32)>) {
        self.midpoints = midpoints;
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Connection(source={:?}, destination={:?}, midpoints={:?})",
            self.source, self.destination, self.midpoints
        )
    }
}

/// Converts Python `(x, y)` pairs into domain drawing positions.
pub(super) fn positions(points: Vec<(i32, i32)>) -> Vec<Position> {
    points
        .into_iter()
        .map(|(x, y)| Position::new(x, y))
        .collect()
}

/// Builds a design endpoint from a Python (component ID, port ID) pair.
pub(super) fn connection_endpoint(
    (component, port): (String, String),
) -> Result<ConnectionEndpoint, Message> {
    let component = ComponentKey::new(component.into())?;
    let port = PortKey::new(port.into())?;
    Ok(ConnectionEndpoint::new(component, port))
}

/// Parses the exact built-in registry key supplied by Python.
pub(super) fn builtin_key(
    plugin: &str,
    component_key: &str,
    version: u32,
) -> Result<BuiltinComponentKey, Message> {
    let plugin = PluginKey::new(plugin.into())?;
    let component = ComponentKey::new(component_key.into())?;
    Ok(BuiltinComponentKey::new(plugin, component, version))
}

/// Maps typed design editing failures to the public Python exceptions.
pub(super) fn component_edit_error(
    error: ComponentEditError,
    translations: &SharedStringTranslationMap,
) -> PyErr {
    match error {
        ComponentEditError::Diagnostic(message) => message_error(&message, translations),
        ComponentEditError::UnknownParameter(key) => PyKeyError::new_err(key),
        ComponentEditError::NonNumericParameter(key) => {
            PyTypeError::new_err(format!("parameter '{key}' is not numeric"))
        }
    }
}
