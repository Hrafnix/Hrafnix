use hrafnix_expression_engine::prelude::{
    ComputedItem, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use std::collections::HashSet;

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
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            message_key,
        )
        .build()
        .into());
    }
    Ok(())
}

/// Validates `p_lower_limit <= p_upper_limit`.
pub(crate) fn check_lower_upper_limits(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_lower_limit",
        "p_upper_limit",
        "built_in_registry_lower_limit_exceeds_upper_limit",
    )
}

/// Validates `p_minimum_output <= p_maximum_output`.
pub(crate) fn check_min_max_output(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_minimum_output",
        "p_maximum_output",
        "built_in_registry_minimum_output_exceeds_maximum_output",
    )
}

/// Validates `p_dead_zone_start <= p_dead_zone_end`.
pub(crate) fn check_dead_zone_bounds(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_dead_zone_start",
        "p_dead_zone_end",
        "built_in_registry_dead_zone_start_exceeds_dead_zone_end",
    )
}

/// Validates `p_start_time <= p_stop_time`.
pub(crate) fn check_start_stop_times(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_start_time",
        "p_stop_time",
        "built_in_registry_start_time_exceeds_stop_time",
    )
}

/// Validates `p_maximum_decrease_rate <= p_maximum_increase_rate`.
pub(crate) fn check_rate_limits(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_maximum_decrease_rate",
        "p_maximum_increase_rate",
        "built_in_registry_decrease_rate_exceeds_increase_rate",
    )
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

/// Validates `p_lower_threshold <= p_upper_threshold`.
pub(crate) fn check_hysteresis_thresholds(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_lower_threshold",
        "p_upper_threshold",
        "built_in_registry_lower_threshold_exceeds_upper_threshold",
    )
}

/// Validates `p_minimum_voltage <= p_maximum_voltage`.
pub(crate) fn check_min_max_voltage(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_bound_order(
        parameters,
        "p_minimum_voltage",
        "p_maximum_voltage",
        "built_in_registry_minimum_voltage_exceeds_maximum_voltage",
    )
}

/// Validates `p_minimum_voltage <= p_maximum_voltage` and `p_minimum_current <= p_maximum_current`.
pub(crate) fn check_min_max_voltage_and_current(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    let mut errors = MessageCollector::new();
    if let Err(voltage_errors) = check_bound_order(
        parameters,
        "p_minimum_voltage",
        "p_maximum_voltage",
        "built_in_registry_minimum_voltage_exceeds_maximum_voltage",
    ) {
        errors.extend(voltage_errors);
    }
    if let Err(current_errors) = check_bound_order(
        parameters,
        "p_minimum_current",
        "p_maximum_current",
        "built_in_registry_minimum_current_exceeds_maximum_current",
    ) {
        errors.extend(current_errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Validates that at least one denominator coefficient is non-zero.
fn check_nonzero_denominator(
    parameters: &ParameterObjectComputedData,
    denominator_keys: &[&str],
) -> Result<(), MessageCollector> {
    let mut errors = MessageCollector::new();
    let values: Vec<_> = denominator_keys
        .iter()
        .filter_map(|key| numeric_value(parameters.get(*key)))
        .collect();
    if values.len() == denominator_keys.len() && values.iter().all(|value| *value == 0.0) {
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_transfer_function_zero_denominator",
            )
            .build(),
        );
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Validates that a first-order transfer function denominator is not identically zero.
pub(crate) fn check_first_order_denominator(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_nonzero_denominator(parameters, &["p_b_1", "p_b_0"])
}

/// Validates that a second-order transfer function denominator is not identically zero.
pub(crate) fn check_second_order_denominator(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_nonzero_denominator(parameters, &["p_b_2", "p_b_1", "p_b_0"])
}

/// Rejects a zero lead while allowing either screw handedness.
pub(crate) fn check_ball_screw_lead(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    if numeric_value(parameters.get("p_screw_lead")) == Some(0.0) {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "built_in_registry_ball_screw_zero_lead",
        )
        .build()
        .into());
    }
    Ok(())
}

/// Rejects tables that cannot be interpolated on a rectangular grid.
pub(crate) fn check_lookup_table_2d_grid(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_lookup_table_grid::<2>(parameters, "built_in_registry_lookup_table_2d_invalid_grid")
}

/// Rejects tables that cannot be interpolated on a three-dimensional grid.
pub(crate) fn check_lookup_table_3d_grid(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<(), MessageCollector> {
    check_lookup_table_grid::<3>(parameters, "built_in_registry_lookup_table_3d_invalid_grid")
}

/// Reports `message_key` when `p_table` is not a complete `N`-dimensional grid.
fn check_lookup_table_grid<const N: usize>(
    parameters: &ParameterObjectComputedData,
    message_key: &'static str,
) -> Result<(), MessageCollector> {
    if let Some(ComputedItem::Table(table)) = parameters.get("p_table")
        && !is_complete_grid::<N>(table.rows())
    {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            message_key,
        )
        .build()
        .into());
    }
    Ok(())
}

/// Checks that every coordinate tuple appears exactly once with a finite value.
fn is_complete_grid<const N: usize>(rows: &[Vec<f64>]) -> bool {
    let mut axes: [HashSet<u64>; N] = std::array::from_fn(|_| HashSet::new());
    let mut points = HashSet::new();
    for row in rows {
        let Some((value, coordinates)) = row.split_last() else {
            return false;
        };
        let Ok(coordinates) = <[f64; N]>::try_from(coordinates) else {
            return false;
        };
        if !value.is_finite() || coordinates.iter().any(|coordinate| !coordinate.is_finite()) {
            return false;
        }
        let point = coordinates.map(|value| if value == 0.0 { 0 } else { value.to_bits() });
        if !points.insert(point) {
            return false;
        }
        for (axis, coordinate) in axes.iter_mut().zip(point) {
            axis.insert(coordinate);
        }
    }
    axes.iter().all(|axis| axis.len() >= 2)
        && axes
            .iter()
            .try_fold(1_usize, |size, axis| size.checked_mul(axis.len()))
            == Some(points.len())
}

#[cfg(test)]
mod tests {
    use crate::components::{electric, mechanical, signal};
    use crate::prelude::BuiltInComponentDefinition;
    use hrafnix_datastore::editable::ItemEditable;
    use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
    use hrafnix_expression_engine::prelude::{
        ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
    };

    #[test]
    fn lookup_table_rejects_missing_and_duplicate_points() {
        for (definition, last_row, message_key) in [
            (
                &signal::lookup_table_2d_v1::DEFINITION,
                3,
                "built_in_registry_lookup_table_2d_invalid_grid",
            ),
            (
                &signal::lookup_table_3d_v1::DEFINITION,
                7,
                "built_in_registry_lookup_table_3d_invalid_grid",
            ),
        ] {
            assert!(evaluate(definition, &[]).is_ok());
            for duplicate in [false, true] {
                let mut parameters =
                    ParameterObjectFrozen::new(definition.parameters().into_definition()).thaw();
                parameters
                    .edit_item("p_table", |item| {
                        let ItemEditable::Table(table) = item else {
                            panic!("expected a table");
                        };
                        if duplicate {
                            table.set_cell(last_row, "x", "0.0").unwrap();
                        } else {
                            table.remove_row(last_row);
                        }
                        Ok(())
                    })
                    .unwrap();
                let engine = ExpressionEngine::new();
                let (parameters, messages) = engine
                    .evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
                assert!(messages.is_empty(), "{messages:?}");
                let variables = VariableObjectFrozen::new(definition.variables().into_definition());
                let (variables, messages) = engine
                    .evaluate_variables(&parameters, &VariableObjectInputData::new(&variables));
                assert!(messages.is_empty(), "{messages:?}");
                let errors = definition
                    .check_constraints(&parameters, &variables)
                    .unwrap_err();
                assert_eq!(
                    errors.first().unwrap().translate_data().message_key(),
                    message_key
                );
            }
        }
    }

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
            let (_, messages) = ExpressionEngine::new()
                .evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
            assert!(messages.has_errors(), "{key} must reject zero");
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
        let (computed_parameters, messages) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
        if messages.has_errors() {
            return Err(messages);
        }
        let (computed_variables, messages) = engine.evaluate_variables(
            &computed_parameters,
            &VariableObjectInputData::new(&variables),
        );
        if messages.has_errors() {
            return Err(messages);
        }
        definition.check_constraints(&computed_parameters, &computed_variables)
    }

    #[test]
    fn paired_bound_constraints_accept_ordered_and_reject_inverted_bounds() {
        for (definition, lower_key, upper_key, message_key) in [
            (
                &signal::saturation_v1::DEFINITION,
                "p_lower_limit",
                "p_upper_limit",
                "built_in_registry_lower_limit_exceeds_upper_limit",
            ),
            (
                &signal::lp1_filter_v1::DEFINITION,
                "p_lower_limit",
                "p_upper_limit",
                "built_in_registry_lower_limit_exceeds_upper_limit",
            ),
            (
                &signal::pid_v1::DEFINITION,
                "p_minimum_output",
                "p_maximum_output",
                "built_in_registry_minimum_output_exceeds_maximum_output",
            ),
            (
                &signal::dead_zone_v1::DEFINITION,
                "p_dead_zone_start",
                "p_dead_zone_end",
                "built_in_registry_dead_zone_start_exceeds_dead_zone_end",
            ),
            (
                &signal::pulse_v1::DEFINITION,
                "p_start_time",
                "p_stop_time",
                "built_in_registry_start_time_exceeds_stop_time",
            ),
            (
                &signal::ramp_v1::DEFINITION,
                "p_start_time",
                "p_stop_time",
                "built_in_registry_start_time_exceeds_stop_time",
            ),
            (
                &signal::rate_limiter_v1::DEFINITION,
                "p_maximum_decrease_rate",
                "p_maximum_increase_rate",
                "built_in_registry_decrease_rate_exceeds_increase_rate",
            ),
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
            (
                &electric::pwm_dc_converter_v1::DEFINITION,
                "p_minimum_voltage",
                "p_maximum_voltage",
                "built_in_registry_minimum_voltage_exceeds_maximum_voltage",
            ),
            (
                &electric::current_controller_v1::DEFINITION,
                "p_minimum_voltage",
                "p_maximum_voltage",
                "built_in_registry_minimum_voltage_exceeds_maximum_voltage",
            ),
            (
                &electric::current_controller_v1::DEFINITION,
                "p_minimum_current",
                "p_maximum_current",
                "built_in_registry_minimum_current_exceeds_maximum_current",
            ),
            (
                &signal::hp1_filter_v1::DEFINITION,
                "p_lower_limit",
                "p_upper_limit",
                "built_in_registry_lower_limit_exceeds_upper_limit",
            ),
            (
                &signal::hp2_filter_v1::DEFINITION,
                "p_lower_limit",
                "p_upper_limit",
                "built_in_registry_lower_limit_exceeds_upper_limit",
            ),
            (
                &signal::lp2_filter_v1::DEFINITION,
                "p_lower_limit",
                "p_upper_limit",
                "built_in_registry_lower_limit_exceeds_upper_limit",
            ),
            (
                &signal::pi_lead_v1::DEFINITION,
                "p_minimum_output",
                "p_maximum_output",
                "built_in_registry_minimum_output_exceeds_maximum_output",
            ),
            (
                &signal::hysteresis_v1::DEFINITION,
                "p_lower_threshold",
                "p_upper_threshold",
                "built_in_registry_lower_threshold_exceeds_upper_threshold",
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

    #[test]
    fn transfer_function_denominators_reject_all_zero_coefficients() {
        assert!(evaluate(&signal::first_order_transfer_function_v1::DEFINITION, &[]).is_ok());
        assert!(
            evaluate(
                &signal::first_order_transfer_function_v1::DEFINITION,
                &[("p_b_1", "0.0"), ("p_b_0", "1.0")],
            )
            .is_ok()
        );
        let first_err = evaluate(
            &signal::first_order_transfer_function_v1::DEFINITION,
            &[("p_b_1", "0.0"), ("p_b_0", "0.0")],
        )
        .expect_err("all-zero first-order denominator must fail");
        assert_eq!(first_err.len(), 1);
        assert_eq!(
            first_err.first().unwrap().translate_data().message_key(),
            "built_in_registry_transfer_function_zero_denominator"
        );

        assert!(evaluate(&signal::second_order_transfer_function_v1::DEFINITION, &[]).is_ok());
        assert!(
            evaluate(
                &signal::second_order_transfer_function_v1::DEFINITION,
                &[("p_b_2", "0.0"), ("p_b_1", "0.0"), ("p_b_0", "1.0")],
            )
            .is_ok()
        );
        let second_err = evaluate(
            &signal::second_order_transfer_function_v1::DEFINITION,
            &[("p_b_2", "0.0"), ("p_b_1", "0.0"), ("p_b_0", "0.0")],
        )
        .expect_err("all-zero second-order denominator must fail");
        assert_eq!(second_err.len(), 1);
        assert_eq!(
            second_err.first().unwrap().translate_data().message_key(),
            "built_in_registry_transfer_function_zero_denominator"
        );
    }
}
