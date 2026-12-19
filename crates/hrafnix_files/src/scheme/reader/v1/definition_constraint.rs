use crate::common::deserialize::deserialize_objects;
use hrafnix_datastore::definition::{ConstraintDefinition, ConstraintObjectDefinition};
use hrafnix_message::message::Message;
use serde::{Deserialize, Deserializer};

/// One version-1 declarative boolean constraint entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstraintItemReaderV1 {
    /// Boolean expression evaluated against parameters and variables.
    expression: String,
    /// Author-written text reported when the constraint fails.
    message: String,
}

/// An ordered array of declarative boolean constraints.
#[derive(Debug)]
pub(crate) struct ConstraintDefinitionReaderV1 {
    /// Constraints in file order.
    items: Vec<ConstraintItemReaderV1>,
}

impl<'de> Deserialize<'de> for ConstraintDefinitionReaderV1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let items = deserialize_objects::<ConstraintItemReaderV1, D>(deserializer)?;
        Ok(Self { items })
    }
}

impl TryFrom<ConstraintDefinitionReaderV1> for ConstraintObjectDefinition {
    type Error = Message;

    /// Blank expressions and messages are kept so they can be fixed after loading;
    /// write validation rejects them.
    fn try_from(constraints: ConstraintDefinitionReaderV1) -> Result<Self, Self::Error> {
        let mut builder = Self::builder();
        for item in constraints.items {
            builder.push(ConstraintDefinition::new(item.expression, item.message));
        }
        Ok(builder.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::ConstraintDefinitionReaderV1;
    use hrafnix_datastore::definition::ConstraintObjectDefinition;
    use serde_json::json;

    #[test]
    fn preserves_constraint_fields_and_order() {
        let reader = serde_json::from_value::<ConstraintDefinitionReaderV1>(json!([
            {"expression": "p_a <= p_b", "message": "a_exceeds_b"},
            {"expression": "abs(p_c) > 0.0", "message": "c_is_zero"}
        ]))
        .unwrap();
        let constraints = ConstraintObjectDefinition::try_from(reader).unwrap();
        assert_eq!(constraints.count(), 2);
        assert_eq!(constraints.as_slice()[0].expression(), "p_a <= p_b");
        assert_eq!(constraints.as_slice()[0].message(), "a_exceeds_b");
        assert_eq!(constraints.as_slice()[1].expression(), "abs(p_c) > 0.0");
        assert_eq!(constraints.as_slice()[1].message(), "c_is_zero");
    }

    #[test]
    fn keeps_blank_expression_and_message() {
        let reader = serde_json::from_value::<ConstraintDefinitionReaderV1>(json!([
            {"expression": "   ", "message": ""}
        ]))
        .unwrap();
        let constraints = ConstraintObjectDefinition::try_from(reader).unwrap();
        assert_eq!(constraints.as_slice()[0].expression(), "   ");
        assert_eq!(constraints.as_slice()[0].message(), "");
    }
}
