use super::component::PyComponent;
use super::constraint::PyConstraint;
use super::datastore::{PyGlobalSettings, PyParameterValues};
use super::decoration::{PyBackgroundDecoration, PyForegroundDecoration};
use super::describe;
use super::diagnostics::{PyDiagnostic, collector_error, message_error, validation_mode};
use super::edit::{self, EditValue};
use super::instance::{
    PyComponentInstance, PyConnection, builtin_key, connection_endpoint, positions,
    rotation_from_degrees,
};
use super::parameter_definition::{PyParameterDefinition, PyVariableDefinition};
use super::project::PyProject;
use super::translations::PyTranslations;
use camino::Utf8Path;
use hrafnix_design::component::ComponentEditError;
use hrafnix_design::edit::{DocumentEdit, Edit};
use hrafnix_design::model::Model;
use hrafnix_domain::constant::{self, Position};
use hrafnix_domain::editable;
use hrafnix_keys::ComponentKey;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::collections::BTreeMap;

/// An immutable point-in-time snapshot of a Hrafnix model.
#[pyclass(module = "hrafnix", name = "ModelSnapshot", frozen, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PyModelSnapshot {
    /// The underlying constant model snapshot.
    inner: constant::Model,
}

#[pymethods]
impl PyModelSnapshot {
    /// The model display name captured in the snapshot.
    #[getter]
    fn name(&self) -> String {
        self.inner.metadata().display_name().to_string()
    }

    /// The model description captured in the snapshot.
    #[getter]
    fn description(&self) -> String {
        self.inner.metadata().description().to_string()
    }

    /// The model author captured in the snapshot.
    #[getter]
    fn author(&self) -> String {
        self.inner.metadata().author().to_string()
    }

    /// The minimum Hrafnix version captured in the snapshot.
    #[getter]
    fn minimum_version(&self) -> String {
        self.inner.metadata().minimum_version().to_string()
    }

    /// Component instances captured in the snapshot.
    fn components(&self) -> Vec<PyComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(PyComponentInstance::from_domain)
            .collect()
    }

    /// Connections captured in the snapshot.
    fn connections(&self) -> Vec<PyConnection> {
        self.inner
            .connections()
            .iter()
            .map(PyConnection::from_domain)
            .collect()
    }

    /// Global settings captured in the snapshot.
    fn global_settings(&self) -> PyGlobalSettings {
        PyGlobalSettings::from_frozen(self.inner.global_settings())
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

    /// Returns a JSON-compatible dictionary describing the model snapshot.
    fn describe(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        describe::describe_model(&self.inner, py)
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
            "ModelSnapshot(name={:?}, components={}, connections={})",
            self.name(),
            self.inner.components().len(),
            self.inner.connections().len()
        )
    }
}

/// An open Hrafnix model.
#[pyclass(module = "hrafnix", name = "Model")]
#[derive(Debug)]
pub(super) struct PyModel {
    /// The underlying design model.
    inner: Model,
}

impl PyModel {
    /// Wraps an open design model.
    pub(super) const fn new(inner: Model) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl PyModel {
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

    /// Returns the model's editable global settings. Submit changes via `update_global_settings()`.
    fn global_settings(&self) -> PyGlobalSettings {
        PyGlobalSettings::from_frozen(&self.inner.global_settings())
    }

    /// Merges edited global settings back into the model.
    fn update_global_settings(&self, settings: &PyGlobalSettings) {
        self.inner.merge_global_settings(&settings.to_frozen());
    }

    /// Captures independent baseline and working copies of the same settings snapshot.
    #[pyo3(name = "_begin_global_settings_edit")]
    fn begin_global_settings_edit(&self) -> (PyGlobalSettings, PyGlobalSettings) {
        let baseline = self.inner.global_settings();
        (
            PyGlobalSettings::from_frozen(&baseline),
            PyGlobalSettings::from_frozen(&baseline),
        )
    }

    /// Commits the working copy's changes relative to the baseline.
    #[pyo3(name = "_commit_global_settings_edit")]
    fn commit_global_settings_edit(
        &self,
        baseline: &PyGlobalSettings,
        edited: &PyGlobalSettings,
    ) -> PyResult<()> {
        self.inner
            .commit_global_settings_edit(&baseline.to_frozen(), &edited.to_frozen())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Checks and applies a detached context-manager edit.
    #[pyo3(name = "_commit_edit")]
    fn commit_edit(&self, baseline: EditValue<'_>, proposed: EditValue<'_>) -> PyResult<()> {
        edit::commit(
            baseline,
            proposed,
            None,
            self.inner.translation_map(),
            |edit| self.inner.commit_edit(edit),
        )
    }

    /// Returns the model's ordered parameter definitions.
    fn parameter_definitions(&self) -> Vec<PyParameterDefinition> {
        PyParameterDefinition::from_domain(&self.inner.parameter_definition())
    }

    /// Returns the model's ordered variable definitions.
    fn variable_definitions(&self) -> Vec<PyVariableDefinition> {
        PyVariableDefinition::from_domain(&self.inner.variable_definition())
    }

    /// Returns a JSON-compatible dictionary describing the model.
    fn describe(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        describe::describe_model(&self.inner.snapshot(), py)
    }

    /// Returns the model's declarative constraints.
    fn constraints(&self) -> Vec<PyConstraint> {
        self.inner
            .constraint_definition()
            .iter()
            .map(PyConstraint::from_domain)
            .collect()
    }

    /// Replaces the model's declarative constraints.
    fn update_constraints(&self, constraints: Vec<PyConstraint>) {
        self.inner
            .set_constraint_definition(PyConstraint::to_definition(constraints));
    }

    /// Returns the model's source language and translations.
    fn translations(&self) -> PyTranslations {
        PyTranslations::from_domain(&self.inner.translations())
    }

    /// Replaces the model's source language and translations.
    fn update_translations(&self, translations: &PyTranslations) {
        self.inner.set_translations(translations.to_domain());
    }

    /// Returns snapshots of all foreground decorations in the model.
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

    /// Adds a foreground decoration to the model and returns it.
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

    /// Returns snapshots of all background decorations in the model.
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

    /// Adds a background decoration to the model and returns it.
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

    /// Returns snapshots of all component instances in the model.
    fn components(&self) -> Vec<PyComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(PyComponentInstance::from_domain)
            .collect()
    }

    /// Returns an editable snapshot of one component instance by ID.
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
        component: &PyComponent,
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

    /// Submits an edited component instance back to the model.
    fn update_component(&self, component: &PyComponentInstance) -> PyResult<()> {
        self.inner
            .update_component(component.to_domain())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Merges edited parameter values into an existing component instance.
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

    /// Renames an existing component instance and rewrites its connected endpoints.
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

    /// Removes and returns a component instance and cleans up its connections.
    fn remove_component(&self, instance_id: &str) -> PyResult<PyComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .remove_component(&id)
            .map(|removed| PyComponentInstance::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Refreshes an instance from its source definition and returns any removed connections.
    fn refresh_component(&self, instance_id: &str) -> PyResult<Vec<PyConnection>> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .refresh_instance(&id)
            .map(|removed| removed.iter().map(PyConnection::from_domain).collect())
            .map_err(|error| message_error(&error, translations))
    }

    /// Returns editable snapshots of all connections in the model.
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

    /// Submits an edited connection (endpoints and/or midpoints) back to the model.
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

    /// Captures an immutable point-in-time snapshot of the model.
    fn snapshot(&self) -> PyModelSnapshot {
        PyModelSnapshot {
            inner: self.inner.snapshot(),
        }
    }

    /// Restores the model's editable state from a previously captured model snapshot.
    fn restore_snapshot(&self, snapshot: &PyModelSnapshot) {
        self.inner.restore_snapshot(&snapshot.inner);
    }

    /// Creates an independent in-memory copy of the model within the same project.
    fn fork(&self) -> Self {
        Self::new(self.inner.fork())
    }

    /// Copies the model's current state into another project as an unsaved draft.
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
            "Model(file_name={:?}, name={:?})",
            self.inner.file_name().as_str(),
            self.inner.name().as_str()
        )
    }
}
