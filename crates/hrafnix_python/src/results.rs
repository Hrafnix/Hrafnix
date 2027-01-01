//! Project-level Zarr v3 simulation result reader bindings.

use hrafnix_simulation::{
    RESULTS_DIR, SIMULATION_RESULTS_DIR, ZipZarrStore, decode_zarr_path_segment,
    encode_zarr_path_segment,
};
use pyo3::exceptions::{PyFileNotFoundError, PyOSError, PyValueError};
use pyo3::prelude::*;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use zarrs::array::{Array, ArrayCreateError, ArraySubset};
use zarrs::filesystem::FilesystemStore;
use zarrs::group::{Group, GroupCreateError};
use zarrs::storage::{ReadableListableStorage, StoreKey, StorePrefix};

/// Metadata describing one recorded component port inside a Zarr simulation result.
#[pyclass(module = "hrafnix", name = "ResultPortInfo")]
#[derive(Debug, Clone)]
pub(super) struct PyResultPortInfo {
    /// Hierarchical component path joined with `/` (for example, `"mass"` or `"sub/gain"`).
    component: String,
    /// Port identifier on the component.
    port: String,
    /// Dense multiport subport index, or `None` for single ports.
    subport: Option<usize>,
    /// Runtime simulation node identifier.
    node_id: usize,
    /// Domain kind string (for example, `"translational_mechanical"` or `"signal"`).
    node_kind: String,
    /// Port role string (for example, `"power-q"` or `"output"`).
    port_type: String,
    /// Whether this port was connected to at least one peer endpoint.
    connected: bool,
    /// Sorted variable names available under this port group.
    variables: Vec<String>,
}

#[pymethods]
impl PyResultPortInfo {
    /// Hierarchical component path (segments separated by `/`).
    #[getter]
    fn component(&self) -> &str {
        &self.component
    }

    /// Port identifier on the component.
    #[getter]
    fn port(&self) -> &str {
        &self.port
    }

    /// Dense multiport subport index, or `None` for a single port.
    #[getter]
    const fn subport(&self) -> Option<usize> {
        self.subport
    }

    /// Backing runtime node identifier.
    #[getter]
    const fn node_id(&self) -> usize {
        self.node_id
    }

    /// Runtime node domain kind.
    #[getter]
    fn node_kind(&self) -> &str {
        &self.node_kind
    }

    /// Port connection role identifier.
    #[getter]
    fn port_type(&self) -> &str {
        &self.port_type
    }

    /// Whether this port was connected to another endpoint during simulation.
    #[getter]
    const fn connected(&self) -> bool {
        self.connected
    }

    /// Sorted variable names recorded for this port.
    #[getter]
    fn variables(&self) -> Vec<String> {
        self.variables.clone()
    }

    /// Formats a developer-facing representation of this port metadata.
    fn __repr__(&self) -> String {
        format!(
            "ResultPortInfo(component={:?}, port={:?}, subport={:?}, node_kind={:?}, variables={:?})",
            self.component, self.port, self.subport, self.node_kind, self.variables
        )
    }
}

/// Read-only handle to a Zarr v3 simulation result store (`.hxr` folder or `.hxrc` file).
#[pyclass(module = "hrafnix", name = "SimulationResult")]
pub(super) struct PySimulationResult {
    /// Absolute filesystem path to the `.hxr` folder or `.hxrc` file.
    path: PathBuf,
    /// Backing Zarr v3 storage (filesystem directory or single-file ZIP archive).
    store: ReadableListableStorage,
    /// Model display name recorded in root attributes.
    display_name: String,
    /// Simulation start time in seconds.
    start_time: f64,
    /// Simulation stop time in seconds.
    stop_time: f64,
    /// Fixed simulation time step in seconds.
    time_step: f64,
    /// Total number of recorded time samples.
    total_samples: u64,
}

impl std::fmt::Debug for PySimulationResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PySimulationResult")
            .field("path", &self.path)
            .field("display_name", &self.display_name)
            .field("total_samples", &self.total_samples)
            .finish_non_exhaustive()
    }
}

impl PySimulationResult {
    /// Opens a Zarr result store directly under `<project_root>/results/simulation/<file_name>`.
    pub(super) fn open_in_project(project_root: &Path, file_name: &str) -> PyResult<Self> {
        validate_result_file_name(file_name)?;
        let zarr_path = project_root
            .join(RESULTS_DIR)
            .join(SIMULATION_RESULTS_DIR)
            .join(file_name);
        Self::open_path(zarr_path)
    }

    /// Opens a Zarr v3 result store from any `.hxr` folder or `.hxrc` file path.
    pub(super) fn open_path(zarr_path: PathBuf) -> PyResult<Self> {
        let zarr_path = if zarr_path.as_os_str().is_empty() {
            zarr_path
        } else {
            std::path::absolute(&zarr_path).map_err(|err| {
                PyOSError::new_err(format!(
                    "failed to resolve result path '{}': {err}",
                    zarr_path.display()
                ))
            })?
        };
        let store: ReadableListableStorage = if zarr_path.is_dir() {
            Arc::new(FilesystemStore::new(&zarr_path).map_err(|err| {
                PyOSError::new_err(format!(
                    "failed to open Zarr store '{}': {err}",
                    zarr_path.display()
                ))
            })?)
        } else if zarr_path.is_file() {
            Arc::new(ZipZarrStore::open(&zarr_path).map_err(|err| {
                PyOSError::new_err(format!(
                    "failed to open Zarr ZIP store '{}': {err}",
                    zarr_path.display()
                ))
            })?)
        } else {
            return Err(PyFileNotFoundError::new_err(format!(
                "simulation result not found: '{}'",
                zarr_path.display()
            )));
        };

        let root_group = Group::open(Arc::clone(&store), "/").map_err(|err| {
            PyValueError::new_err(format!(
                "invalid Zarr root group in '{}': {err}",
                zarr_path.display()
            ))
        })?;
        let attrs = root_group.attributes();

        let display_name = attrs
            .get("display_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let start_time = attrs
            .get("start_time")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let stop_time = attrs
            .get("stop_time")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let time_step = attrs
            .get("time_step")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let total_samples = attrs
            .get("total_samples")
            .and_then(Value::as_u64)
            .unwrap_or(0);

        Ok(Self {
            path: zarr_path,
            store,
            display_name,
            start_time,
            stop_time,
            time_step,
            total_samples,
        })
    }

    /// Reads a 1D `float64` Zarr array at `array_path`, optionally sliced to `[start..stop]`.
    fn read_series(
        &self,
        array_path: &str,
        start: Option<usize>,
        stop: Option<usize>,
    ) -> PyResult<Vec<f64>> {
        #[allow(clippy::wildcard_enum_match_arm)]
        let array = Array::open(Arc::clone(&self.store), array_path).map_err(|err| match err {
            ArrayCreateError::MissingMetadata => PyFileNotFoundError::new_err(format!(
                "Zarr array '{array_path}' not found in '{}': {err}",
                self.path.display()
            )),
            ArrayCreateError::StorageError(_) => PyOSError::new_err(format!(
                "failed to open Zarr array '{array_path}' in '{}': {err}",
                self.path.display()
            )),
            other => PyValueError::new_err(format!(
                "invalid Zarr array '{array_path}' in '{}': {other}",
                self.path.display()
            )),
        })?;

        let total = array.shape().first().copied().unwrap_or(0);
        let start_u64 = u64::try_from(start.unwrap_or(0)).unwrap_or(total);
        let stop_u64 = stop.map_or(total, |s| u64::try_from(s).unwrap_or(total));

        if start_u64 > stop_u64 || stop_u64 > total {
            return Err(PyValueError::new_err(format!(
                "slice [{start_u64}..{stop_u64}] out of bounds for array '{array_path}' of length {total}"
            )));
        }

        let count = stop_u64.saturating_sub(start_u64);
        if count == 0 {
            return Ok(Vec::new());
        }

        let subset = ArraySubset::new_with_start_shape(vec![start_u64], vec![count])
            .map_err(|err| PyValueError::new_err(format!("invalid array subset: {err}")))?;
        array.retrieve_array_subset(&subset).map_err(|err| {
            PyOSError::new_err(format!("failed to read Zarr array '{array_path}': {err}"))
        })
    }

    /// Reads every variable array directly under `group_path` (GIL-free helper for `read_port`).
    fn read_port_group(
        &self,
        group_path: &str,
        start: Option<usize>,
        stop: Option<usize>,
    ) -> PyResult<BTreeMap<String, Vec<f64>>> {
        Group::open(Arc::clone(&self.store), group_path).map_err(|err| match err {
            GroupCreateError::MissingMetadata => PyFileNotFoundError::new_err(format!(
                "port group '{group_path}' not found in '{}': {err}",
                self.path.display()
            )),
            GroupCreateError::StorageError(_) => PyOSError::new_err(format!(
                "failed to open port group '{group_path}' in '{}': {err}",
                self.path.display()
            )),
            other @ (GroupCreateError::NodePathError(_)
            | GroupCreateError::AdditionalFieldUnsupportedError(_)) => {
                PyValueError::new_err(format!(
                    "invalid port group '{group_path}' in '{}': {other}",
                    self.path.display()
                ))
            }
        })?;

        let prefix = StorePrefix::new(format!("{}/", group_path.trim_start_matches('/')))
            .map_err(|err| PyValueError::new_err(err.to_string()))?;
        let variables = child_array_names(self.store.as_ref(), &prefix)?;
        let mut data = BTreeMap::new();
        for var in variables {
            let array_path = format!("{group_path}/{var}");
            let values = self.read_series(&array_path, start, stop)?;
            data.insert(var, values);
        }
        Ok(data)
    }
}

#[pymethods]
impl PySimulationResult {
    /// Absolute filesystem path to the `.hxr` folder or `.hxrc` file.
    #[getter]
    fn path(&self) -> String {
        self.path.display().to_string()
    }

    /// Model display name recorded in the Zarr root metadata.
    #[getter]
    fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Simulation start time in seconds.
    #[getter]
    const fn start_time(&self) -> f64 {
        self.start_time
    }

    /// Simulation stop time in seconds.
    #[getter]
    const fn stop_time(&self) -> f64 {
        self.stop_time
    }

    /// Fixed simulation time step in seconds.
    #[getter]
    const fn time_step(&self) -> f64 {
        self.time_step
    }

    /// Total number of recorded time samples.
    #[getter]
    const fn total_samples(&self) -> u64 {
        self.total_samples
    }

    /// Project-relative path of the snapshotted root model, or `None` if no `/snapshot` group exists.
    #[getter]
    fn snapshot_model_path(&self) -> Option<String> {
        let group = Group::open(Arc::clone(&self.store), "/snapshot").ok()?;
        group
            .attributes()
            .get("model_path")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
    }

    /// Captured `hrafnix.toml` manifest contents, or `None` if no snapshot manifest was stored.
    #[getter]
    fn snapshot_manifest(&self) -> Option<String> {
        let group = Group::open(Arc::clone(&self.store), "/snapshot").ok()?;
        group
            .attributes()
            .get("manifest")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
    }

    /// Returns a dict mapping normalized project-relative paths to exact UTF-8 file contents
    /// captured in `/snapshot`, or an empty dict if no `/snapshot` group exists.
    fn snapshot_files(&self) -> BTreeMap<String, String> {
        let Ok(group) = Group::open(Arc::clone(&self.store), "/snapshot") else {
            return BTreeMap::new();
        };
        let Some(files) = group.attributes().get("files").and_then(Value::as_object) else {
            return BTreeMap::new();
        };
        files
            .iter()
            .filter_map(|(path, val)| val.as_str().map(|s| (path.clone(), s.to_owned())))
            .collect()
    }

    /// Reads the `/time` coordinate array (in seconds), optionally sliced to `[start:stop]`.
    #[pyo3(signature = (start=None, stop=None))]
    fn time(
        &self,
        py: Python<'_>,
        start: Option<usize>,
        stop: Option<usize>,
    ) -> PyResult<Vec<f64>> {
        py.detach(|| self.read_series("/time", start, stop))
    }

    /// Discovers all recorded component ports and their variable names under `/components/`.
    fn list_ports(&self, py: Python<'_>) -> PyResult<Vec<PyResultPortInfo>> {
        py.detach(|| {
            let components_prefix = StorePrefix::new("components/")
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            let mut ports = Vec::new();
            collect_ports(self.store.as_ref(), &components_prefix, &mut ports)?;
            Ok(ports)
        })
    }

    /// Reads one variable time series for `(component, port, variable)` (and optional `subport`).
    #[pyo3(signature = (component, port, variable, subport=None, start=None, stop=None))]
    #[allow(clippy::too_many_arguments)]
    fn read_variable(
        &self,
        py: Python<'_>,
        component: &str,
        port: &str,
        variable: &str,
        subport: Option<usize>,
        start: Option<usize>,
        stop: Option<usize>,
    ) -> PyResult<Vec<f64>> {
        let group_path = port_group_path(component, port, subport)?;
        validate_path_segment(variable, "variable")?;
        let array_path = format!("{group_path}/{variable}");
        py.detach(|| self.read_series(&array_path, start, stop))
    }

    /// Reads all variables recorded on `(component, port)` (and optional `subport`) as a dict.
    #[pyo3(signature = (component, port, subport=None, start=None, stop=None))]
    fn read_port(
        &self,
        py: Python<'_>,
        component: &str,
        port: &str,
        subport: Option<usize>,
        start: Option<usize>,
        stop: Option<usize>,
    ) -> PyResult<BTreeMap<String, Vec<f64>>> {
        let group_path = port_group_path(component, port, subport)?;
        py.detach(|| self.read_port_group(&group_path, start, stop))
    }

    /// Formats a developer-facing representation of this simulation result handle.
    fn __repr__(&self) -> String {
        format!(
            "SimulationResult(display_name={:?}, total_samples={}, path={:?})",
            self.display_name,
            self.total_samples,
            self.path.display().to_string()
        )
    }
}

/// Standalone helper function to open a `.hxr` folder or `.hxrc` single-file result
/// from any filesystem path without requiring a `Project`.
#[pyfunction]
pub(super) fn open_result(py: Python<'_>, path: &str) -> PyResult<PySimulationResult> {
    let path = PathBuf::from(path);
    py.detach(|| PySimulationResult::open_path(path))
}

/// Lists `.hxr` result folders and `.hxrc` single-file result containers directly under
/// `<project_root>/results/simulation/` in sorted order.
pub(super) fn list_result_files(project_root: &Path) -> PyResult<Vec<String>> {
    let results_dir = project_root.join(RESULTS_DIR).join(SIMULATION_RESULTS_DIR);
    if !results_dir.exists() {
        return Ok(Vec::new());
    }

    let entries = fs::read_dir(&results_dir).map_err(|err| {
        PyOSError::new_err(format!(
            "failed to read results directory '{}': {err}",
            results_dir.display()
        ))
    })?;

    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| PyOSError::new_err(err.to_string()))?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let is_hxr_dir = path.is_dir()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("hxr"));
        let is_hxrc_file = path.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("hxrc"));
        if is_hxr_dir || is_hxrc_file {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// Returns whether `path` has a `.hxr` or `.hxrc` result extension (case-insensitive).
fn has_result_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("hxr") || ext.eq_ignore_ascii_case("hxrc"))
}

/// Ensures `file_name` is a single `.hxr` / `.hxrc` name directly under `results/simulation/`.
fn validate_result_file_name(file_name: &str) -> PyResult<()> {
    if !has_result_extension(Path::new(file_name)) {
        return Err(PyValueError::new_err(format!(
            "result file name must end with .hxr or .hxrc, got '{file_name}'"
        )));
    }
    if file_name.is_empty() || file_name.contains('/') || file_name.contains('\\') {
        return Err(PyValueError::new_err(format!(
            "result file name must be a single name under results/simulation/, got '{file_name}'"
        )));
    }
    let mut components = Path::new(file_name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(PyValueError::new_err(format!(
            "result file name must be a single name under results/simulation/, got '{file_name}'"
        ))),
    }
}

/// Validates a single Zarr path segment (no empty string, `/`, `\`, `.`, or `..`).
fn validate_path_segment(segment: &str, label: &str) -> PyResult<()> {
    if segment.is_empty()
        || segment == "."
        || segment == ".."
        || segment.contains('/')
        || segment.contains('\\')
    {
        return Err(PyValueError::new_err(format!(
            "invalid {label} segment '{segment}'"
        )));
    }
    Ok(())
}

/// Builds a validated Zarr group path `/components/<component>/<port>` (plus `/<subport>`),
/// encoding component and port segments to match the writer's platform-safe layout.
fn port_group_path(component: &str, port: &str, subport: Option<usize>) -> PyResult<String> {
    if component.is_empty() {
        return Err(PyValueError::new_err("component path cannot be empty"));
    }
    let mut path = String::from("/components");
    for segment in component.split('/') {
        validate_path_segment(segment, "component")?;
        path.push('/');
        path.push_str(&encode_zarr_path_segment(segment));
    }
    validate_path_segment(port, "port")?;
    path.push('/');
    path.push_str(&encode_zarr_path_segment(port));
    if let Some(index) = subport {
        path.push('/');
        path.push_str(&index.to_string());
    }
    Ok(path)
}

/// Explicit stack action for iterative DFS in [`collect_ports`].
enum WalkAction {
    /// Inspect `prefix` (child segment `name`) and descend if it is not a port group.
    Enter {
        /// Encoded Zarr child segment name.
        name: String,
        /// Full Zarr store prefix for this child group.
        prefix: StorePrefix,
    },
    /// Pop the current segment after visiting all children of a non-port group.
    Leave,
}

/// Lists and lexicographically sorts direct child prefixes under `prefix`.
fn sorted_child_prefixes(
    store: &dyn zarrs::storage::ReadableListableStorageTraits,
    prefix: &StorePrefix,
) -> PyResult<Vec<(String, StorePrefix)>> {
    let listing = store
        .list_dir(prefix)
        .map_err(|err| PyOSError::new_err(err.to_string()))?;
    let mut children: Vec<(String, StorePrefix)> = listing
        .prefixes()
        .iter()
        .filter_map(|child_prefix| {
            let trimmed = child_prefix.as_str().trim_end_matches('/');
            let name = trimmed.rsplit('/').next()?;
            Some((name.to_owned(), child_prefix.clone()))
        })
        .collect();
    children.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(children)
}

/// Joins encoded path segments into a logical `/`-separated component path.
fn decode_component_path(segments: &[String]) -> String {
    segments
        .iter()
        .map(|segment| decode_zarr_path_segment(segment))
        .collect::<Vec<_>>()
        .join("/")
}

/// Iteratively walks `<store>/components/` to collect every recorded port group without
/// recursion, preventing stack exhaustion on deeply nested external archives.
fn collect_ports(
    store: &dyn zarrs::storage::ReadableListableStorageTraits,
    root_prefix: &StorePrefix,
    out: &mut Vec<PyResultPortInfo>,
) -> PyResult<()> {
    let mut segments: Vec<String> = Vec::new();
    let mut stack: Vec<WalkAction> = sorted_child_prefixes(store, root_prefix)?
        .into_iter()
        .rev()
        .map(|(name, prefix)| WalkAction::Enter { name, prefix })
        .collect();

    while let Some(action) = stack.pop() {
        let (name, child_prefix) = match action {
            WalkAction::Leave => {
                segments.pop();
                continue;
            }
            WalkAction::Enter { name, prefix } => (name, prefix),
        };

        if let Some(attrs) = read_zarr_group_attributes(store, &child_prefix)?
            && let Some(node_id_u64) = attrs.get("node_id").and_then(Value::as_u64)
        {
            let variables = child_array_names(store, &child_prefix)?;
            let node_id = usize::try_from(node_id_u64).unwrap_or(0);
            let node_kind = attrs
                .get("node_kind")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let port_type = attrs
                .get("port_type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let connected = attrs
                .get("connected")
                .and_then(Value::as_bool)
                .unwrap_or(false);

            // Multiport subport group: segments = [comp..., port], name = "<subport_index>"
            // Single port group: segments = [comp...], name = "<port>"
            let (component, port, subport) = if let Ok(subport_index) = name.parse::<usize>()
                && let Some((port_name, comp_parts)) = segments.split_last()
            {
                (
                    decode_component_path(comp_parts),
                    decode_zarr_path_segment(port_name).to_owned(),
                    Some(subport_index),
                )
            } else {
                (
                    decode_component_path(&segments),
                    decode_zarr_path_segment(&name).to_owned(),
                    None,
                )
            };

            out.push(PyResultPortInfo {
                component,
                port,
                subport,
                node_id,
                node_kind,
                port_type,
                connected,
                variables,
            });
            continue;
        }

        segments.push(name);
        stack.push(WalkAction::Leave);
        for (grandchild_name, grandchild_prefix) in sorted_child_prefixes(store, &child_prefix)?
            .into_iter()
            .rev()
        {
            stack.push(WalkAction::Enter {
                name: grandchild_name,
                prefix: grandchild_prefix,
            });
        }
    }

    Ok(())
}

/// Returns sorted child Zarr array names under `prefix` whose `zarr.json` has `node_type == "array"`.
fn child_array_names(
    store: &dyn zarrs::storage::ReadableListableStorageTraits,
    prefix: &StorePrefix,
) -> PyResult<Vec<String>> {
    let listing = store
        .list_dir(prefix)
        .map_err(|err| PyOSError::new_err(err.to_string()))?;
    let mut names = Vec::new();
    for child_prefix in listing.prefixes() {
        if is_zarr_array(store, child_prefix)?
            && let Some(name) = child_prefix
                .as_str()
                .trim_end_matches('/')
                .rsplit('/')
                .next()
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// Reads the `attributes` object from `<prefix>zarr.json` if it is a Zarr v3 group.
fn read_zarr_group_attributes(
    store: &dyn zarrs::storage::ReadableListableStorageTraits,
    prefix: &StorePrefix,
) -> PyResult<Option<Map<String, Value>>> {
    let key = StoreKey::new(format!("{}zarr.json", prefix.as_str()))
        .map_err(|err| PyValueError::new_err(err.to_string()))?;
    let Some(bytes) = store
        .get(&key)
        .map_err(|err| PyOSError::new_err(err.to_string()))?
    else {
        return Ok(None);
    };
    let json: Value =
        serde_json::from_slice(&bytes).map_err(|err| PyValueError::new_err(err.to_string()))?;
    if json.get("node_type").and_then(Value::as_str) != Some("group") {
        return Ok(None);
    }
    Ok(json.get("attributes").and_then(Value::as_object).cloned())
}

/// Returns whether `<prefix>zarr.json` describes a Zarr v3 array.
fn is_zarr_array(
    store: &dyn zarrs::storage::ReadableListableStorageTraits,
    prefix: &StorePrefix,
) -> PyResult<bool> {
    let key = StoreKey::new(format!("{}zarr.json", prefix.as_str()))
        .map_err(|err| PyValueError::new_err(err.to_string()))?;
    let Some(bytes) = store
        .get(&key)
        .map_err(|err| PyOSError::new_err(err.to_string()))?
    else {
        return Ok(false);
    };
    let json: Value =
        serde_json::from_slice(&bytes).map_err(|err| PyValueError::new_err(err.to_string()))?;
    Ok(json.get("node_type").and_then(Value::as_str) == Some("array"))
}
