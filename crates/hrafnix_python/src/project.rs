use super::{
    component::PyComponent,
    diagnostics::{message_error, standalone_message_error},
    model::PyModel,
};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_design::project::Project;
use pyo3::{exceptions::PyValueError, prelude::*};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Converts Python path-like input without changing the filesystem path.
fn project_path(path: PathBuf) -> PyResult<Utf8PathBuf> {
    Utf8PathBuf::from_path_buf(path)
        .map_err(|_| PyValueError::new_err("project path must be valid UTF-8"))
}

/// A Hrafnix project rooted at a directory containing a `hrafnix.toml` manifest.
#[pyclass(module = "hrafnix", name = "Project")]
#[derive(Debug)]
pub(super) struct PyProject {
    /// The underlying design project.
    inner: Project,
}

impl PyProject {
    /// Returns the underlying design project handle.
    pub(super) const fn inner(&self) -> &Project {
        &self.inner
    }
}

#[pymethods]
impl PyProject {
    /// Opens a project from an existing manifest.
    #[staticmethod]
    fn open(working_directory: PathBuf) -> PyResult<Self> {
        Project::open(project_path(working_directory)?)
            .map(|inner| Self { inner })
            .map_err(standalone_message_error)
    }

    /// Creates a project draft. Call `save()` to write its manifest.
    #[staticmethod]
    fn create(working_directory: PathBuf, name: String) -> PyResult<Self> {
        Project::create(project_path(working_directory)?, name)
            .map(|inner| Self { inner })
            .map_err(standalone_message_error)
    }

    /// Writes the project manifest.
    fn save(&self) -> PyResult<()> {
        self.inner
            .save()
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Absolute path of the project root.
    #[getter]
    fn working_directory(&self) -> &str {
        self.inner.working_directory().as_str()
    }

    /// Absolute path of the project manifest.
    #[getter]
    fn manifest_path(&self) -> String {
        self.inner.manifest_path().into_string()
    }

    /// Absolute path of the project's models directory.
    #[getter]
    fn models_dir(&self) -> String {
        self.inner.models_dir().into_string()
    }

    /// Absolute path of the project's components directory.
    #[getter]
    fn components_dir(&self) -> String {
        self.inner.components_dir().into_string()
    }

    /// Absolute path of the project's data directory.
    #[getter]
    fn data_dir(&self) -> String {
        self.inner.data_dir().into_string()
    }

    /// Absolute path of the project's dependencies directory.
    #[getter]
    fn dependencies_dir(&self) -> String {
        self.inner.dependencies_dir().into_string()
    }

    /// Declared package dependencies keyed by project key.
    #[getter]
    fn dependencies(&self) -> BTreeMap<String, String> {
        self.inner
            .dependencies()
            .iter()
            .map(|(key, version)| (key.to_string(), version.to_string()))
            .collect()
    }

    /// The project package name.
    #[getter]
    fn name(&self) -> String {
        self.inner.name().to_string()
    }

    /// Changes the project package name.
    #[setter]
    fn set_name(&self, name: String) -> PyResult<()> {
        self.inner
            .set_name(name)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// The exact project package version as major.minor.patch.
    #[getter]
    fn version(&self) -> String {
        self.inner.version().to_string()
    }

    /// Changes the project package version.
    #[setter]
    fn set_version(&self, version: &str) -> PyResult<()> {
        self.inner
            .set_version(version)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Lists saved local model filenames.
    fn list_model_files(&self) -> PyResult<Vec<String>> {
        self.inner
            .list_model_files()
            .map(|files| files.into_iter().map(Utf8PathBuf::into_string).collect())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Lists saved local component filenames.
    fn list_component_files(&self) -> PyResult<Vec<String>> {
        self.inner
            .list_component_files()
            .map(|files| files.into_iter().map(Utf8PathBuf::into_string).collect())
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Opens a local .hxm file, or starts a draft if it does not exist.
    fn open_model(&self, file_name: &str) -> PyResult<PyModel> {
        self.inner
            .open_model(Utf8Path::new(file_name))
            .map(PyModel::new)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Opens a local .hxc file, or starts a draft if it does not exist.
    fn open_component(&self, file_name: &str) -> PyResult<PyComponent> {
        self.inner
            .open_component(Utf8Path::new(file_name))
            .map(PyComponent::new)
            .map_err(|error| message_error(&error, self.inner.translation_map()))
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Project(name={:?}, working_directory={:?})",
            self.inner.name().as_str(),
            self.inner.working_directory().as_str()
        )
    }
}
