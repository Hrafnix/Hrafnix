use hrafnix_datastore::definition::ConstraintObjectDefinition;
use serde::Serialize;

/// One declarative constraint with its boolean expression and diagnostic message.
#[derive(Debug, Serialize)]
struct ConstraintItemWriter {
    /// Boolean expression evaluated against parameters and variables.
    expression: String,
    /// Author-written text (documents) or translation key (built-in instances) reported on failure.
    message: String,
}

/// Current JSON array representation of declarative constraint definitions.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub(crate) struct ConstraintDefinitionWriter {
    /// Constraints in datastore declaration order, including an explicit empty array.
    items: Vec<ConstraintItemWriter>,
}

impl From<&ConstraintObjectDefinition> for ConstraintDefinitionWriter {
    fn from(constraints: &ConstraintObjectDefinition) -> Self {
        Self {
            items: constraints
                .iter()
                .map(|constraint| ConstraintItemWriter {
                    expression: constraint.expression().to_string(),
                    message: constraint.message().to_string(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ConstraintDefinitionWriter;
    use hrafnix_datastore::definition::{ConstraintDefinition, ConstraintObjectDefinition};
    use serde_json::json;

    #[test]
    fn writes_constraints_in_declaration_order() {
        let constraints = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("p_a <= p_b", "a_exceeds_b"))
            .with(ConstraintDefinition::new("abs(p_c) > 0.0", "c_is_zero"))
            .finish();
        assert_eq!(
            serde_json::to_value(ConstraintDefinitionWriter::from(&constraints)).unwrap(),
            json!([
                {"expression": "p_a <= p_b", "message": "a_exceeds_b"},
                {"expression": "abs(p_c) > 0.0", "message": "c_is_zero"}
            ]),
        );
        assert_eq!(
            serde_json::to_value(ConstraintDefinitionWriter::from(
                &ConstraintObjectDefinition::builder().finish()
            ))
            .unwrap(),
            json!([]),
        );
    }
}
