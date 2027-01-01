//! Python bindings for the Hrafnix design API.

/// Built-in component registry discovery and search bindings.
mod builtins;
/// Component definition bindings.
mod component;
/// Declarative constraint bindings.
mod constraint;
/// Frozen and editable datastore object bindings.
mod datastore;
/// Foreground and background decoration bindings.
mod decoration;
/// JSON-compatible snapshot dictionary renderers.
mod describe;
/// Shared diagnostic and validation conversions.
mod diagnostics;
/// Shared context-manager edit conversions.
mod edit;
/// Shared component instance and connection conversions.
mod instance;
/// Model bindings.
mod model;
/// Native datastore parameter-definition bindings.
mod parameter_definition;
/// Project bindings.
mod project;
/// Simulation Zarr results reader bindings.
mod results;
/// Structured datastore value bindings.
mod structured;
/// Document translation bindings.
mod translations;
/// Project simulation and baseline test workflow bindings.
mod workflows;

use builtins::PyBuiltinComponentInfo;
use component::{PyComponent, PyComponentSnapshot, PyGuiMetadata, PyInterfaceComponent, PyPort};
use constraint::PyConstraint;
use datastore::{PyGlobalSettings, PyParameterValues};
use decoration::{PyBackgroundDecoration, PyForegroundDecoration};
use diagnostics::PyDiagnostic;
use instance::{PyComponentInstance, PyConnection};
use model::{PyModel, PyModelSnapshot};
use parameter_definition::{PyParameterDefinition, PyVariableDefinition};
use project::PyProject;
use pyo3::prelude::*;
use results::{PyResultPortInfo, PySimulationResult, open_result};
use structured::{PyMapValues, PyTableValues};
use translations::PyTranslations;
use workflows::{
    PyMetricThresholds, PySignalMetrics, PySignalTestResult, PySimulateReport, PySimulatedModelRun,
    PyTestCaseRunResult, PyTestReport,
};

/// Formats an optional string like Python's `repr`, printing `None` instead of `Some(...)`.
fn repr_option(value: Option<&str>) -> String {
    value.map_or_else(|| "None".to_owned(), |value| format!("{value:?}"))
}

/// Author Hrafnix projects, models, and components from Python.
#[pymodule]
#[pyo3(name = "_internal")]
fn native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyParameterDefinition>()?;
    module.add_class::<PyVariableDefinition>()?;
    module.add_class::<PyMapValues>()?;
    module.add_class::<PyTableValues>()?;
    module.add_class::<PyProject>()?;
    module.add_class::<PyModel>()?;
    module.add_class::<PyModelSnapshot>()?;
    module.add_class::<PyComponent>()?;
    module.add_class::<PyComponentSnapshot>()?;
    module.add_class::<PyBuiltinComponentInfo>()?;
    module.add_class::<PyComponentInstance>()?;
    module.add_class::<PyConnection>()?;
    module.add_class::<PyPort>()?;
    module.add_class::<PyInterfaceComponent>()?;
    module.add_class::<PyGuiMetadata>()?;
    module.add_class::<PyConstraint>()?;
    module.add_class::<PyTranslations>()?;
    module.add_class::<PyForegroundDecoration>()?;
    module.add_class::<PyBackgroundDecoration>()?;
    module.add_class::<PyGlobalSettings>()?;
    module.add_class::<PyParameterValues>()?;
    module.add_class::<PyDiagnostic>()?;
    module.add_class::<PyResultPortInfo>()?;
    module.add_class::<PySimulationResult>()?;
    module.add_class::<PySimulatedModelRun>()?;
    module.add_class::<PySimulateReport>()?;
    module.add_class::<PySignalMetrics>()?;
    module.add_class::<PyMetricThresholds>()?;
    module.add_class::<PySignalTestResult>()?;
    module.add_class::<PyTestCaseRunResult>()?;
    module.add_class::<PyTestReport>()?;
    module.add_function(wrap_pyfunction!(edit::copy_edit_value, module)?)?;
    module.add_function(wrap_pyfunction!(open_result, module)?)?;
    Ok(())
}
