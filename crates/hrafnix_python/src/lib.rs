//! Python bindings for the Hrafnix design API.

/// Component definition bindings.
mod component;
/// Declarative constraint bindings.
mod constraint;
/// Frozen and editable datastore object bindings.
mod datastore;
/// Foreground and background decoration bindings.
mod decoration;
/// Shared diagnostic and validation conversions.
mod diagnostics;
/// Shared component instance and connection conversions.
mod instance;
/// Model bindings.
mod model;
/// Project bindings.
mod project;
/// Document translation bindings.
mod translations;

use component::{ComponentSnapshot, GuiMetadata, InterfaceComponent, Port, PyComponent};
use constraint::Constraint;
use datastore::{PyGlobalSettings, PyParameterValues};
use decoration::{BackgroundDecoration, ForegroundDecoration};
use diagnostics::{Diagnostic, HrafnixError};
use instance::{BuiltinComponentInfo, ComponentInstance, Connection, list_builtin_components};
use model::{ModelSnapshot, PyModel};
use project::PyProject;
use pyo3::prelude::*;
use translations::Translations;

/// Formats an optional string like Python's `repr`, printing `None` instead of `Some(...)`.
fn repr_option(value: Option<&str>) -> String {
    value.map_or_else(|| "None".to_owned(), |value| format!("{value:?}"))
}

/// Author Hrafnix projects, models, and components from Python.
#[pymodule]
#[pyo3(name = "_internal")]
fn native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyProject>()?;
    module.add_class::<PyModel>()?;
    module.add_class::<ModelSnapshot>()?;
    module.add_class::<PyComponent>()?;
    module.add_class::<ComponentSnapshot>()?;
    module.add_class::<BuiltinComponentInfo>()?;
    module.add_class::<ComponentInstance>()?;
    module.add_class::<Connection>()?;
    module.add_class::<Port>()?;
    module.add_class::<InterfaceComponent>()?;
    module.add_class::<GuiMetadata>()?;
    module.add_class::<Constraint>()?;
    module.add_class::<Translations>()?;
    module.add_class::<ForegroundDecoration>()?;
    module.add_class::<BackgroundDecoration>()?;
    module.add_class::<PyGlobalSettings>()?;
    module.add_class::<PyParameterValues>()?;
    module.add_class::<Diagnostic>()?;
    module.add_function(wrap_pyfunction!(list_builtin_components, module)?)?;
    module.add("HrafnixError", module.py().get_type::<HrafnixError>())?;
    Ok(())
}
