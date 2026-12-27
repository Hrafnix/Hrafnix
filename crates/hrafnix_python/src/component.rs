use super::constraint::PyConstraint;
use super::datastore::PyParameterValues;
use super::decoration::{PyBackgroundDecoration, PyForegroundDecoration};
use super::describe;
use super::diagnostics::{
    PyDiagnostic, collector_error, message_error, standalone_message_error, validation_mode,
};
use super::edit::{self, EditValue};
use super::instance::{
    PyComponentInstance, PyConnection, builtin_key, connection_endpoint, positions,
    rotation_from_degrees,
};
use super::parameter_definition::{PyParameterDefinition, PyVariableDefinition};
use super::project::PyProject;
use super::repr_option;
use super::translations::PyTranslations;
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_built_in_registry::definitions::port_definition::PortDefinition;
use hrafnix_design::component::{Component, ComponentEditError};
use hrafnix_design::edit::{DocumentEdit, Edit};
use hrafnix_domain::Icon;
use hrafnix_domain::constant::{
    self, Dimension, GuiMetadata, InterfaceComponent, Port, PortGuiMetadata, PortLocation, Position,
};
use hrafnix_domain::editable;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::Message;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::collections::BTreeMap;

/// An editable detached exposed component port. Submit edits via `add_port()` or `update_port()`.
#[pyclass(module = "hrafnix", name = "Port", get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyPort {
    /// Port identifier.
    id: String,
    /// Human-readable display name.
    display_name: String,
    /// Connection role identifier (for example `"power-c"`, `"input"`, or `"petri-net-c"`).
    role: String,
    /// Signal or power domain identifier, or `None` for domainless roles.
    domain: Option<String>,
    /// Icon-local drawing coordinates `(x, y)`.
    location: (u16, u16),
    /// Whether this port belongs to a required-port group derived from the component's wiring.
    required: bool,
}

#[pymethods]
impl PyPort {
    /// Creates a new exposed port definition ready to pass to `add_port()`.
    #[new]
    #[pyo3(signature = (id, display_name, role, *, domain = None, location = (0, 0)))]
    fn new(
        id: String,
        display_name: String,
        role: &str,
        domain: Option<&str>,
        location: (u16, u16),
    ) -> PyResult<Self> {
        let port_type = parse_port_type(role, domain)?;
        Ok(Self {
            id,
            display_name,
            role: port_type.as_str().to_owned(),
            domain: port_domain(port_type).map(str::to_owned),
            location,
            required: false,
        })
    }

    /// Sets the human-readable display name.
    #[setter]
    fn set_display_name(&mut self, display_name: String) {
        self.display_name = display_name;
    }

    /// Sets the connection role identifier.
    #[setter]
    fn set_role(&mut self, role: String) {
        self.role = role;
    }

    /// Sets the signal or power domain identifier.
    #[setter]
    fn set_domain(&mut self, domain: Option<String>) {
        self.domain = domain;
    }

    /// Sets the icon-local drawing coordinates `(x, y)`.
    #[setter]
    const fn set_location(&mut self, location: (u16, u16)) {
        self.location = location;
    }

    /// Updates `(role, domain)` atomically and validates that the pair is valid.
    #[pyo3(signature = (role, domain = None))]
    fn set_type(&mut self, role: &str, domain: Option<&str>) -> PyResult<()> {
        let port_type = parse_port_type(role, domain)?;
        port_type.as_str().clone_into(&mut self.role);
        self.domain = port_domain(port_type).map(str::to_owned);
        Ok(())
    }

    /// Returns the valid domain identifiers for `role`; empty for domainless roles.
    #[staticmethod]
    fn domains(role: &str) -> PyResult<Vec<&'static str>> {
        role_domains(role)
            .ok_or_else(|| PyValueError::new_err(format!("unknown port role '{role}'")))
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Port(id={:?}, display_name={:?}, role={:?}, domain={}, location={:?}, required={})",
            self.id,
            self.display_name,
            self.role,
            repr_option(self.domain.as_deref()),
            self.location,
            if self.required { "True" } else { "False" }
        )
    }
}

impl PyPort {
    /// Converts a domain port snapshot into its Python representation.
    pub(super) fn from_domain(port: &Port, required: bool) -> Self {
        let port_type = port.port_type();
        let domain = port_domain(port_type).map(str::to_owned);
        let location = port.gui_metadata().location();
        Self {
            id: port.id().to_string(),
            display_name: port.display_name().to_string(),
            role: port_type.as_str().to_owned(),
            domain,
            location: (location.x(), location.y()),
            required,
        }
    }

    /// Converts a built-in registry port definition into its Python representation.
    pub(super) fn from_builtin_definition(port: &PortDefinition) -> Self {
        let port_type = port.port_type();
        let domain = port_domain(port_type).map(str::to_owned);
        let location = port.gui_metadata().location();
        Self {
            id: port.id().as_str().to_owned(),
            display_name: port.display_name().to_owned(),
            role: port_type.as_str().to_owned(),
            domain,
            location: (location.x(), location.y()),
            required: port.required(),
        }
    }

    /// Renders this port as a JSON-compatible dictionary.
    pub(super) fn describe(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("id", self.id.as_str())?;
        dict.set_item("display_name", self.display_name.as_str())?;
        dict.set_item("role", self.role.as_str())?;
        dict.set_item("domain", self.domain.as_deref())?;
        dict.set_item("required", self.required)?;
        dict.set_item("location", [self.location.0, self.location.1])?;
        Ok(dict.into())
    }

    /// Builds port views and derived required-port groups using the same logic as the file writer.
    pub(super) fn snapshot_ports_and_groups(
        snapshot: &constant::Component,
    ) -> Result<(Vec<Self>, Vec<Vec<String>>), Message> {
        let file = ComponentFile::try_from(snapshot)?;
        let ports = file
            .ports()
            .iter()
            .map(|port| Self::from_domain(&port.into(), port.required()))
            .collect();
        let required_groups = file
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(ToString::to_string).collect())
            .collect();
        Ok((ports, required_groups))
    }

    /// Builds port views using the same derived flags as the file writer.
    pub(super) fn from_snapshot(snapshot: &constant::Component) -> Result<Vec<Self>, Message> {
        Self::snapshot_ports_and_groups(snapshot).map(|(ports, _)| ports)
    }

    /// Converts this Python port into a domain [`Port`], validating key and `(role, domain)`.
    pub(super) fn to_domain(
        &self,
        translations: &hrafnix_shareable_string::SharedStringTranslationMap,
    ) -> PyResult<Port> {
        self.to_domain_with_required(translations, self.required)
    }

    /// Converts this Python port into a domain [`Port`] with an explicit stored `required` flag.
    fn to_domain_with_required(
        &self,
        translations: &hrafnix_shareable_string::SharedStringTranslationMap,
        required: bool,
    ) -> PyResult<Port> {
        let id = PortKey::new(self.id.as_str().into())
            .map_err(|error| message_error(&error, translations))?;
        let port_type = parse_port_type(&self.role, self.domain.as_deref())?;
        Ok(Port::new(
            id,
            self.display_name.as_str().into(),
            port_type,
            PortGuiMetadata::new(PortLocation::new(self.location.0, self.location.1)),
            required,
        ))
    }
}

/// An editable detached internal interface component bound to an exposed port.
#[pyclass(module = "hrafnix", name = "InterfaceComponent", get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyInterfaceComponent {
    /// Internal node identifier.
    id: String,
    /// Bound exposed port identifier.
    port: String,
    /// Position inside the component canvas.
    position: (i32, i32),
    /// Clockwise rotation in degrees (`0`, `90`, `180`, or `270`).
    rotation: u16,
}

#[pymethods]
impl PyInterfaceComponent {
    /// Creates a new interface component ready to pass to `add_interface_component()`.
    #[new]
    #[pyo3(signature = (id, port, position, *, rotation = 0))]
    fn new(id: String, port: String, position: (i32, i32), rotation: i32) -> PyResult<Self> {
        let rotation = rotation_from_degrees(rotation)?;
        Ok(Self {
            id,
            port,
            position,
            rotation: rotation.degrees(),
        })
    }

    /// Sets the bound exposed port identifier.
    #[setter]
    fn set_port(&mut self, port: String) {
        self.port = port;
    }

    /// Sets the position inside the component canvas.
    #[setter]
    const fn set_position(&mut self, position: (i32, i32)) {
        self.position = position;
    }

    /// Sets the clockwise rotation in degrees (`0`, `90`, `180`, or `270`).
    #[setter]
    fn set_rotation(&mut self, rotation: i32) -> PyResult<()> {
        self.rotation = rotation_from_degrees(rotation)?.degrees();
        Ok(())
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "InterfaceComponent(id={:?}, port={:?}, position={:?}, rotation={})",
            self.id, self.port, self.position, self.rotation
        )
    }
}

impl PyInterfaceComponent {
    /// Converts a domain interface component snapshot into its Python representation.
    pub(super) fn from_domain(interface: &InterfaceComponent) -> Self {
        Self {
            id: interface.id().to_string(),
            port: interface.port().to_string(),
            position: (interface.position().x(), interface.position().y()),
            rotation: interface.rotation().degrees(),
        }
    }

    /// Converts this Python interface component into a domain [`InterfaceComponent`].
    pub(super) fn to_domain(
        &self,
        translations: &hrafnix_shareable_string::SharedStringTranslationMap,
    ) -> PyResult<InterfaceComponent> {
        let id = ComponentKey::new(self.id.as_str().into())
            .map_err(|error| message_error(&error, translations))?;
        let port = PortKey::new(self.port.as_str().into())
            .map_err(|error| message_error(&error, translations))?;
        let rotation = rotation_from_degrees(i32::from(self.rotation))?;
        Ok(InterfaceComponent::new(
            id,
            port,
            Position::new(self.position.0, self.position.1),
            rotation,
        ))
    }
}

/// Editable drawing dimensions and icon reference for a component definition.
#[pyclass(module = "hrafnix", name = "GuiMetadata", get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyGuiMetadata {
    /// Unrotated drawing width.
    width: u16,
    /// Unrotated drawing height.
    height: u16,
    /// Relative icon filename, or `None` when backed by a built-in icon.
    icon: Option<String>,
}

#[pymethods]
impl PyGuiMetadata {
    /// Creates component GUI metadata with drawing dimensions and an optional icon file
    /// reference; `None` uses the built-in icon.
    #[new]
    #[pyo3(signature = (width, height, icon = None))]
    const fn new(width: u16, height: u16, icon: Option<String>) -> Self {
        Self {
            width,
            height,
            icon,
        }
    }

    /// Sets the unrotated drawing width.
    #[setter]
    const fn set_width(&mut self, width: u16) {
        self.width = width;
    }

    /// Sets the unrotated drawing height.
    #[setter]
    const fn set_height(&mut self, height: u16) {
        self.height = height;
    }

    /// Sets the relative icon file reference, or `None` to use the built-in icon.
    #[setter]
    fn set_icon(&mut self, icon: Option<String>) {
        self.icon = icon;
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "GuiMetadata(width={}, height={}, icon={})",
            self.width,
            self.height,
            repr_option(self.icon.as_deref())
        )
    }
}

impl PyGuiMetadata {
    /// Converts domain GUI metadata into its Python representation.
    pub(super) fn from_domain(metadata: &GuiMetadata) -> Self {
        let icon = match metadata.icon() {
            Icon::File(path) => Some(path.to_string()),
            Icon::Builtin => None,
        };
        Self {
            width: metadata.dimensions().width(),
            height: metadata.dimensions().height(),
            icon,
        }
    }

    /// Converts this Python GUI metadata into domain [`GuiMetadata`].
    pub(super) fn to_domain(&self) -> GuiMetadata {
        let icon = match &self.icon {
            Some(path) => Icon::File(Utf8PathBuf::from(path)),
            None => Icon::Builtin,
        };
        GuiMetadata::new(Dimension::new(self.width, self.height), icon)
    }
}

/// Returns the signal or power domain identifier of a port type, if it has one.
pub(super) const fn port_domain(port_type: PortType) -> Option<&'static str> {
    match port_type {
        PortType::Input(kind)
        | PortType::Output(kind)
        | PortType::BidirectionalSignal(kind)
        | PortType::InputMulti(kind) => Some(kind.as_str()),
        PortType::Power(kind, _) | PortType::PowerMulti(kind, _) | PortType::PowerRead(kind) => {
            Some(kind.as_str())
        }
        PortType::PetriNet(_) | PortType::PetriNetMulti(_) | PortType::Unknown => None,
    }
}

/// Returns the valid domain identifiers for a port role, or `None` for an unknown role.
fn role_domains(role: &str) -> Option<Vec<&'static str>> {
    match role {
        "input" | "output" | "bidirectional-signal" | "input-multi" => {
            Some(SignalKind::ALL.iter().map(|kind| kind.as_str()).collect())
        }
        "power-c" | "power-q" | "power-c-multi" | "power-q-multi" | "power-read" => {
            Some(PowerKind::ALL.iter().map(|kind| kind.as_str()).collect())
        }
        "petri-net-c" | "petri-net-q" | "petri-net-c-multi" | "petri-net-q-multi" => {
            Some(Vec::new())
        }
        _ => None,
    }
}

/// Parses a `(role, domain)` pair into a concrete domain [`PortType`].
fn parse_port_type(role: &str, domain: Option<&str>) -> PyResult<PortType> {
    let parse_signal = || -> PyResult<SignalKind> {
        let options = role_domains(role).unwrap_or_default().join(", ");
        let Some(name) = domain else {
            return Err(PyValueError::new_err(format!(
                "role '{role}' requires a signal domain (one of: {options})"
            )));
        };
        SignalKind::from_id(name).ok_or_else(|| {
            PyValueError::new_err(format!(
                "unknown signal domain '{name}' (expected one of: {options})"
            ))
        })
    };
    let parse_power = || -> PyResult<PowerKind> {
        let options = role_domains(role).unwrap_or_default().join(", ");
        let Some(name) = domain else {
            return Err(PyValueError::new_err(format!(
                "role '{role}' requires a power domain (one of: {options})"
            )));
        };
        PowerKind::from_id(name).ok_or_else(|| {
            PyValueError::new_err(format!(
                "unknown power domain '{name}' (expected one of: {options})"
            ))
        })
    };
    let reject_domain = || -> PyResult<()> {
        if domain.is_some() {
            return Err(PyValueError::new_err(format!(
                "role '{role}' does not accept a domain"
            )));
        }
        Ok(())
    };
    match role {
        "input" => Ok(PortType::Input(parse_signal()?)),
        "output" => Ok(PortType::Output(parse_signal()?)),
        "bidirectional-signal" => Ok(PortType::BidirectionalSignal(parse_signal()?)),
        "input-multi" => Ok(PortType::InputMulti(parse_signal()?)),
        "power-c" => Ok(PortType::Power(parse_power()?, PortCausality::C)),
        "power-q" => Ok(PortType::Power(parse_power()?, PortCausality::Q)),
        "power-c-multi" => Ok(PortType::PowerMulti(parse_power()?, PortCausality::C)),
        "power-q-multi" => Ok(PortType::PowerMulti(parse_power()?, PortCausality::Q)),
        "power-read" => Ok(PortType::PowerRead(parse_power()?)),
        "petri-net-c" => {
            reject_domain()?;
            Ok(PortType::PetriNet(PortCausality::C))
        }
        "petri-net-q" => {
            reject_domain()?;
            Ok(PortType::PetriNet(PortCausality::Q))
        }
        "petri-net-c-multi" => {
            reject_domain()?;
            Ok(PortType::PetriNetMulti(PortCausality::C))
        }
        "petri-net-q-multi" => {
            reject_domain()?;
            Ok(PortType::PetriNetMulti(PortCausality::Q))
        }
        _ => Err(PyValueError::new_err(format!(
            "unknown port role '{role}' (expected one of: input, output, power-c, power-q, \
             bidirectional-signal, power-c-multi, power-q-multi, power-read, input-multi, \
             petri-net-c, petri-net-q, petri-net-c-multi, petri-net-q-multi)"
        ))),
    }
}

/// An immutable point-in-time snapshot of a Hrafnix component definition.
#[pyclass(module = "hrafnix", name = "ComponentSnapshot", frozen, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PyComponentSnapshot {
    /// The underlying constant component snapshot.
    inner: constant::Component,
}

#[pymethods]
impl PyComponentSnapshot {
    /// The component display name captured in the snapshot.
    #[getter]
    fn name(&self) -> String {
        self.inner.metadata().display_name().to_string()
    }

    /// The component description captured in the snapshot.
    #[getter]
    fn description(&self) -> String {
        self.inner.metadata().description().to_string()
    }

    /// The component author captured in the snapshot.
    #[getter]
    fn author(&self) -> String {
        self.inner.metadata().author().to_string()
    }

    /// The minimum Hrafnix version captured in the snapshot.
    #[getter]
    fn minimum_version(&self) -> String {
        self.inner.metadata().minimum_version().to_string()
    }

    /// The component GUI metadata captured in the snapshot.
    fn gui_metadata(&self) -> PyGuiMetadata {
        PyGuiMetadata::from_domain(self.inner.gui_metadata())
    }

    /// Exposed ports captured in the snapshot.
    fn ports(&self) -> PyResult<Vec<PyPort>> {
        PyPort::from_snapshot(&self.inner).map_err(standalone_message_error)
    }

    /// Interface components captured in the snapshot.
    fn interface_components(&self) -> Vec<PyInterfaceComponent> {
        self.inner
            .interface_components()
            .iter()
            .map(PyInterfaceComponent::from_domain)
            .collect()
    }

    /// Nested component instances captured in the snapshot.
    fn components(&self) -> Vec<PyComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(PyComponentInstance::from_domain)
            .collect()
    }

    /// Internal connections captured in the snapshot.
    fn connections(&self) -> Vec<PyConnection> {
        self.inner
            .connections()
            .iter()
            .map(PyConnection::from_domain)
            .collect()
    }

    /// Parameter definitions captured in the snapshot.
    fn parameter_definitions(&self) -> Vec<PyParameterDefinition> {
        PyParameterDefinition::from_domain(self.inner.parameter_definition())
    }

    /// Variable definitions captured in the snapshot.
    fn variable_definitions(&self) -> Vec<PyVariableDefinition> {
        PyVariableDefinition::from_domain(self.inner.variable_definition())
    }

    /// Declarative constraints captured in the snapshot.
    fn constraints(&self) -> Vec<PyConstraint> {
        self.inner
            .constraint_definition()
            .iter()
            .map(PyConstraint::from_domain)
            .collect()
    }

    /// Returns a JSON-compatible dictionary describing the component snapshot.
    fn describe(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let (ports, required_port_groups) =
            PyPort::snapshot_ports_and_groups(&self.inner).map_err(standalone_message_error)?;
        describe::describe_component(&self.inner, &ports, &required_port_groups, py)
    }

    /// Document translations captured in the snapshot.
    fn translations(&self) -> PyTranslations {
        PyTranslations::from_domain(self.inner.translations())
    }

    /// Foreground decorations captured in the snapshot.
    fn foreground_decorations(&self) -> Vec<PyForegroundDecoration> {
        self.inner
            .foreground_decorations()
            .iter()
            .map(PyForegroundDecoration::from_domain)
            .collect()
    }

    /// Background decorations captured in the snapshot.
    fn background_decorations(&self) -> Vec<PyBackgroundDecoration> {
        self.inner
            .background_decorations()
            .iter()
            .map(PyBackgroundDecoration::from_domain)
            .collect()
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "ComponentSnapshot(name={:?}, ports={}, components={}, connections={})",
            self.name(),
            self.inner.ports().len(),
            self.inner.components().len(),
            self.inner.connections().len()
        )
    }
}

/// An open Hrafnix component definition.
#[pyclass(module = "hrafnix", name = "Component")]
#[derive(Debug)]
pub(super) struct PyComponent {
    /// The underlying design component.
    inner: Component,
}

impl PyComponent {
    /// Wraps an open design component.
    pub(super) const fn new(inner: Component) -> Self {
        Self { inner }
    }

    /// Creates a local instance only if the definition belongs to the destination project.
    pub(super) fn instantiate_local(
        &self,
        project_directory: &Utf8Path,
        id: ComponentKey,
        position: Position,
        rotation: constant::Rotation,
    ) -> PyResult<constant::ComponentInstance> {
        if self.inner.project_directory() != project_directory {
            return Err(PyValueError::new_err(
                "component definition must belong to the destination project",
            ));
        }
        self.inner
            .instantiate(id, position, rotation)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Checks whether the identified port belongs to any current required-port group.
    fn derived_port_required(&self, id: &PortKey) -> PyResult<bool> {
        self.inner
            .required_port_groups()
            .map(|groups| groups.iter().flatten().any(|member| member == id))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }
}

#[pymethods]
impl PyComponent {
    /// Checks and applies a detached context-manager edit.
    #[pyo3(name = "_commit_edit")]
    fn commit_edit(&self, baseline: EditValue<'_>, proposed: EditValue<'_>) -> PyResult<()> {
        edit::commit(
            baseline,
            proposed,
            Some(&self.inner),
            self.inner.translation_map(),
            |edit| self.inner.commit_edit(edit),
        )
    }

    /// The document's local filename.
    #[getter]
    fn file_name(&self) -> &str {
        self.inner.file_name().as_str()
    }

    /// The absolute path where the document is saved.
    #[getter]
    fn file_path(&self) -> &str {
        self.inner.file_path().as_str()
    }

    /// Whether the document has never been loaded or successfully saved.
    #[getter]
    fn is_in_memory(&self) -> bool {
        self.inner.is_in_memory()
    }

    /// Whether the document has unsaved edits or is an unsaved draft.
    #[getter]
    fn is_dirty(&self) -> bool {
        self.inner.is_dirty()
    }

    /// The document's display name, independent of its filename.
    #[getter]
    fn name(&self) -> String {
        self.inner.name().to_string()
    }

    /// Changes the document's display name.
    #[setter]
    fn set_name(&self, name: String) {
        self.inner.set_name(name);
    }

    /// The document's description.
    #[getter]
    fn description(&self) -> String {
        self.inner.description().to_string()
    }

    /// Changes the document's description.
    #[setter]
    fn set_description(&self, description: String) {
        self.inner.set_description(description);
    }

    /// The document's author.
    #[getter]
    fn author(&self) -> String {
        self.inner.author().to_string()
    }

    /// Changes the document's author.
    #[setter]
    fn set_author(&self, author: String) {
        self.inner.set_author(author);
    }

    /// The minimum Hrafnix version recorded in the document metadata.
    #[getter]
    fn minimum_version(&self) -> String {
        self.inner.minimum_version().to_string()
    }

    /// Returns the component's declarative constraints.
    fn constraints(&self) -> Vec<PyConstraint> {
        self.inner
            .constraint_definition()
            .iter()
            .map(PyConstraint::from_domain)
            .collect()
    }

    /// Replaces the component's declarative constraints.
    fn update_constraints(&self, constraints: Vec<PyConstraint>) {
        self.inner
            .set_constraint_definition(PyConstraint::to_definition(constraints));
    }

    /// Returns the component's source language and translations.
    fn translations(&self) -> PyTranslations {
        PyTranslations::from_domain(&self.inner.translations())
    }

    /// Replaces the component's source language and translations.
    fn update_translations(&self, translations: &PyTranslations) {
        self.inner.set_translations(translations.to_domain());
    }

    /// Returns the component's ordered parameter definitions.
    fn parameter_definitions(&self) -> Vec<PyParameterDefinition> {
        PyParameterDefinition::from_domain(&self.inner.parameter_definition())
    }

    /// Returns the component's ordered variable definitions.
    fn variable_definitions(&self) -> Vec<PyVariableDefinition> {
        PyVariableDefinition::from_domain(&self.inner.variable_definition())
    }

    /// Returns a JSON-compatible dictionary describing the component definition.
    fn describe(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let snapshot = self.inner.snapshot();
        let (ports, required_port_groups) = PyPort::snapshot_ports_and_groups(&snapshot)
            .map_err(|error| message_error(&error, self.inner.translation_map()))?;
        describe::describe_component(&snapshot, &ports, &required_port_groups, py)
    }

    /// Validates keys and replaces the component's ordered parameter definitions.
    fn update_parameter_definitions(
        &self,
        definitions: Vec<PyParameterDefinition>,
    ) -> PyResult<()> {
        self.inner
            .set_parameter_definition(PyParameterDefinition::to_domain(
                definitions,
                self.inner.translation_map(),
            )?);
        Ok(())
    }

    /// Returns snapshots of all foreground decorations in the component.
    fn foreground_decorations(&self) -> Vec<PyForegroundDecoration> {
        self.inner
            .foreground_decorations()
            .iter()
            .map(PyForegroundDecoration::from_domain)
            .collect()
    }

    /// Returns a snapshot of one foreground decoration by ID.
    fn foreground_decoration(&self, decoration_id: &str) -> PyResult<PyForegroundDecoration> {
        self.inner
            .foreground_decoration(decoration_id)
            .map(|item| PyForegroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Adds a foreground decoration to the component and returns it.
    fn add_foreground_decoration(
        &self,
        decoration: &PyForegroundDecoration,
    ) -> PyResult<PyForegroundDecoration> {
        let domain = decoration.to_domain()?;
        self.inner
            .add_foreground_decoration(domain.clone())
            .map(|()| PyForegroundDecoration::from_domain(&domain))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Updates an existing foreground decoration matching the snapshot's ID.
    fn update_foreground_decoration(&self, decoration: &PyForegroundDecoration) -> PyResult<()> {
        self.inner
            .update_foreground_decoration(decoration.to_domain()?)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Renames a foreground decoration ID.
    fn rename_foreground_decoration(&self, decoration_id: &str, new_id: &str) -> PyResult<()> {
        self.inner
            .rename_foreground_decoration(decoration_id, new_id)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Removes and returns a foreground decoration by ID.
    fn remove_foreground_decoration(
        &self,
        decoration_id: &str,
    ) -> PyResult<PyForegroundDecoration> {
        self.inner
            .remove_foreground_decoration(decoration_id)
            .map(|item| PyForegroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns snapshots of all background decorations in the component.
    fn background_decorations(&self) -> Vec<PyBackgroundDecoration> {
        self.inner
            .background_decorations()
            .iter()
            .map(PyBackgroundDecoration::from_domain)
            .collect()
    }

    /// Returns a snapshot of one background decoration by ID.
    fn background_decoration(&self, decoration_id: &str) -> PyResult<PyBackgroundDecoration> {
        self.inner
            .background_decoration(decoration_id)
            .map(|item| PyBackgroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Adds a background decoration to the component and returns it.
    fn add_background_decoration(
        &self,
        decoration: &PyBackgroundDecoration,
    ) -> PyResult<PyBackgroundDecoration> {
        let domain = decoration.to_domain()?;
        self.inner
            .add_background_decoration(domain.clone())
            .map(|()| PyBackgroundDecoration::from_domain(&domain))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Updates an existing background decoration matching the snapshot's ID.
    fn update_background_decoration(&self, decoration: &PyBackgroundDecoration) -> PyResult<()> {
        self.inner
            .update_background_decoration(decoration.to_domain()?)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Renames a background decoration ID.
    fn rename_background_decoration(&self, decoration_id: &str, new_id: &str) -> PyResult<()> {
        self.inner
            .rename_background_decoration(decoration_id, new_id)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Removes and returns a background decoration by ID.
    fn remove_background_decoration(
        &self,
        decoration_id: &str,
    ) -> PyResult<PyBackgroundDecoration> {
        self.inner
            .remove_background_decoration(decoration_id)
            .map(|item| PyBackgroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns the component's editable drawing dimensions and icon reference.
    fn gui_metadata(&self) -> PyGuiMetadata {
        PyGuiMetadata::from_domain(&self.inner.gui_metadata())
    }

    /// Replaces the component's drawing dimensions and icon reference.
    fn update_gui_metadata(&self, metadata: &PyGuiMetadata) {
        self.inner.set_gui_metadata(metadata.to_domain());
    }

    /// Returns snapshots of all exposed ports on the component.
    fn ports(&self) -> PyResult<Vec<PyPort>> {
        PyPort::from_snapshot(&self.inner.snapshot())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns an editable snapshot of one exposed port by ID.
    fn port(&self, port_id: &str) -> PyResult<PyPort> {
        let translations = self.inner.translation_map();
        let id =
            PortKey::new(port_id.into()).map_err(|error| message_error(&error, translations))?;
        let port = self
            .inner
            .port(&id)
            .map_err(|error| message_error(&error, translations))?;
        Ok(PyPort::from_domain(&port, self.derived_port_required(&id)?))
    }

    /// Adds a new unbound exposed port and returns it with `required` set to false.
    fn add_port(&self, port: &PyPort) -> PyResult<PyPort> {
        let translations = self.inner.translation_map();
        let domain = port.to_domain_with_required(translations, false)?;
        let added = PyPort::from_domain(&domain, false);
        self.inner
            .add_port(domain)
            .map(|()| added)
            .map_err(|error| message_error(&error, translations))
    }

    /// Submits an edited exposed port back to the component definition.
    fn update_port(&self, port: &PyPort) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let domain = port.to_domain(translations)?;
        self.inner
            .update_port(domain)
            .map_err(|error| message_error(&error, translations))
    }

    /// Renames an exposed port and rewrites matching interface bindings and connections.
    fn rename_port(&self, port_id: &str, new_id: &str) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id =
            PortKey::new(port_id.into()).map_err(|error| message_error(&error, translations))?;
        let new_id =
            PortKey::new(new_id.into()).map_err(|error| message_error(&error, translations))?;
        self.inner
            .rename_port(&id, new_id)
            .map_err(|error| message_error(&error, translations))
    }

    /// Removes and returns an exposed port and any interface node bound to it.
    fn remove_port(&self, port_id: &str) -> PyResult<PyPort> {
        let translations = self.inner.translation_map();
        let id =
            PortKey::new(port_id.into()).map_err(|error| message_error(&error, translations))?;
        let required = self.derived_port_required(&id)?;
        self.inner
            .remove_port(&id)
            .map(|removed| PyPort::from_domain(&removed, required))
            .map_err(|error| message_error(&error, translations))
    }

    /// Returns the derived required-port groups for this component definition.
    fn required_port_groups(&self) -> PyResult<Vec<Vec<String>>> {
        self.inner
            .required_port_groups()
            .map(|groups| {
                groups
                    .into_iter()
                    .map(|group| group.into_iter().map(|key| key.to_string()).collect())
                    .collect()
            })
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns snapshots of all interface components in the component definition.
    fn interface_components(&self) -> Vec<PyInterfaceComponent> {
        self.inner
            .interface_components()
            .iter()
            .map(PyInterfaceComponent::from_domain)
            .collect()
    }

    /// Returns an editable snapshot of one interface component by ID.
    fn interface_component(&self, instance_id: &str) -> PyResult<PyInterfaceComponent> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .interface_component(&id)
            .map(|interface| PyInterfaceComponent::from_domain(&interface))
            .map_err(|error| message_error(&error, translations))
    }

    /// Adds an internal interface component bound to an exposed port and returns it.
    fn add_interface_component(
        &self,
        interface: &PyInterfaceComponent,
    ) -> PyResult<PyInterfaceComponent> {
        let translations = self.inner.translation_map();
        let domain = interface.to_domain(translations)?;
        self.inner
            .add_interface_component(domain.clone())
            .map(|()| PyInterfaceComponent::from_domain(&domain))
            .map_err(|error| message_error(&error, translations))
    }

    /// Submits an edited interface component back to the component definition.
    fn update_interface_component(&self, interface: &PyInterfaceComponent) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let domain = interface.to_domain(translations)?;
        self.inner
            .update_interface_component(domain)
            .map_err(|error| message_error(&error, translations))
    }

    /// Renames an interface component and rewrites its connected endpoints.
    fn rename_interface_component(&self, instance_id: &str, new_id: &str) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let new_id = ComponentKey::new(new_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .rename_interface_component(&id, new_id)
            .map_err(|error| message_error(&error, translations))
    }

    /// Removes and returns an interface component and cleans up its connections.
    fn remove_interface_component(&self, instance_id: &str) -> PyResult<PyInterfaceComponent> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .remove_interface_component(&id)
            .map(|removed| PyInterfaceComponent::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Returns snapshots of all nested component instances in the component.
    fn components(&self) -> Vec<PyComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(PyComponentInstance::from_domain)
            .collect()
    }

    /// Returns an editable snapshot of one nested component instance by ID.
    fn component(&self, instance_id: &str) -> PyResult<PyComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .component(&id)
            .map(|instance| PyComponentInstance::from_domain(&instance))
            .map_err(|error| message_error(&error, translations))
    }

    /// Places a registered built-in component and returns its editable instance.
    #[pyo3(signature = (instance_id, plugin, component_key, position, *, version = None, rotation = 0))]
    fn add_builtin_component(
        &self,
        instance_id: &str,
        plugin: &str,
        component_key: &str,
        position: (i32, i32),
        version: Option<u32>,
        rotation: i32,
    ) -> PyResult<PyComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let key = builtin_key(plugin, component_key, version)
            .map_err(|error| message_error(&error, translations))?;
        let rotation = rotation_from_degrees(rotation)?;
        self.inner
            .add_builtin_component(
                &key,
                id.clone(),
                Position::new(position.0, position.1),
                rotation,
                BTreeMap::new(),
            )
            .map_err(|error| match error {
                ComponentEditError::Diagnostic(message) => message_error(&message, translations),
                ComponentEditError::UnknownParameter(key) => {
                    pyo3::exceptions::PyKeyError::new_err(key)
                }
                ComponentEditError::NonNumericParameter(key) => {
                    pyo3::exceptions::PyTypeError::new_err(format!(
                        "parameter '{key}' is not numeric"
                    ))
                }
            })?;
        self.inner
            .component(&id)
            .map(|instance| PyComponentInstance::from_domain(&instance))
            .map_err(|error| message_error(&error, translations))
    }

    /// Places an instance of a local component definition and returns its editable instance.
    #[pyo3(signature = (instance_id, component, position, *, rotation = 0))]
    fn add_component(
        &self,
        instance_id: &str,
        component: &Self,
        position: (i32, i32),
        rotation: i32,
    ) -> PyResult<PyComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let rotation = rotation_from_degrees(rotation)?;
        let instance = component.instantiate_local(
            self.inner.project_directory(),
            id,
            Position::new(position.0, position.1),
            rotation,
        )?;
        let result = PyComponentInstance::from_domain(&instance);
        self.inner
            .add_component(instance)
            .map(|()| result)
            .map_err(|error| message_error(&error, translations))
    }

    /// Submits an edited nested component instance back to the component definition.
    fn update_component(&self, component: &PyComponentInstance) -> PyResult<()> {
        self.inner
            .update_component(component.to_domain())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Merges edited parameter values into an existing nested component instance.
    fn update_component_parameters(
        &self,
        instance_id: &str,
        parameters: &PyParameterValues,
    ) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let baseline = self
            .inner
            .component(&id)
            .map_err(|error| message_error(&error, translations))?;
        let mut edited: editable::ComponentInstance = baseline.clone().into();
        edited.merge_parameters(&parameters.to_frozen());
        self.inner
            .commit_edit(DocumentEdit::Instance(Box::new(Edit {
                baseline,
                proposed: edited.into(),
            })))
            .map_err(|error| message_error(&error, translations))
    }

    /// Renames an existing nested component instance and rewrites its connected endpoints.
    fn rename_component(&self, instance_id: &str, new_id: &str) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let new_id = ComponentKey::new(new_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .rename_component(&id, new_id)
            .map_err(|error| message_error(&error, translations))
    }

    /// Removes and returns a nested component instance and cleans up its connections.
    fn remove_component(&self, instance_id: &str) -> PyResult<PyComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .remove_component(&id)
            .map(|removed| PyComponentInstance::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Refreshes a nested instance from its source definition and returns any removed connections.
    fn refresh_component(&self, instance_id: &str) -> PyResult<Vec<PyConnection>> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .refresh_instance(&id)
            .map(|removed| removed.iter().map(PyConnection::from_domain).collect())
            .map_err(|error| message_error(&error, translations))
    }

    /// Returns editable snapshots of all internal connections in the component.
    fn connections(&self) -> Vec<PyConnection> {
        self.inner
            .connections()
            .iter()
            .map(PyConnection::from_domain)
            .collect()
    }

    /// Returns an editable snapshot of the connection matching the directed endpoints.
    fn connection(
        &self,
        source: (String, String),
        destination: (String, String),
    ) -> PyResult<PyConnection> {
        let translations = self.inner.translation_map();
        connection_endpoint(source)
            .and_then(|source| {
                let destination = connection_endpoint(destination)?;
                self.inner.connection(&source, &destination)
            })
            .map(|connection| PyConnection::from_domain(&connection))
            .map_err(|error| message_error(&error, translations))
    }

    /// Connects two ports specified as `(component_id, port_id)` pairs and returns the connection.
    fn connect(
        &self,
        source: (String, String),
        destination: (String, String),
    ) -> PyResult<PyConnection> {
        let translations = self.inner.translation_map();
        let src_ep =
            connection_endpoint(source).map_err(|error| message_error(&error, translations))?;
        let dst_ep = connection_endpoint(destination)
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .add_connection(src_ep.clone(), dst_ep.clone())
            .map_err(|error| message_error(&error, translations))?;
        let created = self
            .inner
            .connections()
            .into_iter()
            .find(|conn| {
                conn.source_component() == src_ep.component()
                    && conn.source_port() == src_ep.port()
                    && conn.destination_component() == dst_ep.component()
                    && conn.destination_port() == dst_ep.port()
            })
            .map_or_else(
                || {
                    PyConnection::from_endpoints(
                        (src_ep.component().to_string(), src_ep.port().to_string()),
                        (dst_ep.component().to_string(), dst_ep.port().to_string()),
                    )
                },
                |conn| PyConnection::from_domain(&conn),
            );
        Ok(created)
    }

    /// Submits an edited internal connection (endpoints and/or midpoints) back to the component.
    fn update_connection(&self, connection: &mut PyConnection) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let (orig_source, orig_destination) = connection.original_endpoints();
        let (new_source, new_destination) = connection.current_endpoints();
        let midpoints = connection.current_midpoints();
        let orig_src_ep = connection_endpoint(orig_source)
            .map_err(|error| message_error(&error, translations))?;
        let orig_dst_ep = connection_endpoint(orig_destination)
            .map_err(|error| message_error(&error, translations))?;
        let new_src_ep =
            connection_endpoint(new_source).map_err(|error| message_error(&error, translations))?;
        let new_dst_ep = connection_endpoint(new_destination)
            .map_err(|error| message_error(&error, translations))?;
        let updated = constant::Connection::from_endpoints(
            new_src_ep,
            new_dst_ep,
            constant::ConnectionLine::new(positions(midpoints)),
        );
        self.inner
            .update_connection(&orig_src_ep, &orig_dst_ep, updated)
            .map_err(|error| message_error(&error, translations))?;
        connection.mark_committed();
        Ok(())
    }

    /// Removes and returns the connection matching the directed endpoints.
    fn disconnect(
        &self,
        source: (String, String),
        destination: (String, String),
    ) -> PyResult<PyConnection> {
        let translations = self.inner.translation_map();
        connection_endpoint(source)
            .and_then(|source| {
                let destination = connection_endpoint(destination)?;
                self.inner.remove_connection(&source, &destination)
            })
            .map(|removed| PyConnection::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Saves the document to its current path.
    fn save(&self) -> PyResult<()> {
        self.inner
            .save()
            .map_err(|errors| collector_error(&errors, self.inner.translation_map()))
    }

    /// Saves to another local filename and adopts it on success.
    fn save_as(&mut self, file_name: &str) -> PyResult<()> {
        self.inner
            .save_as(Utf8Path::new(file_name))
            .map_err(|errors| collector_error(&errors, self.inner.translation_map()))
    }

    /// Reloads from disk, replacing unsaved changes on success.
    fn reload(&self) -> PyResult<()> {
        self.inner
            .reload()
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Discards changes since the last load or save without reading disk.
    fn revert_to_last_save(&self) -> PyResult<()> {
        self.inner
            .revert_to_last_save()
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Captures an immutable point-in-time snapshot of the component.
    fn snapshot(&self) -> PyComponentSnapshot {
        PyComponentSnapshot {
            inner: self.inner.snapshot(),
        }
    }

    /// Restores the component's editable state from a previously captured component snapshot.
    fn restore_snapshot(&self, snapshot: &PyComponentSnapshot) {
        self.inner.restore_snapshot(&snapshot.inner);
    }

    /// Creates an independent in-memory copy of the component within the same project.
    fn fork(&self) -> Self {
        Self::new(self.inner.fork())
    }

    /// Copies the component's current state into another project as an unsaved draft.
    fn copy_to_project(&self, project: &PyProject, file_name: &str) -> PyResult<Self> {
        self.inner
            .copy_to_project(project.inner(), Utf8Path::new(file_name))
            .map(Self::new)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns diagnostics for the requested mode without changing the document.
    #[pyo3(signature = (mode = "full"))]
    fn validate(&self, mode: &str) -> PyResult<Vec<PyDiagnostic>> {
        let diagnostics = self.inner.validate(validation_mode(mode)?);
        let translations = self.inner.translation_map();
        Ok(diagnostics
            .iter()
            .map(|message| PyDiagnostic::render(message, translations))
            .collect())
    }

    /// Checks immediate component source references against their definitions.
    fn check_component_sources(&self) -> PyResult<()> {
        self.inner
            .check_component_sources()
            .map_err(|errors| collector_error(&errors, self.inner.translation_map()))
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Component(file_name={:?}, name={:?})",
            self.inner.file_name().as_str(),
            self.inner.name().as_str()
        )
    }
}
