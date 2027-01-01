use hrafnix_datastore::compile_time::ConstraintCompileTime;
use hrafnix_datastore::const_constraint;
use hrafnix_expression_engine::prelude::{
    ComputedItem, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use std::collections::HashSet;

/// Validates `p_lower_limit <= p_upper_limit`.
pub(crate) const LOWER_UPPER_LIMITS: ConstraintCompileTime = const_constraint!(
    "p_lower_limit <= p_upper_limit",
    "built_in_registry_lower_limit_exceeds_upper_limit"
);

/// Validates `p_minimum_output <= p_maximum_output`.
pub(crate) const MIN_MAX_OUTPUT: ConstraintCompileTime = const_constraint!(
    "p_minimum_output <= p_maximum_output",
    "built_in_registry_minimum_output_exceeds_maximum_output"
);

/// Validates `p_dead_zone_start <= p_dead_zone_end`.
pub(crate) const DEAD_ZONE_BOUNDS: ConstraintCompileTime = const_constraint!(
    "p_dead_zone_start <= p_dead_zone_end",
    "built_in_registry_dead_zone_start_exceeds_dead_zone_end"
);

/// Validates `p_start_time < p_stop_time`.
pub(crate) const START_STOP_TIMES: ConstraintCompileTime = const_constraint!(
    "p_start_time < p_stop_time",
    "built_in_registry_start_time_less_than_stop_time"
);

/// Validates `p_maximum_decrease_rate <= p_maximum_increase_rate`.
pub(crate) const RATE_LIMITS: ConstraintCompileTime = const_constraint!(
    "p_maximum_decrease_rate <= p_maximum_increase_rate",
    "built_in_registry_decrease_rate_exceeds_increase_rate"
);

/// Validates `p_minimum_angle <= p_maximum_angle`.
pub(crate) const MIN_MAX_ANGLE: ConstraintCompileTime = const_constraint!(
    "p_minimum_angle <= p_maximum_angle",
    "built_in_registry_minimum_angle_exceeds_maximum_angle"
);

/// Validates `p_minimum_position <= p_maximum_position`.
pub(crate) const MIN_MAX_POSITION: ConstraintCompileTime = const_constraint!(
    "p_minimum_position <= p_maximum_position",
    "built_in_registry_minimum_position_exceeds_maximum_position"
);

/// Validates `p_lower_threshold <= p_upper_threshold`.
pub(crate) const HYSTERESIS_THRESHOLDS: ConstraintCompileTime = const_constraint!(
    "p_lower_threshold <= p_upper_threshold",
    "built_in_registry_lower_threshold_exceeds_upper_threshold"
);

/// Validates `p_logical_low < p_logical_high`.
pub(crate) const LOGICAL_LEVELS: ConstraintCompileTime = const_constraint!(
    "p_logical_low < p_logical_high",
    "built_in_registry_logical_low_not_less_than_logical_high"
);

/// Validates `p_logical_low < p_threshold`.
pub(crate) const LOGICAL_LOW_BELOW_THRESHOLD: ConstraintCompileTime = const_constraint!(
    "p_logical_low < p_threshold",
    "built_in_registry_logical_low_not_less_than_threshold"
);

/// Validates `p_threshold < p_logical_high`.
pub(crate) const LOGICAL_THRESHOLD_BELOW_HIGH: ConstraintCompileTime = const_constraint!(
    "p_threshold < p_logical_high",
    "built_in_registry_logical_threshold_not_less_than_logical_high"
);

/// Validates `p_minimum_voltage <= p_maximum_voltage`.
pub(crate) const MIN_MAX_VOLTAGE: ConstraintCompileTime = const_constraint!(
    "p_minimum_voltage <= p_maximum_voltage",
    "built_in_registry_minimum_voltage_exceeds_maximum_voltage"
);

/// Validates `p_minimum_current <= p_maximum_current`.
pub(crate) const MIN_MAX_CURRENT: ConstraintCompileTime = const_constraint!(
    "p_minimum_current <= p_maximum_current",
    "built_in_registry_minimum_current_exceeds_maximum_current"
);

/// Validates that a first-order transfer function denominator is not identically zero.
pub(crate) const FIRST_ORDER_DENOMINATOR: ConstraintCompileTime = const_constraint!(
    "abs(p_b_1) > 0.0 || abs(p_b_0) > 0.0",
    "built_in_registry_transfer_function_zero_denominator"
);

/// Validates that a second-order transfer function denominator is not identically zero.
pub(crate) const SECOND_ORDER_DENOMINATOR: ConstraintCompileTime = const_constraint!(
    "abs(p_b_2) > 0.0 || abs(p_b_1) > 0.0 || abs(p_b_0) > 0.0",
    "built_in_registry_transfer_function_zero_denominator"
);

/// Rejects a zero lead while allowing either screw handedness.
pub(crate) const BALL_SCREW_LEAD: ConstraintCompileTime = const_constraint!(
    "abs(p_screw_lead) > 0.0",
    "built_in_registry_ball_screw_zero_lead"
);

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
            MessageCategory::Constraint,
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
                let errors = definition.check_constraints(&parameters, &variables);
                assert!(!errors.is_empty());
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
        let messages = definition.check_constraints(&computed_parameters, &computed_variables);
        if messages.is_empty() {
            Ok(())
        } else {
            Err(messages)
        }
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
    fn start_stop_time_constraints_require_start_strictly_before_stop() {
        for definition in [&signal::pulse_v1::DEFINITION, &signal::ramp_v1::DEFINITION] {
            assert!(evaluate(definition, &[]).is_ok());
            assert!(
                evaluate(
                    definition,
                    &[("p_start_time", "-1.0"), ("p_stop_time", "1.0")]
                )
                .is_ok()
            );
            for (start, stop) in [("2.0", "2.0"), ("5.0", "1.0")] {
                let errors = evaluate(
                    definition,
                    &[("p_start_time", start), ("p_stop_time", stop)],
                )
                .expect_err("equal or inverted start/stop times must fail validation");
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    errors.first().unwrap().translate_data().message_key(),
                    "built_in_registry_start_time_less_than_stop_time"
                );
            }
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

    #[test]
    fn logical_levels_require_low_strictly_less_than_high() {
        for definition in [
            &signal::and_v1::DEFINITION,
            &signal::or_v1::DEFINITION,
            &signal::xor_v1::DEFINITION,
            &signal::not_v1::DEFINITION,
            &signal::sr_latch_v1::DEFINITION,
            &signal::jk_latch_v1::DEFINITION,
            &signal::greater_than_v1::DEFINITION,
            &signal::less_than_v1::DEFINITION,
        ] {
            assert!(evaluate(definition, &[]).is_ok());
            assert!(
                evaluate(
                    definition,
                    &[("p_logical_low", "-5.0"), ("p_logical_high", "5.0")],
                )
                .is_ok()
            );

            for (low, high) in [("1.0", "1.0"), ("5.0", "1.0")] {
                let errors = evaluate(
                    definition,
                    &[("p_logical_low", low), ("p_logical_high", high)],
                )
                .expect_err("equal or inverted logical levels must fail constraint validation");
                assert!(errors.iter().any(|error| {
                    error.translate_data().message_key()
                        == "built_in_registry_logical_low_not_less_than_logical_high"
                }));
            }
        }
    }

    #[test]
    fn logical_low_must_be_strictly_less_than_threshold() {
        for definition in [
            &signal::and_v1::DEFINITION,
            &signal::or_v1::DEFINITION,
            &signal::xor_v1::DEFINITION,
            &signal::not_v1::DEFINITION,
            &signal::sr_latch_v1::DEFINITION,
            &signal::jk_latch_v1::DEFINITION,
        ] {
            assert!(
                evaluate(
                    definition,
                    &[
                        ("p_logical_low", "0.0"),
                        ("p_threshold", "0.5"),
                        ("p_logical_high", "1.0"),
                    ],
                )
                .is_ok()
            );

            for low in ["0.5", "0.75"] {
                let errors = evaluate(
                    definition,
                    &[
                        ("p_logical_low", low),
                        ("p_threshold", "0.5"),
                        ("p_logical_high", "1.0"),
                    ],
                )
                .expect_err("logical_low >= threshold must fail constraint validation");
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    errors.first().unwrap().translate_data().message_key(),
                    "built_in_registry_logical_low_not_less_than_threshold"
                );
            }
        }
    }

    #[test]
    fn logical_threshold_must_be_strictly_less_than_high() {
        for definition in [
            &signal::and_v1::DEFINITION,
            &signal::or_v1::DEFINITION,
            &signal::xor_v1::DEFINITION,
            &signal::not_v1::DEFINITION,
            &signal::sr_latch_v1::DEFINITION,
            &signal::jk_latch_v1::DEFINITION,
        ] {
            assert!(
                evaluate(
                    definition,
                    &[
                        ("p_logical_low", "-5.0"),
                        ("p_threshold", "0.0"),
                        ("p_logical_high", "5.0"),
                    ],
                )
                .is_ok()
            );

            for (threshold, high) in [("1.0", "1.0"), ("2.0", "1.0")] {
                let errors = evaluate(
                    definition,
                    &[("p_threshold", threshold), ("p_logical_high", high)],
                )
                .expect_err("threshold >= logical_high must fail constraint validation");
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    errors.first().unwrap().translate_data().message_key(),
                    "built_in_registry_logical_threshold_not_less_than_logical_high"
                );
            }
        }
    }
}
