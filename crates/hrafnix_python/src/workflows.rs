//! Project-level simulation and baseline test workflow bindings.

use super::diagnostics::PyDiagnostic;
use super::repr_option;
use camino::Utf8PathBuf;
use hrafnix::simulate::{SimulateArgs, SimulatedModelRun, simulate_project};
use hrafnix::test::{SignalTestResult, TestArgs, TestCaseRunResult, test_project};
use hrafnix_files::data::test::MetricThresholds;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringTranslationMap;
use hrafnix_simulation::SignalMetrics;
use pyo3::prelude::*;

/// Result of a single simulated model file.
#[pyclass(module = "hrafnix", name = "SimulatedModelRun", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PySimulatedModelRun {
    /// Model filename under `models/`.
    model_file: String,
    /// Filesystem path where the `.hxr` folder or `.hxrc` archive was written.
    output_path: String,
    /// Total number of time steps executed.
    steps_completed: usize,
    /// Final simulation time reached in seconds.
    final_time: f64,
}

impl From<SimulatedModelRun> for PySimulatedModelRun {
    fn from(run: SimulatedModelRun) -> Self {
        Self {
            model_file: run.model_file,
            output_path: run.output_path.to_string_lossy().into_owned(),
            steps_completed: run.summary.steps_completed(),
            final_time: run.summary.final_time(),
        }
    }
}

#[pymethods]
impl PySimulatedModelRun {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        format!(
            "SimulatedModelRun(model_file={:?}, output_path={:?}, steps_completed={}, final_time={:?})",
            self.model_file, self.output_path, self.steps_completed, self.final_time
        )
    }
}

/// Summary report returned by `Project.simulate()` / `Project.simulate_async()`.
#[pyclass(module = "hrafnix", name = "SimulateReport", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PySimulateReport {
    /// Completed model simulation run, or `None` if loading or simulation failed.
    run: Option<PySimulatedModelRun>,
    /// Diagnostics collected during project loading and simulation.
    diagnostics: Vec<PyDiagnostic>,
    /// Whether the simulation completed with no error diagnostics.
    succeeded: bool,
}

/// Formats a Rust `bool` as Python's `True` or `False`.
const fn repr_bool(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// Formats an optional `f64` like Python's `repr`, printing `None` instead of `Some(...)`.
fn repr_option_f64(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), |value| format!("{value:?}"))
}

#[pymethods]
impl PySimulateReport {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        let run = self
            .run
            .as_ref()
            .map_or_else(|| "None".to_owned(), PySimulatedModelRun::__repr__);
        format!(
            "SimulateReport(succeeded={}, run={run}, diagnostics={})",
            repr_bool(self.succeeded),
            self.diagnostics.len()
        )
    }
}

/// Waveform similarity metrics comparing an actual signal against its baseline.
#[pyclass(module = "hrafnix", name = "SignalMetrics", frozen, get_all, eq)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PySignalMetrics {
    /// Explained Variance Score (`<= 1.0`, `1.0` is ideal).
    evs: f64,
    /// Coefficient of Determination R² (`<= 1.0`, `1.0` is ideal).
    r2: f64,
    /// Symmetric Mean Absolute Percentage Error on `[0.0, 100.0]` (`0.0` is ideal, in percent).
    smape: f64,
}

impl From<SignalMetrics> for PySignalMetrics {
    fn from(metrics: SignalMetrics) -> Self {
        Self {
            evs: metrics.evs,
            r2: metrics.r2,
            smape: metrics.smape,
        }
    }
}

#[pymethods]
impl PySignalMetrics {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        format!(
            "SignalMetrics(evs={:?}, r2={:?}, smape={:?})",
            self.evs, self.r2, self.smape
        )
    }
}

/// Resolved metric thresholds enforced for one signal during baseline testing.
#[pyclass(module = "hrafnix", name = "MetricThresholds", frozen, get_all, eq)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PyMetricThresholds {
    /// Minimum allowed Explained Variance Score, if configured.
    min_evs: Option<f64>,
    /// Minimum allowed R² score, if configured.
    min_r2: Option<f64>,
    /// Maximum allowed sMAPE (in percent), if configured.
    max_smape: Option<f64>,
}

impl From<MetricThresholds> for PyMetricThresholds {
    fn from(thresholds: MetricThresholds) -> Self {
        Self {
            min_evs: thresholds.min_evs(),
            min_r2: thresholds.min_r2(),
            max_smape: thresholds.max_smape(),
        }
    }
}

#[pymethods]
impl PyMetricThresholds {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        format!(
            "MetricThresholds(min_evs={}, min_r2={}, max_smape={})",
            repr_option_f64(self.min_evs),
            repr_option_f64(self.min_r2),
            repr_option_f64(self.max_smape)
        )
    }
}

/// Baseline comparison result for one recorded signal.
#[pyclass(module = "hrafnix", name = "SignalTestResult", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PySignalTestResult {
    /// Signal path relative to `/components/`.
    signal: String,
    /// Computed waveform similarity metrics.
    metrics: PySignalMetrics,
    /// Resolved thresholds enforced for this signal.
    thresholds: PyMetricThresholds,
    /// Whether all configured thresholds passed.
    passed: bool,
}

impl From<SignalTestResult> for PySignalTestResult {
    fn from(result: SignalTestResult) -> Self {
        Self {
            signal: result.signal,
            metrics: result.metrics.into(),
            thresholds: result.thresholds.into(),
            passed: result.passed,
        }
    }
}

#[pymethods]
impl PySignalTestResult {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        format!(
            "SignalTestResult(signal={:?}, passed={}, metrics={})",
            self.signal,
            repr_bool(self.passed),
            self.metrics.__repr__()
        )
    }
}

/// Result of running one project test case (or implicit default case).
#[pyclass(module = "hrafnix", name = "TestCaseRunResult", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PyTestCaseRunResult {
    /// Test filename under `tests/`.
    test_file: String,
    /// Case name, or `None` for an implicit single-case test file.
    case_name: Option<String>,
    /// Filesystem path to the baseline `.hxrc` archive.
    baseline_path: String,
    /// Kept simulated result path under `results/test/`, if retained.
    result_path: Option<String>,
    /// True when `update=True` wrote or refreshed the baseline archive.
    updated: bool,
    /// True when the test case passed (or baseline update succeeded).
    passed: bool,
    /// Per-signal comparison results (empty when `update=True`).
    signal_results: Vec<PySignalTestResult>,
}

impl From<TestCaseRunResult> for PyTestCaseRunResult {
    fn from(result: TestCaseRunResult) -> Self {
        Self {
            test_file: result.test_file,
            case_name: result.case_name,
            baseline_path: result.baseline_path.into_string(),
            result_path: result
                .result_path
                .map(|path| path.to_string_lossy().into_owned()),
            updated: result.updated,
            passed: result.passed,
            signal_results: result
                .signal_results
                .into_iter()
                .map(PySignalTestResult::from)
                .collect(),
        }
    }
}

#[pymethods]
impl PyTestCaseRunResult {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        format!(
            "TestCaseRunResult(test_file={:?}, case_name={}, passed={}, updated={})",
            self.test_file,
            repr_option(self.case_name.as_deref()),
            repr_bool(self.passed),
            repr_bool(self.updated)
        )
    }
}

/// Summary report returned by `Project.test()` / `Project.test_async()`.
#[pyclass(module = "hrafnix", name = "TestReport", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PyTestReport {
    /// Completed test case results.
    results: Vec<PyTestCaseRunResult>,
    /// Diagnostics collected during project test validation and execution.
    diagnostics: Vec<PyDiagnostic>,
    /// Whether all test cases passed with no error diagnostics.
    passed: bool,
}

#[pymethods]
impl PyTestReport {
    /// Returns a concise developer-facing representation.
    fn __repr__(&self) -> String {
        format!(
            "TestReport(passed={}, results={}, diagnostics={})",
            repr_bool(self.passed),
            self.results.len(),
            self.diagnostics.len()
        )
    }
}

/// Renders every diagnostic in `collector` using `translations`.
fn render_diagnostics(
    collector: &MessageCollector,
    translations: &SharedStringTranslationMap,
) -> Vec<PyDiagnostic> {
    collector
        .iter()
        .map(|message| PyDiagnostic::render(message, translations))
        .collect()
}

/// Runs `hrafnix::simulate::simulate_project` with the Python GIL released.
pub(super) fn run_simulate(
    py: Python<'_>,
    root: Utf8PathBuf,
    translations: &SharedStringTranslationMap,
    model: String,
    threads: usize,
    single_file: bool,
) -> PySimulateReport {
    let args = SimulateArgs {
        path: Some(root.as_std_path().to_path_buf()),
        model,
        threads,
        single_file,
        print_result_path: false,
    };
    let (run, collector) = py.detach(move || simulate_project(&root, &args));
    let succeeded = !collector.has_errors() && run.is_some();
    let diagnostics = render_diagnostics(&collector, translations);
    let run = run.map(PySimulatedModelRun::from);
    PySimulateReport {
        run,
        diagnostics,
        succeeded,
    }
}

/// Runs `hrafnix::test::test_project` with the Python GIL released.
#[allow(clippy::too_many_arguments, reason = "Mirrors hrafnix test CLI flags")]
pub(super) fn run_test(
    py: Python<'_>,
    root: Utf8PathBuf,
    translations: &SharedStringTranslationMap,
    test: Option<String>,
    case: Option<String>,
    threads: usize,
    update: bool,
    keep_results: bool,
) -> PyTestReport {
    let args = TestArgs {
        path: Some(root.as_std_path().to_path_buf()),
        test,
        case,
        threads,
        update,
        keep_results,
    };
    let (results, collector) = py.detach(move || test_project(&root, &args));
    let passed = !collector.has_errors() && results.iter().all(|result| result.passed);
    let diagnostics = render_diagnostics(&collector, translations);
    let results = results.into_iter().map(PyTestCaseRunResult::from).collect();
    PyTestReport {
        results,
        diagnostics,
        passed,
    }
}
