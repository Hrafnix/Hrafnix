use super::constraint::Constraint;
use super::decoration::{BackgroundDecoration, ForegroundDecoration};
use super::diagnostics::{
    Diagnostic, collector_error, message_error, standalone_message_error, validation_mode,
};
use super::instance::{
    ComponentInstance, Connection, builtin_key, component_edit_error, connection_endpoint,
    positions, rotation_from_degrees, with_numeric_parameters,
};
use super::project::PyProject;
use super::repr_option;
use super::translations::Translations;
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_design::component::Component;
use hrafnix_domain::Icon;
use hrafnix_domain::constant::{
    self, Dimension, GuiMetadata as DomainGuiMetadata,
    InterfaceComponent as DomainInterfaceComponent, Port as DomainPort, PortGuiMetadata,
    PortLocation, Position,
};
use hrafnix_domain::editable;
use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::Message;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::collections::BTreeMap;

/// An editable detached exposed component port. Submit edits via `add_port()` or `update_port()`.
#[pyclass(module = "hrafnix", get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Port {
    /// Port identifier.
    id: String,
    /// Human-readable display name.
    display_name: String,
    /// Connection role identifier (for example `"power"`, `"input"`, or `"petri-net"`).
    role: String,
    /// Signal or power domain identifier, or `None` for domainless roles.
    domain: Option<String>,
    /// Icon-local drawing coordinates `(x, y)`.
    location: (u16, u16),
    /// Whether this port belongs to a required-port group derived from the component's wiring.
    required: bool,
}

#[pymethods]
impl Port {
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

impl Port {
    /// Converts a domain port snapshot into its Python representation.
    fn from_domain(port: &DomainPort, required: bool) -> Self {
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

    /// Builds port views using the same derived flags as the file writer.
    fn from_snapshot(snapshot: &constant::Component) -> Result<Vec<Self>, Message> {
        let file = ComponentFile::try_from(snapshot)?;
        Ok(file
            .ports()
            .iter()
            .map(|port| Self::from_domain(&port.into(), port.required()))
            .collect())
    }

    /// Converts this Python port into a domain [`DomainPort`], validating key and `(role, domain)`.
    fn to_domain(
        &self,
        translations: &hrafnix_shareable_string::SharedStringTranslationMap,
    ) -> PyResult<DomainPort> {
        let id = PortKey::new(self.id.as_str().into())
            .map_err(|error| message_error(&error, translations))?;
        let port_type = parse_port_type(&self.role, self.domain.as_deref())?;
        Ok(DomainPort::new(
            id,
            self.display_name.as_str().into(),
            port_type,
            PortGuiMetadata::new(PortLocation::new(self.location.0, self.location.1)),
            self.required,
        ))
    }
}

/// An editable detached internal interface component bound to an exposed port.
#[pyclass(module = "hrafnix", get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InterfaceComponent {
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
impl InterfaceComponent {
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

impl InterfaceComponent {
    /// Converts a domain interface component snapshot into its Python representation.
    pub(super) fn from_domain(interface: &DomainInterfaceComponent) -> Self {
        Self {
            id: interface.id().to_string(),
            port: interface.port().to_string(),
            position: (interface.position().x(), interface.position().y()),
            rotation: interface.rotation().degrees(),
        }
    }

    /// Converts this Python interface component into a domain [`DomainInterfaceComponent`].
    fn to_domain(
        &self,
        translations: &hrafnix_shareable_string::SharedStringTranslationMap,
    ) -> PyResult<DomainInterfaceComponent> {
        let id = ComponentKey::new(self.id.as_str().into())
            .map_err(|error| message_error(&error, translations))?;
        let port = PortKey::new(self.port.as_str().into())
            .map_err(|error| message_error(&error, translations))?;
        let rotation = rotation_from_degrees(i32::from(self.rotation))?;
        Ok(DomainInterfaceComponent::new(
            id,
            port,
            Position::new(self.position.0, self.position.1),
            rotation,
        ))
    }
}

/// Editable drawing dimensions and icon reference for a component definition.
#[pyclass(module = "hrafnix", get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GuiMetadata {
    /// Unrotated drawing width.
    width: u16,
    /// Unrotated drawing height.
    height: u16,
    /// Relative icon filename, or `None` when backed by a built-in icon.
    icon: Option<String>,
}

#[pymethods]
impl GuiMetadata {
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

impl GuiMetadata {
    /// Converts domain GUI metadata into its Python representation.
    pub(super) fn from_domain(metadata: &DomainGuiMetadata) -> Self {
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

    /// Converts this Python GUI metadata into domain [`DomainGuiMetadata`].
    fn to_domain(&self) -> DomainGuiMetadata {
        let icon = match &self.icon {
            Some(path) => Icon::File(Utf8PathBuf::from(path)),
            None => Icon::Builtin,
        };
        DomainGuiMetadata::new(Dimension::new(self.width, self.height), icon)
    }
}

/// Returns the signal or power domain identifier of a port type, if it has one.
const fn port_domain(port_type: PortType) -> Option<&'static str> {
    match port_type {
        PortType::Input(kind)
        | PortType::Output(kind)
        | PortType::BidirectionalSignal(kind)
        | PortType::InputMulti(kind) => Some(kind.as_str()),
        PortType::Power(kind) | PortType::PowerMulti(kind) => Some(kind.as_str()),
        PortType::PetriNet | PortType::PetriNetMulti | PortType::Unknown => None,
    }
}

/// Parses a `(role, domain)` pair into a concrete domain [`PortType`].
fn parse_port_type(role: &str, domain: Option<&str>) -> PyResult<PortType> {
    let parse_signal = || -> PyResult<SignalKind> {
        let Some(name) = domain else {
            return Err(PyValueError::new_err(format!(
                "role '{role}' requires a signal domain"
            )));
        };
        SignalKind::from_id(name)
            .ok_or_else(|| PyValueError::new_err(format!("unknown signal domain '{name}'")))
    };
    let parse_power = || -> PyResult<PowerKind> {
        let Some(name) = domain else {
            return Err(PyValueError::new_err(format!(
                "role '{role}' requires a power domain"
            )));
        };
        PowerKind::from_id(name)
            .ok_or_else(|| PyValueError::new_err(format!("unknown power domain '{name}'")))
    };
    match role {
        "input" => Ok(PortType::Input(parse_signal()?)),
        "output" => Ok(PortType::Output(parse_signal()?)),
        "bidirectional-signal" => Ok(PortType::BidirectionalSignal(parse_signal()?)),
        "input-multi" => Ok(PortType::InputMulti(parse_signal()?)),
        "power" => Ok(PortType::Power(parse_power()?)),
        "power-multi" => Ok(PortType::PowerMulti(parse_power()?)),
        "petri-net" => {
            if domain.is_some() {
                return Err(PyValueError::new_err(
                    "role 'petri-net' does not accept a domain",
                ));
            }
            Ok(PortType::PetriNet)
        }
        "petri-net-multi" => {
            if domain.is_some() {
                return Err(PyValueError::new_err(
                    "role 'petri-net-multi' does not accept a domain",
                ));
            }
            Ok(PortType::PetriNetMulti)
        }
        _ => Err(PyValueError::new_err(format!("unknown port role '{role}'"))),
    }
}

/// An immutable point-in-time snapshot of a Hrafnix component definition.
#[pyclass(module = "hrafnix", frozen, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ComponentSnapshot {
    /// The underlying constant component snapshot.
    inner: constant::Component,
}

#[pymethods]
impl ComponentSnapshot {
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
    #[getter]
    fn gui_metadata(&self) -> GuiMetadata {
        GuiMetadata::from_domain(self.inner.gui_metadata())
    }

    /// Exposed ports captured in the snapshot.
    #[getter]
    fn ports(&self) -> PyResult<Vec<Port>> {
        Port::from_snapshot(&self.inner).map_err(standalone_message_error)
    }

    /// Interface components captured in the snapshot.
    #[getter]
    fn interface_components(&self) -> Vec<InterfaceComponent> {
        self.inner
            .interface_components()
            .iter()
            .map(InterfaceComponent::from_domain)
            .collect()
    }

    /// Nested component instances captured in the snapshot.
    #[getter]
    fn components(&self) -> Vec<ComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(ComponentInstance::from_domain)
            .collect()
    }

    /// Internal connections captured in the snapshot.
    #[getter]
    fn connections(&self) -> Vec<Connection> {
        self.inner
            .connections()
            .iter()
            .map(Connection::from_domain)
            .collect()
    }

    /// Declarative constraints captured in the snapshot.
    #[getter]
    fn constraints(&self) -> Vec<Constraint> {
        self.inner
            .constraint_definition()
            .iter()
            .map(Constraint::from_domain)
            .collect()
    }

    /// Document translations captured in the snapshot.
    #[getter]
    fn translations(&self) -> Translations {
        Translations::from_domain(self.inner.translations())
    }

    /// Foreground decorations captured in the snapshot.
    #[getter]
    fn foreground_decorations(&self) -> Vec<ForegroundDecoration> {
        self.inner
            .foreground_decorations()
            .iter()
            .map(ForegroundDecoration::from_domain)
            .collect()
    }

    /// Background decorations captured in the snapshot.
    #[getter]
    fn background_decorations(&self) -> Vec<BackgroundDecoration> {
        self.inner
            .background_decorations()
            .iter()
            .map(BackgroundDecoration::from_domain)
            .collect()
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
    fn constraints(&self) -> Vec<Constraint> {
        self.inner
            .constraint_definition()
            .iter()
            .map(Constraint::from_domain)
            .collect()
    }

    /// Replaces the component's declarative constraints.
    fn update_constraints(&self, constraints: Vec<Constraint>) {
        self.inner
            .set_constraint_definition(Constraint::to_definition(constraints));
    }

    /// Returns the component's source language and translations.
    fn translations(&self) -> Translations {
        Translations::from_domain(&self.inner.translations())
    }

    /// Replaces the component's source language and translations.
    fn update_translations(&self, translations: &Translations) {
        self.inner.set_translations(translations.to_domain());
    }

    /// Returns snapshots of all foreground decorations in the component.
    fn foreground_decorations(&self) -> Vec<ForegroundDecoration> {
        self.inner
            .foreground_decorations()
            .iter()
            .map(ForegroundDecoration::from_domain)
            .collect()
    }

    /// Returns a snapshot of one foreground decoration by ID.
    fn foreground_decoration(&self, id: &str) -> PyResult<ForegroundDecoration> {
        self.inner
            .foreground_decoration(id)
            .map(|item| ForegroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Adds a foreground decoration to the component and returns it.
    fn add_foreground_decoration(
        &self,
        decoration: &ForegroundDecoration,
    ) -> PyResult<ForegroundDecoration> {
        let domain = decoration.to_domain()?;
        self.inner
            .add_foreground_decoration(domain.clone())
            .map(|()| ForegroundDecoration::from_domain(&domain))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Updates an existing foreground decoration matching the snapshot's ID.
    fn update_foreground_decoration(&self, decoration: &ForegroundDecoration) -> PyResult<()> {
        self.inner
            .update_foreground_decoration(decoration.to_domain()?)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Renames a foreground decoration ID.
    fn rename_foreground_decoration(&self, id: &str, new_id: &str) -> PyResult<()> {
        self.inner
            .rename_foreground_decoration(id, new_id)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Removes and returns a foreground decoration by ID.
    fn remove_foreground_decoration(&self, id: &str) -> PyResult<ForegroundDecoration> {
        self.inner
            .remove_foreground_decoration(id)
            .map(|item| ForegroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns snapshots of all background decorations in the component.
    fn background_decorations(&self) -> Vec<BackgroundDecoration> {
        self.inner
            .background_decorations()
            .iter()
            .map(BackgroundDecoration::from_domain)
            .collect()
    }

    /// Returns a snapshot of one background decoration by ID.
    fn background_decoration(&self, id: &str) -> PyResult<BackgroundDecoration> {
        self.inner
            .background_decoration(id)
            .map(|item| BackgroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Adds a background decoration to the component and returns it.
    fn add_background_decoration(
        &self,
        decoration: &BackgroundDecoration,
    ) -> PyResult<BackgroundDecoration> {
        let domain = decoration.to_domain()?;
        self.inner
            .add_background_decoration(domain.clone())
            .map(|()| BackgroundDecoration::from_domain(&domain))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Updates an existing background decoration matching the snapshot's ID.
    fn update_background_decoration(&self, decoration: &BackgroundDecoration) -> PyResult<()> {
        self.inner
            .update_background_decoration(decoration.to_domain()?)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Renames a background decoration ID.
    fn rename_background_decoration(&self, id: &str, new_id: &str) -> PyResult<()> {
        self.inner
            .rename_background_decoration(id, new_id)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Removes and returns a background decoration by ID.
    fn remove_background_decoration(&self, id: &str) -> PyResult<BackgroundDecoration> {
        self.inner
            .remove_background_decoration(id)
            .map(|item| BackgroundDecoration::from_domain(&item))
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns the component's editable drawing dimensions and icon reference.
    fn gui_metadata(&self) -> GuiMetadata {
        GuiMetadata::from_domain(&self.inner.gui_metadata())
    }

    /// Replaces the component's drawing dimensions and icon reference.
    fn update_gui_metadata(&self, metadata: &GuiMetadata) {
        self.inner.set_gui_metadata(metadata.to_domain());
    }

    /// Returns snapshots of all exposed ports on the component.
    fn ports(&self) -> PyResult<Vec<Port>> {
        Port::from_snapshot(&self.inner.snapshot())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns a snapshot of one exposed port by ID.
    fn port(&self, port_id: &str) -> PyResult<Port> {
        let translations = self.inner.translation_map();
        let id =
            PortKey::new(port_id.into()).map_err(|error| message_error(&error, translations))?;
        let port = self
            .inner
            .port(&id)
            .map_err(|error| message_error(&error, translations))?;
        Ok(Port::from_domain(&port, self.derived_port_required(&id)?))
    }

    /// Adds a new unbound exposed port and returns it with `required` set to false.
    fn add_port(&self, port: &Port) -> PyResult<Port> {
        let translations = self.inner.translation_map();
        let domain = port.to_domain(translations)?;
        let added = Port::from_domain(&domain, false);
        self.inner
            .add_port(domain)
            .map(|()| added)
            .map_err(|error| message_error(&error, translations))
    }

    /// Submits an edited exposed port back to the component definition.
    fn update_port(&self, port: &Port) -> PyResult<()> {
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
    fn remove_port(&self, port_id: &str) -> PyResult<Port> {
        let translations = self.inner.translation_map();
        let id =
            PortKey::new(port_id.into()).map_err(|error| message_error(&error, translations))?;
        let required = self.derived_port_required(&id)?;
        self.inner
            .remove_port(&id)
            .map(|removed| Port::from_domain(&removed, required))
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
    fn interface_components(&self) -> Vec<InterfaceComponent> {
        self.inner
            .interface_components()
            .iter()
            .map(InterfaceComponent::from_domain)
            .collect()
    }

    /// Returns a snapshot of one interface component by ID.
    fn interface_component(&self, instance_id: &str) -> PyResult<InterfaceComponent> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .interface_component(&id)
            .map(|interface| InterfaceComponent::from_domain(&interface))
            .map_err(|error| message_error(&error, translations))
    }

    /// Adds an internal interface component bound to an exposed port and returns it.
    fn add_interface_component(
        &self,
        interface: &InterfaceComponent,
    ) -> PyResult<InterfaceComponent> {
        let translations = self.inner.translation_map();
        let domain = interface.to_domain(translations)?;
        self.inner
            .add_interface_component(domain.clone())
            .map(|()| InterfaceComponent::from_domain(&domain))
            .map_err(|error| message_error(&error, translations))
    }

    /// Submits an edited interface component back to the component definition.
    fn update_interface_component(&self, interface: &InterfaceComponent) -> PyResult<()> {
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
    fn remove_interface_component(&self, instance_id: &str) -> PyResult<InterfaceComponent> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .remove_interface_component(&id)
            .map(|removed| InterfaceComponent::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Returns snapshots of all nested component instances in the component.
    fn components(&self) -> Vec<ComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(ComponentInstance::from_domain)
            .collect()
    }

    /// Returns a snapshot of one nested component instance by ID.
    fn component(&self, instance_id: &str) -> PyResult<ComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .component(&id)
            .map(|instance| ComponentInstance::from_domain(&instance))
            .map_err(|error| message_error(&error, translations))
    }

    /// Places a registered built-in using defaults and optional numeric parameter expressions.
    #[pyo3(signature = (instance_id, plugin, component_key, version, position, *, rotation = 0, parameters = None))]
    #[allow(clippy::too_many_arguments)]
    fn add_builtin_component(
        &self,
        instance_id: &str,
        plugin: &str,
        component_key: &str,
        version: u32,
        position: (i32, i32),
        rotation: i32,
        parameters: Option<BTreeMap<String, String>>,
    ) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let key = builtin_key(plugin, component_key, version)
            .map_err(|error| message_error(&error, translations))?;
        let rotation = rotation_from_degrees(rotation)?;
        self.inner
            .add_builtin_component(
                &key,
                id,
                Position::new(position.0, position.1),
                rotation,
                parameters.unwrap_or_default(),
            )
            .map_err(|error| component_edit_error(error, translations))
    }

    /// Places an instance of a local component definition.
    #[pyo3(signature = (instance_id, component, position, *, rotation = 0, parameters = None))]
    fn add_component(
        &self,
        instance_id: &str,
        component: &Self,
        position: (i32, i32),
        rotation: i32,
        parameters: Option<BTreeMap<String, String>>,
    ) -> PyResult<()> {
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
        let instance = with_numeric_parameters(instance, parameters.unwrap_or_default())
            .map_err(|error| component_edit_error(error, translations))?;
        self.inner
            .add_component(instance)
            .map_err(|error| message_error(&error, translations))
    }

    /// Moves an existing nested component instance to a new drawing position.
    fn move_component(&self, instance_id: &str, position: (i32, i32)) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let instance = self
            .inner
            .component(&id)
            .map_err(|error| message_error(&error, translations))?;
        let mut edited: editable::ComponentInstance = instance.into();
        edited.set_position(Position::new(position.0, position.1).into());
        self.inner
            .update_component(edited.into())
            .map_err(|error| message_error(&error, translations))
    }

    /// Rotates an existing nested component instance to an exact quarter turn (0, 90, 180, or 270).
    fn rotate_component(&self, instance_id: &str, rotation: i32) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        let rotation = rotation_from_degrees(rotation)?;
        let instance = self
            .inner
            .component(&id)
            .map_err(|error| message_error(&error, translations))?;
        let mut edited: editable::ComponentInstance = instance.into();
        edited.set_rotation(rotation.into());
        self.inner
            .update_component(edited.into())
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
    fn remove_component(&self, instance_id: &str) -> PyResult<ComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .remove_component(&id)
            .map(|removed| ComponentInstance::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Refreshes a nested instance from its source definition and returns any removed connections.
    fn refresh_component(&self, instance_id: &str) -> PyResult<Vec<Connection>> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .refresh_instance(&id)
            .map(|removed| removed.iter().map(Connection::from_domain).collect())
            .map_err(|error| message_error(&error, translations))
    }

    /// Updates numeric parameter expressions on an existing nested component instance.
    ///
    /// Leaves the component definition unchanged if any parameter cannot be edited.
    /// Use `validate()` to check the resulting expressions and constraints.
    fn set_component_parameters(
        &self,
        instance_id: &str,
        parameters: BTreeMap<String, String>,
    ) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .set_component_parameters(&id, parameters)
            .map_err(|error| component_edit_error(error, translations))
    }

    /// Returns editable snapshots of all internal connections in the component.
    fn connections(&self) -> Vec<Connection> {
        self.inner
            .connections()
            .iter()
            .map(Connection::from_domain)
            .collect()
    }

    /// Connects two ports specified as `(component_id, port_id)` pairs and returns the connection.
    fn connect(
        &self,
        source: (String, String),
        destination: (String, String),
    ) -> PyResult<Connection> {
        let translations = self.inner.translation_map();
        let src_ep = connection_endpoint(source)
            .map_err(|error| message_error(&error, translations))?;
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
                    Connection::from_endpoints(
                        (src_ep.component().to_string(), src_ep.port().to_string()),
                        (dst_ep.component().to_string(), dst_ep.port().to_string()),
                    )
                },
                |conn| Connection::from_domain(&conn),
            );
        Ok(created)
    }

    /// Submits an edited internal connection (endpoints and/or midpoints) back to the component.
    fn update_connection(&self, connection: &mut Connection) -> PyResult<()> {
        let translations = self.inner.translation_map();
        let (orig_source, orig_destination) = connection.original_endpoints();
        let (new_source, new_destination) = connection.current_endpoints();
        let midpoints = connection.current_midpoints();
        let orig_src_ep = connection_endpoint(orig_source.clone())
            .map_err(|error| message_error(&error, translations))?;
        let orig_dst_ep = connection_endpoint(orig_destination.clone())
            .map_err(|error| message_error(&error, translations))?;
        let new_src_ep = connection_endpoint(new_source.clone())
            .map_err(|error| message_error(&error, translations))?;
        let new_dst_ep = connection_endpoint(new_destination.clone())
            .map_err(|error| message_error(&error, translations))?;
        if (orig_source, orig_destination) != (new_source, new_destination) {
            self.inner
                .set_connection_endpoints(
                    &orig_src_ep,
                    &orig_dst_ep,
                    new_src_ep.clone(),
                    new_dst_ep.clone(),
                )
                .map_err(|error| message_error(&error, translations))?;
        }
        self.inner
            .set_connection_midpoints(&new_src_ep, &new_dst_ep, positions(midpoints))
            .map_err(|error| message_error(&error, translations))?;
        connection.mark_committed();
        Ok(())
    }

    /// Removes and returns the connection matching the directed endpoints.
    fn disconnect(
        &self,
        source: (String, String),
        destination: (String, String),
    ) -> PyResult<Connection> {
        let translations = self.inner.translation_map();
        connection_endpoint(source)
            .and_then(|source| {
                let destination = connection_endpoint(destination)?;
                self.inner.remove_connection(&source, &destination)
            })
            .map(|removed| Connection::from_domain(&removed))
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
    fn snapshot(&self) -> ComponentSnapshot {
        ComponentSnapshot {
            inner: self.inner.snapshot(),
        }
    }

    /// Restores the component's editable state from a previously captured component snapshot.
    fn restore_snapshot(&self, snapshot: &ComponentSnapshot) {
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
    fn validate(&self, mode: &str) -> PyResult<Vec<Diagnostic>> {
        let diagnostics = self.inner.validate(validation_mode(mode)?);
        let translations = self.inner.translation_map();
        Ok(diagnostics
            .iter()
            .map(|message| Diagnostic::render(message, translations))
            .collect())
    }

    /// Checks immediate component source references against their definitions.
    fn check_component_sources(&self) -> PyResult<()> {
        self.inner
            .check_component_sources()
            .map_err(|errors| collector_error(&errors, self.inner.translation_map()))
    }
}
