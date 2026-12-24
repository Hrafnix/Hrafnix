use super::datastore::PyParameterValues;
use hrafnix_built_in_registry::registry;
use hrafnix_domain::constant::{self, ConnectionEndpoint, Position, Rotation};
use hrafnix_domain::editable;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey, PortKey};
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use hrafnix_message::message_builder::MessageBuilder;
use hrafnix_shareable_string::SharedStringTranslationMap;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

/// Metadata describing a registered built-in component definition.
#[pyclass(module = "hrafnix", name = "BuiltinComponentInfo", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyBuiltinComponentInfo {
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

#[pymethods]
impl PyBuiltinComponentInfo {
    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "BuiltinComponentInfo(plugin={:?}, component_key={:?}, version={})",
            self.plugin, self.component_key, self.version
        )
    }
}

/// Lists all registered built-in components, optionally filtered by plugin name.
#[pyfunction]
#[pyo3(signature = (plugin = None))]
pub(super) fn list_builtin_components(plugin: Option<&str>) -> Vec<PyBuiltinComponentInfo> {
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
            PyBuiltinComponentInfo {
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

/// An editable detached component instance. Submit edits via `update_component()`.
#[pyclass(module = "hrafnix", name = "ComponentInstance", eq)]
#[derive(Debug, Clone)]
pub(super) struct PyComponentInstance {
    /// Underlying constant domain snapshot (position/rotation/source/ports).
    inner: constant::ComponentInstance,
    /// Shared editable parameters; frozen and merged on `to_domain()`.
    parameters: PyParameterValues,
}

impl PartialEq for PyComponentInstance {
    // `inner.parameters()` goes stale once `parameters` is edited, so compare merged state.
    fn eq(&self, other: &Self) -> bool {
        self.to_domain() == other.to_domain()
    }
}

impl PyComponentInstance {
    /// Wraps a constant domain component instance snapshot with thawed editable parameters.
    pub(super) fn from_domain(instance: &constant::ComponentInstance) -> Self {
        Self {
            inner: instance.clone(),
            parameters: PyParameterValues::from_frozen(instance.parameters()),
        }
    }

    /// Freezes the edited parameters and returns a constant domain component instance for submission.
    pub(super) fn to_domain(&self) -> constant::ComponentInstance {
        let mut edited: editable::ComponentInstance = self.inner.clone().into();
        edited.merge_parameters(&self.parameters.to_frozen());
        edited.into()
    }
}

#[pymethods]
impl PyComponentInstance {
    /// Instance identifier within the document.
    #[getter]
    fn id(&self) -> String {
        self.inner.id().to_string()
    }

    /// Source kind: `"builtin"`, `"file"`, or `"external_file"`.
    #[getter]
    const fn source_kind(&self) -> &'static str {
        match self.inner.source() {
            ComponentSource::Builtin { .. } => "builtin",
            ComponentSource::File { .. } => "file",
            ComponentSource::ExternalFile { .. } => "external_file",
        }
    }

    /// Built-in plugin key, if `source_kind == "builtin"`.
    #[getter]
    fn plugin(&self) -> Option<String> {
        match self.inner.source() {
            ComponentSource::Builtin { key } => Some(key.plugin().to_string()),
            ComponentSource::File { .. } | ComponentSource::ExternalFile { .. } => None,
        }
    }

    /// Built-in component key, if `source_kind == "builtin"`.
    #[getter]
    fn component_key(&self) -> Option<String> {
        match self.inner.source() {
            ComponentSource::Builtin { key } => Some(key.component_key().to_string()),
            ComponentSource::File { .. } | ComponentSource::ExternalFile { .. } => None,
        }
    }

    /// Built-in component version, if `source_kind == "builtin"`.
    #[getter]
    const fn version(&self) -> Option<u32> {
        match self.inner.source() {
            ComponentSource::Builtin { key } => Some(key.version()),
            ComponentSource::File { .. } | ComponentSource::ExternalFile { .. } => None,
        }
    }

    /// Relative component file path, if `source_kind` is `"file"` or `"external_file"`.
    #[getter]
    fn source_path(&self) -> Option<String> {
        match self.inner.source() {
            ComponentSource::Builtin { .. } => None,
            ComponentSource::File { path } | ComponentSource::ExternalFile { path, .. } => {
                Some(path.to_string())
            }
        }
    }

    /// Position in drawing coordinates `(x, y)`.
    #[getter]
    const fn position(&self) -> (i32, i32) {
        (self.inner.position().x(), self.inner.position().y())
    }

    /// Sets the position in drawing coordinates `(x, y)`.
    #[setter]
    fn set_position(&mut self, position: (i32, i32)) {
        let mut edited: editable::ComponentInstance = self.inner.clone().into();
        edited.set_position(Position::new(position.0, position.1).into());
        self.inner = edited.into();
    }

    /// Clockwise rotation in degrees (`0`, `90`, `180`, or `270`).
    #[getter]
    const fn rotation(&self) -> u16 {
        self.inner.rotation().degrees()
    }

    /// Sets the clockwise rotation in degrees (`0`, `90`, `180`, or `270`).
    #[setter]
    fn set_rotation(&mut self, rotation: i32) -> PyResult<()> {
        let rotation = rotation_from_degrees(rotation)?;
        let mut edited: editable::ComponentInstance = self.inner.clone().into();
        edited.set_rotation(rotation.into());
        self.inner = edited.into();
        Ok(())
    }

    /// Ordered functional port identifiers.
    #[getter]
    fn port_ids(&self) -> Vec<String> {
        self.inner
            .ports()
            .iter()
            .map(|port| port.id().to_string())
            .collect()
    }

    /// Editable parameter values for this component instance.
    #[getter]
    fn parameters(&self) -> PyParameterValues {
        self.parameters.clone()
    }

    /// Merges values from a `ParameterValues` object into this instance.
    #[setter]
    fn set_parameters(&mut self, parameters: &PyParameterValues) {
        self.parameters.merge_from(parameters);
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "ComponentInstance(id={:?}, source_kind={:?}, position={:?}, rotation={})",
            self.id(),
            self.source_kind(),
            self.position(),
            self.rotation()
        )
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

/// An editable detached directed connection between two ports. Submit edits via `update_connection()`.
#[pyclass(module = "hrafnix", name = "Connection", eq)]
#[derive(Debug, Clone)]
pub(super) struct PyConnection {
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

impl PartialEq for PyConnection {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
            && self.destination == other.destination
            && self.midpoints == other.midpoints
    }
}

impl Eq for PyConnection {}

impl PyConnection {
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

    /// Converts the current endpoints and route together for a checked edit.
    pub(super) fn to_domain(
        &self,
        translations: &SharedStringTranslationMap,
    ) -> PyResult<constant::Connection> {
        let source = connection_endpoint(self.source.clone())
            .map_err(|error| super::diagnostics::message_error(&error, translations))?;
        let destination = connection_endpoint(self.destination.clone())
            .map_err(|error| super::diagnostics::message_error(&error, translations))?;
        Ok(constant::Connection::from_endpoints(
            source,
            destination,
            constant::ConnectionLine::new(positions(self.midpoints.clone())),
        ))
    }

    /// Marks the current endpoints as committed after a successful `update_connection()`.
    pub(super) fn mark_committed(&mut self) {
        self.original_source = self.source.clone();
        self.original_destination = self.destination.clone();
    }
}

#[pymethods]
impl PyConnection {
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
    ///
    /// Returns an immutable snapshot; assign a sequence or use `append_midpoint()` to edit.
    #[getter]
    fn midpoints<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.midpoints.iter().copied())
    }

    /// Sets the ordered intermediate drawing points.
    #[setter]
    fn set_midpoints(&mut self, midpoints: Vec<(i32, i32)>) {
        self.midpoints = midpoints;
    }

    /// Appends one intermediate drawing point.
    fn append_midpoint(&mut self, point: (i32, i32)) {
        self.midpoints.push(point);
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
    version: Option<u32>,
) -> Result<BuiltinComponentKey, Message> {
    let plugin = PluginKey::new(plugin.into())?;
    let component = ComponentKey::new(component_key.into())?;
    let version = match version {
        Some(version) => version,
        None => registry::latest(&plugin, &component)
            .map(|definition| definition.key().version())
            .ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "design_instance_builtin_source_missing",
                )
                .with_param("source", format!("{plugin}.{component}"))
                .build()
            })?,
    };
    Ok(BuiltinComponentKey::new(plugin, component, version))
}
