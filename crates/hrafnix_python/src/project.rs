use super::{
    builtins::{self, PyBuiltinComponentInfo},
    component::PyComponent,
    diagnostics::{message_error, standalone_message_error},
    model::PyModel,
    results::{self, PySimulationResult},
    workflows::{self, PySimulateReport, PyTestReport},
};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_built_in_registry::search::SearchDatabase;
use hrafnix_design::project::Project;
use hrafnix_simulation::RESULTS_DIR;
use pyo3::{exceptions::PyValueError, prelude::*};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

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
    /// Lazily built built-in palette search index backed by this project's translations.
    builtin_search: OnceLock<SearchDatabase>,
}

impl PyProject {
    /// Wraps a design project handle with an uninitialized built-in search index.
    const fn new(inner: Project) -> Self {
        Self {
            inner,
            builtin_search: OnceLock::new(),
        }
    }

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
            .map(Self::new)
            .map_err(standalone_message_error)
    }

    /// Creates a project draft. Call `save()` to write its manifest.
    #[staticmethod]
    fn create(working_directory: PathBuf, name: String) -> PyResult<Self> {
        Project::create(project_path(working_directory)?, name)
            .map(Self::new)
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

    /// Absolute path of the project's results directory.
    #[getter]
    fn results_dir(&self) -> String {
        self.inner
            .working_directory()
            .join(RESULTS_DIR)
            .into_string()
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

    /// Lists saved `.hxr` result folders and `.hxrc` result files under `results/simulation/`.
    fn list_result_files(&self) -> PyResult<Vec<String>> {
        results::list_result_files(self.inner.working_directory().as_std_path())
    }

    /// Opens a saved `.hxr` or `.hxrc` simulation result under `results/simulation/`.
    fn open_result(&self, py: Python<'_>, file_name: &str) -> PyResult<PySimulationResult> {
        let project_root = self.inner.working_directory().as_std_path().to_path_buf();
        py.detach(|| PySimulationResult::open_in_project(&project_root, file_name))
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

    /// Returns all registered built-in plugin identifiers in ascending lexical order.
    #[allow(clippy::unused_self)]
    fn list_builtin_plugins(&self) -> Vec<String> {
        builtins::list_builtin_plugins()
    }

    /// Lists all registered built-in components, optionally filtered by plugin name.
    #[pyo3(signature = (plugin = None))]
    fn list_builtin_components(&self, plugin: Option<&str>) -> Vec<PyBuiltinComponentInfo> {
        builtins::list_builtin_components(plugin, self.inner.translation_map())
    }

    /// Returns a built-in component's registered versions in ascending numeric order.
    #[allow(clippy::unused_self)]
    fn list_builtin_versions(&self, plugin: &str, component_key: &str) -> PyResult<Vec<u32>> {
        builtins::list_builtin_versions(plugin, component_key)
    }

    /// Returns one registered built-in component, defaulting to its latest version.
    #[pyo3(signature = (plugin, component_key, version = None))]
    fn get_builtin_component(
        &self,
        plugin: &str,
        component_key: &str,
        version: Option<u32>,
    ) -> PyResult<PyBuiltinComponentInfo> {
        builtins::get_builtin_component(
            plugin,
            component_key,
            version,
            self.inner.translation_map(),
        )
    }

    /// Returns latest built-in versions matching every query word in English, most relevant first.
    fn search_builtin_components(&self, query: &str) -> Vec<PyBuiltinComponentInfo> {
        let translations = self.inner.translation_map();
        let search_db = self
            .builtin_search
            .get_or_init(|| builtins::build_search_database(translations));
        builtins::search_builtin_components(query, search_db, translations)
    }

    /// Runs simulation for `model` in this project, releasing the GIL while executing.
    #[pyo3(signature = (model, threads = 0, single_file = false))]
    fn simulate(
        &self,
        py: Python<'_>,
        model: String,
        threads: usize,
        single_file: bool,
    ) -> PySimulateReport {
        workflows::run_simulate(
            py,
            self.inner.working_directory().to_path_buf(),
            self.inner.translation_map(),
            model,
            threads,
            single_file,
        )
    }

    /// Runs baseline test(s) for this project, releasing the GIL while executing.
    #[pyo3(signature = (test = None, case = None, threads = 0, update = false, keep_results = false))]
    fn test(
        &self,
        py: Python<'_>,
        test: Option<String>,
        case: Option<String>,
        threads: usize,
        update: bool,
        keep_results: bool,
    ) -> PyTestReport {
        workflows::run_test(
            py,
            self.inner.working_directory().to_path_buf(),
            self.inner.translation_map(),
            test,
            case,
            threads,
            update,
            keep_results,
        )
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
