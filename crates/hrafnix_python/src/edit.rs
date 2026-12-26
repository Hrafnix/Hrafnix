use super::component::{PyGuiMetadata, PyInterfaceComponent, PyPort};
use super::constraint::PyConstraint;
use super::datastore::{PyGlobalSettings, PyParameterValues};
use super::decoration::{PyBackgroundDecoration, PyForegroundDecoration};
use super::diagnostics::message_error;
use super::instance::{PyComponentInstance, PyConnection};
use super::translations::PyTranslations;
use hrafnix_design::component::Component;
use hrafnix_design::edit::{DocumentEdit, Edit};
use hrafnix_message::message::Message;
use hrafnix_shareable_string::SharedStringTranslationMap;
use pyo3::IntoPyObjectExt;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;

/// Editable Python values supported by the context managers.
#[derive(FromPyObject)]
pub(super) enum EditValue<'py> {
    /// A placed component and its editable parameters.
    Instance(PyRef<'py, PyComponentInstance>),
    /// A wire whose endpoint identity is updated after a successful submission.
    Connection(Bound<'py, PyConnection>),
    /// The editable translation table.
    Translations(PyRef<'py, PyTranslations>),
    /// A foreground text or image decoration.
    Foreground(PyRef<'py, PyForegroundDecoration>),
    /// A background frame decoration.
    Background(PyRef<'py, PyBackgroundDecoration>),
    /// Component drawing dimensions and icon.
    Gui(PyRef<'py, PyGuiMetadata>),
    /// An exposed port.
    Port(PyRef<'py, PyPort>),
    /// An interface node bound to an exposed port.
    Interface(PyRef<'py, PyInterfaceComponent>),
    /// A list of cloned constraint values (tried last because `Vec` accepts any empty iterable).
    Constraints(Vec<PyConstraint>),
}

/// Editable Python values that `_copy_edit_value` can detach from their source.
#[derive(FromPyObject)]
pub(super) enum CopyValue<'py> {
    /// A single declarative constraint.
    Constraint(PyConstraint),
    /// Editable component instance parameters.
    Parameters(PyRef<'py, PyParameterValues>),
    /// Editable model global settings.
    GlobalSettings(PyRef<'py, PyGlobalSettings>),
    /// A value accepted by the edit context managers (tried after concrete datastore types
    /// because `EditValue::Constraints(Vec<_>)` accepts any empty iterable).
    Edit(EditValue<'py>),
}

/// Returns an independent copy of an editable value, sharing no state with the original.
#[pyfunction]
#[pyo3(name = "_copy_edit_value")]
pub(super) fn copy_edit_value(value: CopyValue<'_>, py: Python<'_>) -> PyResult<Py<PyAny>> {
    let value = match value {
        CopyValue::Edit(value) => value,
        CopyValue::Constraint(value) => return value.into_py_any(py),
        CopyValue::Parameters(value) => return value.detached().into_py_any(py),
        CopyValue::GlobalSettings(value) => return value.detached().into_py_any(py),
    };
    match value {
        EditValue::Instance(value) => {
            PyComponentInstance::from_domain(&value.to_domain()).into_py_any(py)
        }
        EditValue::Connection(value) => value.try_borrow()?.clone().into_py_any(py),
        EditValue::Constraints(value) => value.into_py_any(py),
        EditValue::Translations(value) => value.clone().into_py_any(py),
        EditValue::Foreground(value) => value.clone().into_py_any(py),
        EditValue::Background(value) => value.clone().into_py_any(py),
        EditValue::Gui(value) => value.clone().into_py_any(py),
        EditValue::Port(value) => value.clone().into_py_any(py),
        EditValue::Interface(value) => value.clone().into_py_any(py),
    }
}

/// Converts and commits the two copies without modifying the working copy on failure.
pub(super) fn commit(
    baseline: EditValue<'_>,
    proposed: EditValue<'_>,
    component: Option<&Component>,
    translations: &SharedStringTranslationMap,
    submit: impl FnOnce(DocumentEdit) -> Result<(), Message>,
) -> PyResult<()> {
    let error = |error: Message| message_error(&error, translations);
    let edit = match (baseline, proposed) {
        (EditValue::Instance(base), EditValue::Instance(new)) => {
            DocumentEdit::Instance(Box::new(Edit {
                baseline: base.to_domain(),
                proposed: new.to_domain(),
            }))
        }
        (EditValue::Connection(base), EditValue::Connection(new)) => {
            let base = base.try_borrow()?;
            let mut new = new.try_borrow_mut()?;
            submit(DocumentEdit::Connection(Edit {
                baseline: base.to_domain(translations)?,
                proposed: new.to_domain(translations)?,
            }))
            .map_err(error)?;
            new.mark_committed();
            return Ok(());
        }
        (EditValue::Constraints(base), EditValue::Constraints(new)) => {
            DocumentEdit::Constraints(Edit {
                baseline: PyConstraint::to_definition(base),
                proposed: PyConstraint::to_definition(new),
            })
        }
        (EditValue::Translations(base), EditValue::Translations(new)) => {
            DocumentEdit::Translations(Edit {
                baseline: base.to_domain(),
                proposed: new.to_domain(),
            })
        }
        (EditValue::Foreground(base), EditValue::Foreground(new)) => {
            DocumentEdit::ForegroundDecoration(Edit {
                baseline: base.to_domain()?,
                proposed: new.to_domain()?,
            })
        }
        (EditValue::Background(base), EditValue::Background(new)) => {
            DocumentEdit::BackgroundDecoration(Edit {
                baseline: base.to_domain()?,
                proposed: new.to_domain()?,
            })
        }
        (EditValue::Gui(base), EditValue::Gui(new)) => {
            return require_component(component)?
                .commit_gui_edit(&Edit {
                    baseline: base.to_domain(),
                    proposed: new.to_domain(),
                })
                .map_err(error);
        }
        (EditValue::Port(base), EditValue::Port(new)) => {
            return require_component(component)?
                .commit_port_edit(&Edit {
                    baseline: base.to_domain(translations)?,
                    proposed: new.to_domain(translations)?,
                })
                .map_err(error);
        }
        (EditValue::Interface(base), EditValue::Interface(new)) => {
            return require_component(component)?
                .commit_interface_edit(Edit {
                    baseline: base.to_domain(translations)?,
                    proposed: new.to_domain(translations)?,
                })
                .map_err(error);
        }
        _ => return Err(PyTypeError::new_err("edit values must have the same type")),
    };
    submit(edit).map_err(error)
}

/// Resolves the component handle required by definition-only edits.
fn require_component(component: Option<&Component>) -> PyResult<&Component> {
    component.ok_or_else(|| PyTypeError::new_err("edit requires a component document"))
}
