use super::component::PyComponent;
use super::constraint::Constraint;
use super::datastore::PyGlobalSettings;
use super::decoration::{BackgroundDecoration, ForegroundDecoration};
use super::diagnostics::{Diagnostic, collector_error, message_error, validation_mode};
use super::instance::{
    ComponentInstance, Connection, builtin_key, component_edit_error, connection_endpoint,
    positions, rotation_from_degrees, with_numeric_parameters,
};
use super::project::PyProject;
use super::translations::Translations;
use camino::Utf8Path;
use hrafnix_design::model::Model;
use hrafnix_domain::constant::{self, Position};
use hrafnix_domain::editable;
use hrafnix_keys::ComponentKey;
use pyo3::prelude::*;
use std::collections::BTreeMap;

/// An immutable point-in-time snapshot of a Hrafnix model.
#[pyclass(module = "hrafnix", frozen, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ModelSnapshot {
    /// The underlying constant model snapshot.
    inner: constant::Model,
}

#[pymethods]
impl ModelSnapshot {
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
    #[getter]
    fn components(&self) -> Vec<ComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(ComponentInstance::from_domain)
            .collect()
    }

    /// Connections captured in the snapshot.
    #[getter]
    fn connections(&self) -> Vec<Connection> {
        self.inner
            .connections()
            .iter()
            .map(Connection::from_domain)
            .collect()
    }

    /// Global settings captured in the snapshot.
    #[getter]
    fn global_settings(&self) -> PyGlobalSettings {
        PyGlobalSettings::from_frozen(self.inner.global_settings())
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

    /// Returns the model's declarative constraints.
    fn constraints(&self) -> Vec<Constraint> {
        self.inner
            .constraint_definition()
            .iter()
            .map(Constraint::from_domain)
            .collect()
    }

    /// Replaces the model's declarative constraints.
    fn update_constraints(&self, constraints: Vec<Constraint>) {
        self.inner
            .set_constraint_definition(Constraint::to_definition(constraints));
    }

    /// Returns the model's source language and translations.
    fn translations(&self) -> Translations {
        Translations::from_domain(&self.inner.translations())
    }

    /// Replaces the model's source language and translations.
    fn update_translations(&self, translations: &Translations) {
        self.inner.set_translations(translations.to_domain());
    }

    /// Returns snapshots of all foreground decorations in the model.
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

    /// Adds a foreground decoration to the model and returns it.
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

    /// Returns snapshots of all background decorations in the model.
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

    /// Adds a background decoration to the model and returns it.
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

    /// Returns snapshots of all component instances in the model.
    fn components(&self) -> Vec<ComponentInstance> {
        self.inner
            .components()
            .iter()
            .map(ComponentInstance::from_domain)
            .collect()
    }

    /// Returns a snapshot of one component instance by ID.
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
        component: &PyComponent,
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

    /// Moves an existing component instance to a new drawing position.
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

    /// Rotates an existing component instance to an exact quarter turn (0, 90, 180, or 270).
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
    fn remove_component(&self, instance_id: &str) -> PyResult<ComponentInstance> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .remove_component(&id)
            .map(|removed| ComponentInstance::from_domain(&removed))
            .map_err(|error| message_error(&error, translations))
    }

    /// Refreshes an instance from its source definition and returns any removed connections.
    fn refresh_component(&self, instance_id: &str) -> PyResult<Vec<Connection>> {
        let translations = self.inner.translation_map();
        let id = ComponentKey::new(instance_id.into())
            .map_err(|error| message_error(&error, translations))?;
        self.inner
            .refresh_instance(&id)
            .map(|removed| removed.iter().map(Connection::from_domain).collect())
            .map_err(|error| message_error(&error, translations))
    }

    /// Updates numeric parameter expressions on an existing component instance.
    ///
    /// Leaves the model unchanged if the instance or any parameter cannot be edited.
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

    /// Returns editable snapshots of all connections in the model.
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

    /// Submits an edited connection (endpoints and/or midpoints) back to the model.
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

    /// Captures an immutable point-in-time snapshot of the model.
    fn snapshot(&self) -> ModelSnapshot {
        ModelSnapshot {
            inner: self.inner.snapshot(),
        }
    }

    /// Restores the model's editable state from a previously captured model snapshot.
    fn restore_snapshot(&self, snapshot: &ModelSnapshot) {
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
