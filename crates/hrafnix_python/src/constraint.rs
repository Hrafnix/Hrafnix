use hrafnix_datastore::definition::{
    ConstraintDefinition, ConstraintObjectDefinition, ConstraintObjectDefinitionBuilder,
};
use pyo3::prelude::*;

/// A declarative boolean constraint evaluated against document parameters and variables.
#[pyclass(
    module = "hrafnix",
    name = "Constraint",
    get_all,
    set_all,
    eq,
    from_py_object
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyConstraint {
    /// Boolean expression string.
    expression: String,
    /// Diagnostic message reported when the constraint evaluates to false.
    message: String,
}

#[pymethods]
impl PyConstraint {
    /// Creates a new declarative constraint.
    #[new]
    const fn new(expression: String, message: String) -> Self {
        Self {
            expression,
            message,
        }
    }

    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Constraint(expression={:?}, message={:?})",
            self.expression, self.message
        )
    }
}

impl PyConstraint {
    /// Converts a datastore constraint definition into its Python representation.
    pub(super) fn from_domain(constraint: &ConstraintDefinition) -> Self {
        Self {
            expression: constraint.expression().to_string(),
            message: constraint.message().to_string(),
        }
    }

    /// Builds an ordered datastore constraint definition from Python constraints.
    pub(super) fn to_definition(constraints: Vec<Self>) -> ConstraintObjectDefinition {
        let mut builder = ConstraintObjectDefinitionBuilder::new();
        for constraint in constraints {
            builder.push(ConstraintDefinition::new(
                constraint.expression,
                constraint.message,
            ));
        }
        builder.finish()
    }
}
