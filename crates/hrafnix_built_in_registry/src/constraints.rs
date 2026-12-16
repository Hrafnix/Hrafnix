use hrafnix_expression_engine::prelude::{
    ComputedItem, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_message::message::{Message, MessageCategory};
use hrafnix_message::message_collector::MessageCollector;

/// Extracts a finite numeric value from an evaluated float or float-with-unit parameter.
const fn numeric_value(item: Option<&ComputedItem>) -> Option<f64> {
    match item {
        Some(ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, .. }) => {
            Some(*value)
        }
        _ => None,
    }
}

/// Validates that `lower_key` does not exceed `upper_key`, reporting `message_key` otherwise.
fn check_bound_order(
    parameters: &ParameterObjectComputedData,
    lower_key: &str,
    upper_key: &str,
    message_key: &'static str,
) -> Result<(), MessageCollector> {
    if let (Some(lower), Some(upper)) = (
        numeric_value(parameters.get(lower_key)),
        numeric_value(parameters.get(upper_key)),
    ) && lower > upper
    {
        return Err(Message::error(MessageCategory::Component, message_key).into());
    }
    Ok(())
}

/// Validates `p_minimum_angle <= p_maximum_angle`.
pub(crate) fn check_min_max_angle(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_minimum_angle",
        "p_maximum_angle",
        "built_in_registry_minimum_angle_exceeds_maximum_angle",
    )
}

/// Validates `p_minimum_position <= p_maximum_position`.
pub(crate) fn check_min_max_position(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_minimum_position",
        "p_maximum_position",
        "built_in_registry_minimum_position_exceeds_maximum_position",
    )
}

/// Rejects a zero lead while allowing either screw handedness.
pub(crate) fn check_ball_screw_lead(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    if numeric_value(parameters.get("p_screw_lead")) == Some(0.0) {
        return Err(Message::error(
            MessageCategory::Component,
            "built_in_registry_ball_screw_zero_lead",
        )
        .into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::BuiltInComponentDefinition;
    use crate::components::mechanical;
    use hrafnix_datastore::editable::ItemEditable;
    use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
    use hrafnix_expression_engine::prelude::{
        ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
    };

    #[test]
    fn ball_screw_accepts_signed_nonzero_lead_but_rejects_zero() {
        let definition = &mechanical::ball_screw_v1::DEFINITION;
        assert!(evaluate(definition, &[("p_screw_lead", "-1.0")]).is_ok());
        let errors = evaluate(definition, &[("p_screw_lead", "0.0")]).unwrap_err();
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "built_in_registry_ball_screw_zero_lead"
        );
        for key in ["p_screw_efficiency", "p_reverse_efficiency"] {
            let mut parameters =
                ParameterObjectFrozen::new(definition.parameters().into_definition()).thaw();
            set_numeric_override(&mut parameters, key, "0.0");
            let result = ExpressionEngine::new()
                .evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
            assert!(result.is_err(), "{key} must reject zero");
        }
    }

    fn set_numeric_override(
        parameters: &mut hrafnix_datastore::editable::ParameterObjectEditable,
        key: &str,
        expression: &str,
    ) {
        parameters
            .edit_item(key, |item| {
                if let ItemEditable::Number(number) = item {
                    number.set(expression);
                } else if let ItemEditable::NumberWithUnits(quantity) = item {
                    quantity.set(expression);
                } else {
                    panic!("unexpected editable item kind for {key}: {item:?}");
                }
                Ok(())
            })
            .unwrap();
    }

    fn evaluate(
        definition: &BuiltInComponentDefinition,
        overrides: &[(&str, &str)],
    ) -> Result<(), hrafnix_message::message_collector::MessageCollector> {
        let engine = ExpressionEngine::new();
        let mut parameters =
            ParameterObjectFrozen::new(definition.parameters().into_definition()).thaw();
        for &(key, expression) in overrides {
            set_numeric_override(&mut parameters, key, expression);
        }
        let variables = VariableObjectFrozen::new(definition.variables().into_definition());
        let computed_parameters = engine
            .evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()))
            .unwrap();
        let computed_variables = engine
            .evaluate_variables(
                &computed_parameters,
                &VariableObjectInputData::new(&variables),
            )
            .unwrap();
        definition.check_constraints(&computed_parameters, &computed_variables)
    }

    #[test]
    fn paired_bound_constraints_accept_ordered_and_reject_inverted_bounds() {
        for (definition, lower_key, upper_key, message_key) in [
            (
                &mechanical::rotational_inertia_v1::DEFINITION,
                "p_minimum_angle",
                "p_maximum_angle",
                "built_in_registry_minimum_angle_exceeds_maximum_angle",
            ),
            (
                &mechanical::rotational_inertia_multi_port_v1::DEFINITION,
                "p_minimum_angle",
                "p_maximum_angle",
                "built_in_registry_minimum_angle_exceeds_maximum_angle",
            ),
            (
                &mechanical::rotational_inertia_with_coulomb_friction_v1::DEFINITION,
                "p_minimum_angle",
                "p_maximum_angle",
                "built_in_registry_minimum_angle_exceeds_maximum_angle",
            ),
            (
                &mechanical::mass_multi_port_v1::DEFINITION,
                "p_minimum_position",
                "p_maximum_position",
                "built_in_registry_minimum_position_exceeds_maximum_position",
            ),
            (
                &mechanical::mass_with_coulomb_friction_v1::DEFINITION,
                "p_minimum_position",
                "p_maximum_position",
                "built_in_registry_minimum_position_exceeds_maximum_position",
            ),
        ] {
            assert!(evaluate(definition, &[]).is_ok());
            assert!(evaluate(definition, &[(lower_key, "2.0"), (upper_key, "2.0")]).is_ok());

            let errors = evaluate(definition, &[(lower_key, "5.0"), (upper_key, "1.0")])
                .expect_err("inverted bounds must fail constraint validation");
            assert_eq!(errors.len(), 1);
            let error = errors.first().unwrap();
            assert_eq!(error.translate_data().message_key(), message_key);
        }
    }
}
