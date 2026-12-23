use crate::BasicDefinition::{
    Boolean, Choice, File, Folder, Integer, Number, NumberWithUnits, String, Unit,
};
use crate::evaluation::expression::ast::translator::{
    Expression, Literal, Operators, expression_span,
};
use crate::evaluation::expression::function_definition::{ArgumentCount, FunctionDefinitions};
use crate::expression::ast::ast_helper::string_to_expression;
use crate::input_data::input_basic_with_units::BasicInputWithUnitsData;
use crate::{
    BasicInputData, ComputedItem, ComputedTable, ComputedTableWithUnits, ObjectItemInputData,
    TableInputData, TableWithUnitsInputData,
};
use hrafnix_common::math::{canonicalize_f64, f64_to_ordered_bits};
use hrafnix_datastore::definition::{
    IntegerConstraintEnum, NumberConstraintEnum, NumberWithUnitsDefinition, TableColumnRequirement,
};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_message::span::{Span, SpanSet, underline_string};
use hrafnix_shareable_string::ShareableString;
use hrafnix_units::{UnitId, base_unit_bound_in_unit, compare_to_base_unit_bound, convert};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Rejects floating-point values that cannot be safely represented in computed output.
fn finite_float(value: f64, source: &ShareableString, span: Span) -> Result<f64, Message> {
    if value.is_finite() {
        Ok(canonicalize_f64(value))
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_floating_point_not_finite",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build())
    }
}

/// Rejects computed values containing non-finite floating-point data.
fn ensure_finite_computed_item(
    item: ComputedItem,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match &item {
        ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, .. } => {
            finite_float(*value, source, span)?;
        }
        ComputedItem::Table(table) => {
            for row in table.rows() {
                for value in row {
                    finite_float(*value, source, span)?;
                }
            }
        }
        ComputedItem::TableWithUnits(table) => {
            for row in table.rows() {
                for value in row {
                    finite_float(*value, source, span)?;
                }
            }
        }
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Unit(_) => {}
    }

    Ok(item.canonicalized())
}

/// Looks up `variable_name` in `computed_data`, returning its value or an evaluation error.
fn lookup_variable(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    variable_name: &str,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match computed_data.get(variable_name) {
        Some(computed_item) => ensure_finite_computed_item(computed_item.clone(), source, span),
        None => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_variable_not_found",
        )
        .with_param("variable", variable_name.to_string())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()),
    }
}

/// Creates a computed float with unit metadata only when the unit is concrete.
const fn computed_float(value: f64, unit: UnitId) -> ComputedItem {
    let value = canonicalize_f64(value);
    if matches!(unit, UnitId::None) {
        ComputedItem::Float(value)
    } else {
        ComputedItem::FloatWithUnit { value, unit }
    }
}

/// Returns the unit of a float item; plain floats and non-float items behave as `UnitId::None`.
const fn float_unit(item: &ComputedItem) -> UnitId {
    match item {
        ComputedItem::FloatWithUnit { unit, .. } => *unit,
        ComputedItem::Float(_)
        | ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => UnitId::None,
    }
}

/// Returns `right_value` expressed in `left_unit` for operators that combine or compare like
/// quantities (`+`, `-`, and comparisons). `+` and `-` are rejected whenever either operand is
/// Celsius or Fahrenheit, even if the other operand is unitless. Otherwise, if either unit is
/// `None`, the value is unchanged, and units from different families are rejected. Other
/// operators (e.g., `*` and `/`) may combine any units, so the value is returned unchanged.
fn align_right_operand_unit(
    operator: &Operators,
    left_unit: UnitId,
    right_value: f64,
    right_unit: UnitId,
    source: &ShareableString,
    span: Span,
) -> Result<f64, Message> {
    // Categorize the operator into three groups: additive, comparison, and other.
    // Only additive and comparison operators require unit alignment.
    let is_additive = match operator {
        Operators::Add | Operators::Subtract => true,
        Operators::Equal
        | Operators::NotEqual
        | Operators::LessThan
        | Operators::LessThanOrEqual
        | Operators::GreaterThan
        | Operators::GreaterThanOrEqual => false,
        Operators::Multiply
        | Operators::Divide
        | Operators::Modulus
        | Operators::Power
        | Operators::Negate
        | Operators::And
        | Operators::Or
        | Operators::Not => return Ok(right_value),
    };

    // Celsius and Fahrenheit are offset scales: absolute temperatures cannot be summed, and an
    // added operand (converted or unitless) would be ambiguous between an absolute temperature
    // and a difference.
    if is_additive
        && (matches!(
            left_unit,
            UnitId::Temperature_Celsius | UnitId::Temperature_Fahrenheit
        ) || matches!(
            right_unit,
            UnitId::Temperature_Celsius | UnitId::Temperature_Fahrenheit
        ))
    {
        let offset_unit = if matches!(
            left_unit,
            UnitId::Temperature_Celsius | UnitId::Temperature_Fahrenheit
        ) {
            left_unit
        } else {
            right_unit
        };
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_offset_temperature_arithmetic",
        )
        .with_param("operator", operator.to_string())
        .with_param("unit", offset_unit.description())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build());
    }

    if matches!(left_unit, UnitId::None) || matches!(right_unit, UnitId::None) {
        return Ok(right_value);
    }

    // Check that the units are the same family. If not, throw an error.
    if left_unit.family_id() != right_unit.family_id() {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_incompatible_units",
        )
        .with_param("operator", operator.to_string())
        .with_param("left", left_unit.description())
        .with_param("right", right_unit.description())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build());
    }

    // If the units are the same, no conversion is needed.
    if left_unit == right_unit {
        return Ok(right_value);
    }

    // Convert the right value to the left unit.
    let converted = convert(right_value, right_unit, left_unit).map_err(|error| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_unit_conversion_failed",
        )
        .with_param("error", error)
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()
    })?;
    finite_float(converted, source, span)
}

/// A value that falls outside a definition's numeric constraint, holding the violated bound.
enum ConstraintViolation<T = std::string::String> {
    /// The value is below the minimum (or equal to an exclusive minimum).
    BelowMinimum {
        /// The violated minimum.
        bound: T,
        /// Whether the minimum itself is allowed.
        inclusive: bool,
    },
    /// The value is above the maximum (or equal to an exclusive maximum).
    AboveMaximum {
        /// The violated maximum.
        bound: T,
        /// Whether the maximum itself is allowed.
        inclusive: bool,
    },
}

impl<T: std::fmt::Display> ConstraintViolation<T> {
    /// Labels the violated bound with `unit`'s symbol.
    fn with_unit(self, unit: UnitId) -> ConstraintViolation {
        match self {
            Self::BelowMinimum { bound, inclusive } => ConstraintViolation::BelowMinimum {
                bound: format_with_unit(&bound, unit),
                inclusive,
            },
            Self::AboveMaximum { bound, inclusive } => ConstraintViolation::AboveMaximum {
                bound: format_with_unit(&bound, unit),
                inclusive,
            },
        }
    }
}

/// Formats `value` followed by `unit`'s symbol, or the bare value when unitless.
fn format_with_unit(value: &dyn std::fmt::Display, unit: UnitId) -> std::string::String {
    if unit == UnitId::None {
        value.to_string()
    } else {
        format!("{value} {}", unit.description())
    }
}

/// Checks `value` against a floating-point constraint.
fn number_constraint_violation(
    value: f64,
    constraint: &NumberConstraintEnum,
) -> Option<ConstraintViolation> {
    number_constraint_violation_by(constraint, |bound| value.partial_cmp(&bound))
        .map(|violation| violation.with_unit(UnitId::None))
}

/// Finds a violated bound using the supplied comparison to the input value.
fn number_constraint_violation_by(
    constraint: &NumberConstraintEnum,
    compare: impl Fn(f64) -> Option<Ordering>,
) -> Option<ConstraintViolation<f64>> {
    let below = |min, inclusive: bool| match compare(min) {
        Some(Ordering::Less) => true,
        Some(Ordering::Equal) => !inclusive,
        _ => false,
    };
    let above = |max, inclusive: bool| match compare(max) {
        Some(Ordering::Greater) => true,
        Some(Ordering::Equal) => !inclusive,
        _ => false,
    };
    match constraint {
        NumberConstraintEnum::Min { min, inclusive } => {
            below(*min, *inclusive).then_some(ConstraintViolation::BelowMinimum {
                bound: *min,
                inclusive: *inclusive,
            })
        }
        NumberConstraintEnum::Max { max, inclusive } => {
            above(*max, *inclusive).then_some(ConstraintViolation::AboveMaximum {
                bound: *max,
                inclusive: *inclusive,
            })
        }
        NumberConstraintEnum::Range {
            min,
            max,
            min_inclusive,
            max_inclusive,
        } => {
            if below(*min, *min_inclusive) {
                Some(ConstraintViolation::BelowMinimum {
                    bound: *min,
                    inclusive: *min_inclusive,
                })
            } else if above(*max, *max_inclusive) {
                Some(ConstraintViolation::AboveMaximum {
                    bound: *max,
                    inclusive: *max_inclusive,
                })
            } else {
                None
            }
        }
        NumberConstraintEnum::None => None,
    }
}

/// Checks `value` against an integer constraint.
fn integer_constraint_violation(
    value: i64,
    constraint: &IntegerConstraintEnum,
) -> Option<ConstraintViolation> {
    let below = |min: i64, inclusive: bool| value < min || (!inclusive && value == min);
    let above = |max: i64, inclusive: bool| value > max || (!inclusive && value == max);
    match constraint {
        IntegerConstraintEnum::Min { min, inclusive } => {
            below(*min, *inclusive).then(|| ConstraintViolation::BelowMinimum {
                bound: min.to_string(),
                inclusive: *inclusive,
            })
        }
        IntegerConstraintEnum::Max { max, inclusive } => {
            above(*max, *inclusive).then(|| ConstraintViolation::AboveMaximum {
                bound: max.to_string(),
                inclusive: *inclusive,
            })
        }
        IntegerConstraintEnum::Range {
            min,
            max,
            min_inclusive,
            max_inclusive,
        } => {
            if below(*min, *min_inclusive) {
                Some(ConstraintViolation::BelowMinimum {
                    bound: min.to_string(),
                    inclusive: *min_inclusive,
                })
            } else if above(*max, *max_inclusive) {
                Some(ConstraintViolation::AboveMaximum {
                    bound: max.to_string(),
                    inclusive: *max_inclusive,
                })
            } else {
                None
            }
        }
        IntegerConstraintEnum::None => None,
    }
}

/// Builds the error for a constraint violation. When `column` is provided, the table-cell
/// variant of the message is used.
fn constraint_violation_error(
    violation: ConstraintViolation,
    value: &dyn std::fmt::Display,
    column: Option<ShareableString>,
    source: &ShareableString,
    span: Span,
) -> Message {
    let is_table = column.is_some();
    let (key, bound_name, bound) = match violation {
        ConstraintViolation::BelowMinimum { bound, inclusive } => (
            match (is_table, inclusive) {
                (true, true) => "expression_engine_evaluation_table_value_below_minimum",
                (true, false) => "expression_engine_evaluation_table_value_not_above_minimum",
                (false, true) => "expression_engine_evaluation_value_below_minimum",
                (false, false) => "expression_engine_evaluation_value_not_above_minimum",
            },
            "minimum",
            bound,
        ),
        ConstraintViolation::AboveMaximum { bound, inclusive } => (
            match (is_table, inclusive) {
                (true, true) => "expression_engine_evaluation_table_value_above_maximum",
                (true, false) => "expression_engine_evaluation_table_value_not_below_maximum",
                (false, true) => "expression_engine_evaluation_value_above_maximum",
                (false, false) => "expression_engine_evaluation_value_not_below_maximum",
            },
            "maximum",
            bound,
        ),
    };

    let mut params: HashMap<ShareableString, ShareableString> = HashMap::from([
        ("value".into(), value.to_string().into()),
        (bound_name.into(), bound.into()),
    ]);
    if let Some(column) = column {
        params.insert("column".into(), column);
    }

    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::ExpressionEvaluation,
        key,
    )
    .with_params(params)
    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
    .build()
}

/// Builds the error returned when a computed value doesn't match its definition's type.
fn expected_definition_value_error(
    expected: &str,
    computed: &ComputedItem,
    source: &ShareableString,
    span: Span,
) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::ExpressionEvaluation,
        "expression_engine_evaluation_expected_definition_value",
    )
    .with_param("expected", expected)
    .with_param("actual", computed.describe())
    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
    .build()
}

/// Builds the error returned when `operator` isn't supported for operands of `type_name`.
fn unsupported_operator_error(
    operator: &Operators,
    type_name: &str,
    source: &ShareableString,
    span: Span,
) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::ExpressionEvaluation,
        "expression_engine_evaluation_unsupported_operator",
    )
    .with_param("operator", operator.to_string())
    .with_param("type", type_name)
    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
    .build()
}

/// Applies a unary `operator` to `operand_value`, returning the result or an error.
fn evaluate_unary_operation(
    operator: Operators,
    operand_value: ComputedItem,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match (operator, operand_value) {
        (Operators::Negate, ComputedItem::Float(value)) => Ok(ComputedItem::Float(finite_float(
            value.neg(),
            source,
            span,
        )?)),
        (Operators::Negate, ComputedItem::FloatWithUnit { value, unit }) => {
            Ok(ComputedItem::FloatWithUnit {
                value: finite_float(value.neg(), source, span)?,
                unit,
            })
        }
        (Operators::Negate, ComputedItem::Integer(value)) => Ok(ComputedItem::Integer(
            value.checked_mul(-1).ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_integer_overflow",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?,
        )),
        (Operators::Not, ComputedItem::Boolean(value)) => Ok(ComputedItem::Boolean(!value)),
        _ => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_invalid_unary_operation",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()),
    }
}

/// Applies a binary `operator` to two boolean operands.
fn evaluate_boolean_binary_operation(
    operator: &Operators,
    left_value: bool,
    right_value: bool,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match operator {
        Operators::And => Ok(ComputedItem::Boolean(left_value && right_value)),
        Operators::Or => Ok(ComputedItem::Boolean(left_value || right_value)),
        Operators::Equal => Ok(ComputedItem::Boolean(left_value == right_value)),
        Operators::NotEqual => Ok(ComputedItem::Boolean(left_value != right_value)),
        Operators::Add
        | Operators::Subtract
        | Operators::Multiply
        | Operators::Divide
        | Operators::Modulus
        | Operators::Power
        | Operators::Negate
        | Operators::LessThan
        | Operators::LessThanOrEqual
        | Operators::GreaterThan
        | Operators::GreaterThanOrEqual
        | Operators::Not => Err(unsupported_operator_error(
            operator, "boolean", source, span,
        )),
    }
}

/// Applies a binary `operator` to two `f64` operands.
fn evaluate_float_binary_operation(
    operator: &Operators,
    left_value: f64,
    right_value: f64,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match operator {
        Operators::Add => Ok(ComputedItem::Float(finite_float(
            left_value.add(right_value),
            source,
            span,
        )?)),
        Operators::Subtract => Ok(ComputedItem::Float(finite_float(
            left_value.sub(right_value),
            source,
            span,
        )?)),
        Operators::Multiply => Ok(ComputedItem::Float(finite_float(
            left_value.mul(right_value),
            source,
            span,
        )?)),
        Operators::Divide => {
            if right_value == 0.0 {
                Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_division_by_zero",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build())
            } else {
                Ok(ComputedItem::Float(finite_float(
                    left_value.div(right_value),
                    source,
                    span,
                )?))
            }
        }
        Operators::Modulus => {
            if right_value == 0.0 {
                Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_modulus_by_zero",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build())
            } else {
                Ok(ComputedItem::Float(finite_float(
                    libm::fmod(left_value, right_value),
                    source,
                    span,
                )?))
            }
        }
        Operators::Power => Ok(ComputedItem::Float(finite_float(
            libm::pow(left_value, right_value),
            source,
            span,
        )?)),
        Operators::LessThan => Ok(ComputedItem::Boolean(left_value < right_value)),
        Operators::LessThanOrEqual => Ok(ComputedItem::Boolean(left_value <= right_value)),
        Operators::GreaterThan => Ok(ComputedItem::Boolean(left_value > right_value)),
        Operators::GreaterThanOrEqual => Ok(ComputedItem::Boolean(left_value >= right_value)),
        Operators::Negate
        | Operators::Equal
        | Operators::NotEqual
        | Operators::And
        | Operators::Or
        | Operators::Not => Err(unsupported_operator_error(operator, "float", source, span)),
    }
}

/// Applies a binary `operator` to two `i64` operands, using checked arithmetic to detect overflow.
fn evaluate_integer_binary_operation(
    operator: &Operators,
    left_value: i64,
    right_value: i64,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match operator {
        Operators::Add => {
            let checked_add = left_value.checked_add(right_value);
            match checked_add {
                Some(result) => Ok(ComputedItem::Integer(result)),
                None => Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_integer_overflow",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()),
            }
        }
        Operators::Subtract => {
            let checked_sub = left_value.checked_sub(right_value);
            match checked_sub {
                Some(result) => Ok(ComputedItem::Integer(result)),
                None => Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_integer_overflow",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()),
            }
        }
        Operators::Multiply => {
            let checked_mul = left_value.checked_mul(right_value);
            match checked_mul {
                Some(result) => Ok(ComputedItem::Integer(result)),
                None => Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_integer_overflow",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()),
            }
        }
        Operators::Divide => {
            let checked_div = left_value.checked_div(right_value);

            match checked_div {
                Some(result) => Ok(ComputedItem::Integer(result)),
                None => {
                    if right_value == 0 {
                        Err(MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::ExpressionEvaluation,
                            "expression_engine_evaluation_division_by_zero",
                        )
                        .with_extra_detail(underline_string(
                            source.clone(),
                            &SpanSet::from_span(span),
                        ))
                        .build())
                    } else {
                        Err(MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::ExpressionEvaluation,
                            "expression_engine_evaluation_integer_overflow",
                        )
                        .with_extra_detail(underline_string(
                            source.clone(),
                            &SpanSet::from_span(span),
                        ))
                        .build())
                    }
                }
            }
        }
        Operators::Modulus => {
            let checked_mod = left_value.checked_rem(right_value);
            match checked_mod {
                Some(result) => Ok(ComputedItem::Integer(result)),
                None => {
                    if right_value == 0 {
                        Err(MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::ExpressionEvaluation,
                            "expression_engine_evaluation_modulus_by_zero",
                        )
                        .with_extra_detail(underline_string(
                            source.clone(),
                            &SpanSet::from_span(span),
                        ))
                        .build())
                    } else {
                        Err(MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::ExpressionEvaluation,
                            "expression_engine_evaluation_integer_overflow",
                        )
                        .with_extra_detail(underline_string(
                            source.clone(),
                            &SpanSet::from_span(span),
                        ))
                        .build())
                    }
                }
            }
        }
        Operators::Power => {
            let exponent = u32::try_from(right_value).map_err(|_| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_invalid_integer_exponent",
                )
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?;
            left_value.checked_pow(exponent).map_or_else(
                || {
                    Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_integer_overflow",
                    )
                    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                    .build())
                },
                |value| Ok(ComputedItem::Integer(value)),
            )
        }
        Operators::Equal => Ok(ComputedItem::Boolean(left_value == right_value)),
        Operators::NotEqual => Ok(ComputedItem::Boolean(left_value != right_value)),
        Operators::LessThan => Ok(ComputedItem::Boolean(left_value < right_value)),
        Operators::LessThanOrEqual => Ok(ComputedItem::Boolean(left_value <= right_value)),
        Operators::GreaterThan => Ok(ComputedItem::Boolean(left_value > right_value)),
        Operators::GreaterThanOrEqual => Ok(ComputedItem::Boolean(left_value >= right_value)),
        Operators::Negate | Operators::Not | Operators::And | Operators::Or => Err(
            unsupported_operator_error(operator, "integer", source, span),
        ),
    }
}

/// Applies a binary `operator` to two string operands (equality and inequality only).
fn evaluate_string_binary_operation(
    operator: &Operators,
    left_value: &ShareableString,
    right_value: &ShareableString,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    match operator {
        Operators::Equal => Ok(ComputedItem::Boolean(left_value == right_value)),
        Operators::NotEqual => Ok(ComputedItem::Boolean(left_value != right_value)),
        Operators::Negate
        | Operators::And
        | Operators::Or
        | Operators::Not
        | Operators::LessThan
        | Operators::LessThanOrEqual
        | Operators::GreaterThan
        | Operators::GreaterThanOrEqual
        | Operators::Add
        | Operators::Subtract
        | Operators::Multiply
        | Operators::Divide
        | Operators::Modulus
        | Operators::Power => Err(unsupported_operator_error(operator, "string", source, span)),
    }
}

/// Looks up `function_name` in `functions`, evaluates each argument, validates the argument count,
/// and calls the function, returning its result.
fn evaluate_function_call_operation(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    function_name: &str,
    arguments: Vec<Expression>,
    functions: &FunctionDefinitions,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    let definition = functions.get(function_name).ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_function_not_defined",
        )
        .with_param("function", function_name.to_string())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()
    })?;

    let mut evaluated_arguments = Vec::with_capacity(arguments.len());
    for argument in arguments {
        evaluated_arguments.push(evaluate_expression(
            computed_data,
            functions,
            source,
            argument,
        )?);
    }

    match definition.parameter_constraints() {
        ArgumentCount::Exact { count } => {
            if evaluated_arguments.len() != *count {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_function_wrong_argument_count_exact",
                )
                .with_param("function", function_name.to_string())
                .with_param("expected", count.to_string())
                .with_param("actual", evaluated_arguments.len().to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build());
            }
        }
        ArgumentCount::Min { min } => {
            if evaluated_arguments.len() < *min {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_function_wrong_argument_count_minimum",
                )
                .with_param("function", function_name.to_string())
                .with_param("minimum", min.to_string())
                .with_param("actual", evaluated_arguments.len().to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build());
            }
        }
        ArgumentCount::Max { max } => {
            if evaluated_arguments.len() > *max {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_function_wrong_argument_count_maximum",
                )
                .with_param("function", function_name.to_string())
                .with_param("maximum", max.to_string())
                .with_param("actual", evaluated_arguments.len().to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build());
            }
        }
        ArgumentCount::Range { min, max } => {
            if evaluated_arguments.len() < *min || evaluated_arguments.len() > *max {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_function_wrong_argument_count_range",
                )
                .with_param("function", function_name.to_string())
                .with_param("minimum", min.to_string())
                .with_param("maximum", max.to_string())
                .with_param("actual", evaluated_arguments.len().to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build());
            }
        }
        ArgumentCount::Unbounded => {}
    }

    ensure_finite_computed_item(definition.call(&evaluated_arguments)?, source, span)
}

/// Evaluates a subscript-index expression (e.g. `table[0][col]`), returning the referenced cell value.
fn evaluate_index_operation(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    name: &str,
    index: Vec<Expression>,
    functions: &FunctionDefinitions,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    if index.len() != 2 && index.len() != 4 {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_invalid_index_count",
        )
        .with_param("actual", index.len().to_string())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build());
    }

    let mut indexes = Vec::new();
    for index_expression in index {
        // A bare identifier used as an index (e.g., the `col` in `t[0][col]`) resolves to a
        // variable when one exists; otherwise it is treated as a literal field name.
        let index_value =
            if let Expression::Literal(lit_span, Literal::Identifier(name)) = &index_expression {
                if let Ok(value) = lookup_variable(computed_data, name, source, *lit_span) {
                    value
                } else {
                    ComputedItem::String(ShareableString::from(name.clone()))
                }
            } else {
                evaluate_expression(computed_data, functions, source, index_expression)?
            };
        indexes.push(index_value);
    }

    let index_1 = indexes.first().ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_missing_first_index",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()
    })?;
    let index_2 = indexes.get(1).ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_missing_second_index",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()
    })?;

    let map_lookup = format!("{name}[{index_1}][{index_2}]");
    let item = if let Ok(value) = lookup_variable(computed_data, &map_lookup, source, span) {
        indexes.drain(0..2);
        value
    } else {
        lookup_variable(computed_data, name, source, span)?
    };

    if indexes.is_empty() {
        return Ok(item);
    }

    let (table, table_with_units) = match &item {
        ComputedItem::Table(table) => (table, None),
        ComputedItem::TableWithUnits(table) => (table.as_table(), Some(table)),
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Unit(_) => {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_expected_table_for_indexing",
            )
            .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
            .build());
        }
    };

    if indexes.len() != 2 {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_table_index_count",
        )
        .with_param("actual", indexes.len().to_string())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build());
    }

    let index_1 = indexes.first().ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_missing_first_index",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()
    })?;
    let index_2 = indexes.get(1).ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_missing_second_index",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()
    })?;

    let row_index = match index_1 {
        ComputedItem::Integer(i) => {
            let size = usize::try_from(*i)
                .ok()
                .filter(|size| *size < table.row_count());

            size.ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_row_index_out_of_bounds",
                )
                .with_param("index", i.to_string())
                .with_param("count", table.row_count().to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?
        }
        ComputedItem::Boolean(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_expected_table_row_index",
            )
            .with_param("actual", index_1.describe())
            .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
            .build());
        }
    };

    match index_2 {
        ComputedItem::Identifier(s) | ComputedItem::String(s) => {
            let value = table.get_cell_by_name(row_index, s).ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_field_not_found",
                )
                .with_param("field", s.to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?;
            let unit = table_with_units
                .and_then(|table| table.get_unit_by_name(s.clone()))
                .unwrap_or(UnitId::None);
            Ok(computed_float(value, unit))
        }
        ComputedItem::Integer(i) => {
            let size = usize::try_from(*i)
                .ok()
                .filter(|size| *size < table.column_count());

            let size = size.ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_column_index_out_of_bounds",
                )
                .with_param("index", i.to_string())
                .with_param("count", table.column_count().to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?;

            let value = table.get_cell(row_index, size).ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_field_not_found",
                )
                .with_param("field", i.to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?;
            let unit = table_with_units
                .and_then(|table| table.get_unit(size))
                .unwrap_or(UnitId::None);
            Ok(computed_float(value, unit))
        }
        other @ (ComputedItem::Boolean(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_)) => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_expected_table_field_index",
        )
        .with_param("actual", other.describe())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()),
    }
}

/// Recursively evaluates an [`Expression`] node against `computed_data` and returns the result.
fn evaluate_expression(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    source: &ShareableString,
    expression: Expression,
) -> Result<ComputedItem, Message> {
    match expression {
        Expression::Literal(span, literal) => match literal {
            Literal::Integer(value) => Ok(ComputedItem::Integer(value)),
            Literal::Float(value) => Ok(ComputedItem::Float(finite_float(value, source, span)?)),
            Literal::Identifier(value) => Ok(lookup_variable(computed_data, &value, source, span)?),
            Literal::Text(value) => Ok(ComputedItem::String(ShareableString::from(value))),
            Literal::Boolean(value) => Ok(ComputedItem::Boolean(value)),
        },
        Expression::UnaryOperation {
            span,
            operator,
            operand,
        } => {
            let operand_value = evaluate_expression(computed_data, functions, source, *operand)?;
            evaluate_unary_operation(operator, operand_value, source, span)
        }
        Expression::BinaryOperation {
            span: _span,
            operator_span,
            left,
            operator,
            right,
        } => {
            let left_value = evaluate_expression(computed_data, functions, source, *left)?;
            // `&&` and `||` short-circuit: the right operand is only evaluated when needed.
            if let ComputedItem::Boolean(left_bool) = left_value
                && ((operator == Operators::And && !left_bool)
                    || (operator == Operators::Or && left_bool))
            {
                return Ok(ComputedItem::Boolean(left_bool));
            }
            let right_value = evaluate_expression(computed_data, functions, source, *right)?;
            let (left_unit, right_unit) = (float_unit(&left_value), float_unit(&right_value));
            match (left_value, right_value) {
                (ComputedItem::Boolean(left_bool), ComputedItem::Boolean(right_bool)) => {
                    evaluate_boolean_binary_operation(
                        &operator,
                        left_bool,
                        right_bool,
                        source,
                        operator_span,
                    )
                }
                (ComputedItem::Path(left_file), ComputedItem::Path(right_file)) => match operator {
                    Operators::Equal => Ok(ComputedItem::Boolean(left_file == right_file)),
                    Operators::NotEqual => Ok(ComputedItem::Boolean(left_file != right_file)),
                    Operators::Add
                    | Operators::Subtract
                    | Operators::Multiply
                    | Operators::Divide
                    | Operators::Modulus
                    | Operators::Power
                    | Operators::Negate
                    | Operators::LessThan
                    | Operators::LessThanOrEqual
                    | Operators::GreaterThan
                    | Operators::GreaterThanOrEqual
                    | Operators::And
                    | Operators::Or
                    | Operators::Not => Err(unsupported_operator_error(
                        &operator,
                        "file",
                        source,
                        operator_span,
                    )),
                },
                (
                    ComputedItem::Float(left_float)
                    | ComputedItem::FloatWithUnit {
                        value: left_float,
                        unit: _,
                    },
                    ComputedItem::Float(right_float)
                    | ComputedItem::FloatWithUnit {
                        value: right_float,
                        unit: _,
                    },
                ) => {
                    let right_float = align_right_operand_unit(
                        &operator,
                        left_unit,
                        right_float,
                        right_unit,
                        source,
                        operator_span,
                    )?;
                    let result = evaluate_float_binary_operation(
                        &operator,
                        left_float,
                        right_float,
                        source,
                        operator_span,
                    )?;
                    // A sum or difference of like quantities is itself that quantity, so keep
                    // the concrete unit (left first) once the right operand has been aligned.
                    let result_unit = if left_unit == UnitId::None {
                        right_unit
                    } else {
                        left_unit
                    };
                    match (&operator, &result) {
                        (Operators::Add | Operators::Subtract, ComputedItem::Float(value)) => {
                            Ok(computed_float(*value, result_unit))
                        }
                        _ => Ok(result),
                    }
                }
                (ComputedItem::Integer(left_int), ComputedItem::Integer(right_int)) => {
                    evaluate_integer_binary_operation(
                        &operator,
                        left_int,
                        right_int,
                        source,
                        operator_span,
                    )
                }
                (
                    ComputedItem::String(left_string) | ComputedItem::Identifier(left_string),
                    ComputedItem::String(right_string) | ComputedItem::Identifier(right_string),
                ) => evaluate_string_binary_operation(
                    &operator,
                    &left_string,
                    &right_string,
                    source,
                    operator_span,
                ),
                (ComputedItem::Unit(left_unit), ComputedItem::Unit(right_unit)) => match operator {
                    Operators::Equal => Ok(ComputedItem::Boolean(left_unit == right_unit)),
                    Operators::NotEqual => Ok(ComputedItem::Boolean(left_unit != right_unit)),
                    Operators::Add
                    | Operators::Subtract
                    | Operators::Multiply
                    | Operators::Divide
                    | Operators::Modulus
                    | Operators::Power
                    | Operators::Negate
                    | Operators::LessThan
                    | Operators::LessThanOrEqual
                    | Operators::GreaterThan
                    | Operators::GreaterThanOrEqual
                    | Operators::And
                    | Operators::Or
                    | Operators::Not => Err(unsupported_operator_error(
                        &operator,
                        "unit",
                        source,
                        operator_span,
                    )),
                },
                (
                    ComputedItem::Table(_) | ComputedItem::TableWithUnits(_),
                    ComputedItem::Table(_) | ComputedItem::TableWithUnits(_),
                ) => Err(unsupported_operator_error(
                    &operator,
                    "table",
                    source,
                    operator_span,
                )),

                (
                    ComputedItem::Boolean(_),
                    ComputedItem::Path(_)
                    | ComputedItem::Float(_)
                    | ComputedItem::FloatWithUnit { value: _, unit: _ }
                    | ComputedItem::Identifier(_)
                    | ComputedItem::Integer(_)
                    | ComputedItem::String(_)
                    | ComputedItem::Table(_)
                    | ComputedItem::TableWithUnits(_)
                    | ComputedItem::Unit(_),
                )
                | (
                    ComputedItem::Path(_),
                    ComputedItem::Boolean(_)
                    | ComputedItem::Float(_)
                    | ComputedItem::FloatWithUnit { value: _, unit: _ }
                    | ComputedItem::Identifier(_)
                    | ComputedItem::Integer(_)
                    | ComputedItem::String(_)
                    | ComputedItem::Table(_)
                    | ComputedItem::TableWithUnits(_)
                    | ComputedItem::Unit(_),
                )
                | (
                    ComputedItem::Float(_) | ComputedItem::FloatWithUnit { value: _, unit: _ },
                    ComputedItem::Boolean(_)
                    | ComputedItem::Path(_)
                    | ComputedItem::Identifier(_)
                    | ComputedItem::Integer(_)
                    | ComputedItem::String(_)
                    | ComputedItem::Table(_)
                    | ComputedItem::TableWithUnits(_)
                    | ComputedItem::Unit(_),
                )
                | (
                    ComputedItem::Identifier(_) | ComputedItem::String(_),
                    ComputedItem::Boolean(_)
                    | ComputedItem::Path(_)
                    | ComputedItem::Float(_)
                    | ComputedItem::FloatWithUnit { value: _, unit: _ }
                    | ComputedItem::Integer(_)
                    | ComputedItem::Table(_)
                    | ComputedItem::TableWithUnits(_)
                    | ComputedItem::Unit(_),
                )
                | (
                    ComputedItem::Integer(_),
                    ComputedItem::Boolean(_)
                    | ComputedItem::Path(_)
                    | ComputedItem::Float(_)
                    | ComputedItem::FloatWithUnit { value: _, unit: _ }
                    | ComputedItem::Identifier(_)
                    | ComputedItem::String(_)
                    | ComputedItem::Table(_)
                    | ComputedItem::TableWithUnits(_)
                    | ComputedItem::Unit(_),
                )
                | (
                    ComputedItem::Table(_) | ComputedItem::TableWithUnits(_),
                    ComputedItem::Boolean(_)
                    | ComputedItem::Path(_)
                    | ComputedItem::Float(_)
                    | ComputedItem::FloatWithUnit { value: _, unit: _ }
                    | ComputedItem::Integer(_)
                    | ComputedItem::Identifier(_)
                    | ComputedItem::String(_)
                    | ComputedItem::Unit(_),
                )
                | (
                    ComputedItem::Unit(_),
                    ComputedItem::Boolean(_)
                    | ComputedItem::Path(_)
                    | ComputedItem::Float(_)
                    | ComputedItem::FloatWithUnit { value: _, unit: _ }
                    | ComputedItem::Identifier(_)
                    | ComputedItem::Integer(_)
                    | ComputedItem::String(_)
                    | ComputedItem::Table(_)
                    | ComputedItem::TableWithUnits(_),
                ) => Err(unsupported_operator_error(
                    &operator,
                    "mixed type",
                    source,
                    operator_span,
                )),
            }
        }
        Expression::FunctionCall {
            span,
            name,
            arguments,
        } => evaluate_function_call_operation(
            computed_data,
            name.as_str(),
            arguments,
            functions,
            source,
            span,
        ),
        Expression::Index { span, name, index } => {
            evaluate_index_operation(computed_data, name.as_str(), index, functions, source, span)
        }
    }
}

/// Evaluates a single expression string and requires a boolean result.
pub(crate) fn evaluate_boolean_expression(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    source: &ShareableString,
) -> Result<bool, Message> {
    let expression = string_to_expression(source)?;
    let span = expression_span(&expression);
    let computed = evaluate_expression(computed_data, functions, source, expression)?;
    match computed {
        ComputedItem::Boolean(value) => Ok(value),
        other @ (ComputedItem::Integer(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_)) => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_constraint_must_be_boolean",
        )
        .with_param("actual", other.describe())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build()),
    }
}

/// Validates a bare-identifier choice value (e.g. `option_1`) directly against the choice
/// definition's list of valid choices, without treating it as a variable reference.
fn evaluate_bare_identifier_choice(
    choice_definition: &hrafnix_datastore::definition::ChoiceDefinition,
    name: &str,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    let value = ShareableString::from(name);
    if choice_definition.contains(value.clone()) {
        Ok(ComputedItem::Identifier(value))
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_invalid_choice",
        )
        .with_param("value", value.to_string())
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build())
    }
}

/// Validates that a computed unit value belongs to a unit definition's family.
fn validate_unit_value(
    unit_definition: &hrafnix_datastore::definition::UnitDefinition,
    computed: &ComputedItem,
    source: &ShareableString,
    span: Span,
) -> Result<ComputedItem, Message> {
    let unit = match computed {
        ComputedItem::Unit(unit) => *unit,
        ComputedItem::String(value) | ComputedItem::Identifier(value) => {
            UnitId::from_unit_id_str(value.as_str()).ok_or_else(|| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_invalid_unit_id",
                )
                .with_param("value", value.to_string())
                .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                .build()
            })?
        }
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_) => {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_expected_unit_value",
            )
            .with_param("actual", computed.describe())
            .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
            .build());
        }
    };

    if unit_definition.unit_family().unit_ids().contains(&unit) {
        Ok(ComputedItem::Unit(unit))
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_invalid_unit_for_family",
        )
        .with_param("value", unit.string_id())
        .with_param(
            "family",
            unit_definition.unit_family().description().to_string(),
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build())
    }
}

/// Evaluates the expression stored in a single [`BasicInputData`] item.
#[allow(clippy::too_many_lines)]
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn evaluate_basic_expression(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    basic: &BasicInputData,
) -> Result<(ComputedItem, Option<Message>), Message> {
    let source = basic.data();
    let expression = string_to_expression(source)?;

    let span = expression_span(&expression);

    // Choice and unit values may be written as bare identifiers rather than variable references.
    if let Expression::Literal(_, Literal::Identifier(name)) = &expression {
        match basic.definition() {
            Choice(choice_definition) => {
                return evaluate_bare_identifier_choice(choice_definition, name, source, span)
                    .map(|item| (item, None));
            }
            Unit(unit_definition) => {
                let computed = ComputedItem::Identifier(name.clone().into());
                return validate_unit_value(unit_definition, &computed, source, span)
                    .map(|item| (item, None));
            }
            Boolean(_) | File(_) | Folder(_) | Integer(_) | Number(_) | NumberWithUnits(_)
            | String(_) => {}
        }
    }

    let computed = evaluate_expression(computed_data, functions, source, expression)?;
    let item = match basic.definition() {
        Boolean(_boolean_definition) => {
            // Validate that the computed value is a boolean
            if let ComputedItem::Boolean(_value) = &computed {
                Ok(computed)
            } else {
                Err(expected_definition_value_error(
                    "boolean", &computed, source, span,
                ))
            }
        }
        Choice(choice_definition) => {
            // Validate that the computed value is one of the allowed choices
            if let ComputedItem::String(value) | ComputedItem::Identifier(value) = &computed {
                if choice_definition.contains(value) {
                    Ok(ComputedItem::Identifier(value.clone()))
                } else {
                    Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_invalid_choice",
                    )
                    .with_param("value", value.to_string())
                    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                    .build())
                }
            } else {
                Err(expected_definition_value_error(
                    "choice string",
                    &computed,
                    source,
                    span,
                ))
            }
        }
        File(_file_definition) => {
            // Validate that the computed value is a file path
            if let ComputedItem::Path(_path) = &computed {
                // Could add additional validation here (e.g., path exists, is readable)
                Ok(computed)
            } else if let ComputedItem::String(value) = &computed {
                Ok(ComputedItem::Path(value.clone()))
            } else {
                Err(expected_definition_value_error(
                    "file path",
                    &computed,
                    source,
                    span,
                ))
            }
        }
        Folder(_folder_definition) => {
            // Validate that the computed value is a folder path
            if let ComputedItem::Path(_path) = &computed {
                // Could add additional validation here (e.g., path exists, is a directory)
                Ok(computed)
            } else if let ComputedItem::String(value) = &computed {
                Ok(ComputedItem::Path(value.clone()))
            } else {
                Err(expected_definition_value_error(
                    "folder path",
                    &computed,
                    source,
                    span,
                ))
            }
        }
        Integer(integer_definition) => {
            let ComputedItem::Integer(value) = &computed else {
                return Err(expected_definition_value_error(
                    "integer", &computed, source, span,
                ));
            };
            if let Some(violation) =
                integer_constraint_violation(*value, &integer_definition.constraint())
            {
                return Err(constraint_violation_error(
                    violation, value, None, source, span,
                ));
            }
            Ok(computed)
        }
        Number(number_definition) => {
            let (ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, .. }) =
                &computed
            else {
                return Err(expected_definition_value_error(
                    "number", &computed, source, span,
                ));
            };
            if let Some(violation) =
                number_constraint_violation(*value, &number_definition.constraint())
            {
                return Err(constraint_violation_error(
                    violation, value, None, source, span,
                ));
            }
            Ok(computed)
        }
        NumberWithUnits(number_definition) => {
            let preferred_units = number_definition.preferred_units();
            let (value, source_unit, converted) = match computed {
                ComputedItem::Float(value) => {
                    if preferred_units != UnitId::None {
                        return Err(expected_definition_value_error(
                            "number with units",
                            &computed,
                            source,
                            span,
                        ));
                    }
                    (value, UnitId::None, value)
                }
                ComputedItem::FloatWithUnit { value, unit } => {
                    if preferred_units.family_id() != unit.family_id() {
                        return Err(expected_definition_value_error(
                            "number with units",
                            &computed,
                            source,
                            span,
                        ));
                    }
                    let converted_value = convert(value, unit, preferred_units)
                        .map_err(|error| unit_conversion_error(error, source, span))?;
                    (value, unit, converted_value)
                }
                ComputedItem::Boolean(_)
                | ComputedItem::Integer(_)
                | ComputedItem::String(_)
                | ComputedItem::Identifier(_)
                | ComputedItem::Path(_)
                | ComputedItem::Table(_)
                | ComputedItem::TableWithUnits(_)
                | ComputedItem::Unit(_) => {
                    return Err(expected_definition_value_error(
                        "number", &computed, source, span,
                    ));
                }
            };
            let (output, warning) = constrain_number_with_units(
                value,
                source_unit,
                converted,
                number_definition,
                false,
                source,
                span,
            )?;
            let item = if matches!(computed, ComputedItem::FloatWithUnit { .. }) {
                ComputedItem::FloatWithUnit {
                    value: output,
                    unit: preferred_units,
                }
            } else {
                ComputedItem::Float(output)
            };
            return Ok((item, warning));
        }
        String(_string_definition) => {
            // Validate that the computed value is a string
            if let ComputedItem::String(_) = &computed {
                Ok(computed)
            } else if let ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, .. } =
                &computed
            {
                Ok(ComputedItem::String(value.to_string().into()))
            } else if let ComputedItem::Integer(value) = &computed {
                Ok(ComputedItem::String(value.to_string().into()))
            } else {
                Err(expected_definition_value_error(
                    "string", &computed, source, span,
                ))
            }
        }
        Unit(unit_definition) => validate_unit_value(unit_definition, &computed, source, span),
    }?;
    Ok((item, None))
}

/// Builds the error returned when a value cannot be converted between units.
fn unit_conversion_error(
    error: std::string::String,
    source: &ShareableString,
    span: Span,
) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::ExpressionEvaluation,
        "expression_engine_evaluation_unit_conversion_failed",
    )
    .with_param("error", error)
    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
    .build()
}

/// Reverses [`f64_to_ordered_bits`] for any bit pattern in `f64::MIN..=f64::MAX`.
const fn ordered_bits_to_f64(ordered: u64) -> f64 {
    let bits = if (ordered >> 63) != 0 {
        ordered ^ (1_u64 << 63)
    } else {
        !ordered
    };
    canonicalize_f64(f64::from_bits(bits))
}

/// Finds the nearest representable `f64` to `converted` that resolves `violation` and satisfies
/// the complete constraint checked by `check_output`.
fn find_nearest_constrained_output(
    converted: f64,
    violation: &ConstraintViolation<f64>,
    check_output: impl Fn(f64) -> Option<ConstraintViolation<f64>>,
) -> Option<f64> {
    let candidate = match violation {
        ConstraintViolation::BelowMinimum { .. } => {
            let mut lo = f64_to_ordered_bits(converted).saturating_add(1);
            let mut hi = f64_to_ordered_bits(f64::MAX);
            if lo > hi
                || matches!(
                    check_output(f64::MAX),
                    Some(ConstraintViolation::BelowMinimum { .. })
                )
            {
                return None;
            }
            while lo < hi {
                let mid = lo.saturating_add(hi.saturating_sub(lo) >> 1);
                if matches!(
                    check_output(ordered_bits_to_f64(mid)),
                    Some(ConstraintViolation::BelowMinimum { .. })
                ) {
                    lo = mid.saturating_add(1);
                } else {
                    hi = mid;
                }
            }
            ordered_bits_to_f64(lo)
        }
        ConstraintViolation::AboveMaximum { .. } => {
            let mut lo = f64_to_ordered_bits(f64::MIN);
            let mut hi = f64_to_ordered_bits(converted).saturating_sub(1);
            if lo > hi
                || matches!(
                    check_output(f64::MIN),
                    Some(ConstraintViolation::AboveMaximum { .. })
                )
            {
                return None;
            }
            while lo < hi {
                let mid = hi.saturating_sub(hi.saturating_sub(lo) >> 1);
                if matches!(
                    check_output(ordered_bits_to_f64(mid)),
                    Some(ConstraintViolation::AboveMaximum { .. })
                ) {
                    hi = mid.saturating_sub(1);
                } else {
                    lo = mid;
                }
            }
            ordered_bits_to_f64(lo)
        }
    };
    check_output(candidate).is_none().then_some(candidate)
}

/// Checks base-unit bounds in both representations.
///
/// When conversion rounding pushes an accepted input outside the constraint, the output snaps
/// to an accepted inclusive endpoint or moves to the nearest representable value that satisfies
/// it; moving returns a warning. Precision loss is an error only when no such value exists.
fn constrain_number_with_units(
    value: f64,
    source_unit: UnitId,
    converted: f64,
    definition: &NumberWithUnitsDefinition,
    table_cell: bool,
    source: &ShareableString,
    span: Span,
) -> Result<(f64, Option<Message>), Message> {
    let preferred_unit = definition.preferred_units();
    let comparison_unit = if source_unit == UnitId::None || preferred_unit == UnitId::None {
        preferred_unit
    } else {
        source_unit
    };
    let constraint = definition.constraint_ref();
    let compare_source = |bound| compare_to_base_unit_bound(value, comparison_unit, bound);
    let check_output = |output| {
        number_constraint_violation_by(constraint, |bound| {
            compare_to_base_unit_bound(output, preferred_unit, bound)
        })
    };
    if let Some(violation) = number_constraint_violation_by(constraint, compare_source) {
        let base_unit = comparison_unit
            .family_id()
            .unit_ids()
            .first()
            .copied()
            .unwrap_or(comparison_unit);
        return Err(constraint_violation_error(
            violation.with_unit(base_unit),
            &format_with_unit(&value, comparison_unit),
            table_cell.then(|| definition.description()),
            source,
            span,
        ));
    }
    if comparison_unit != preferred_unit
        && let Some(violation) = check_output(converted)
    {
        let adjusted_warning = |adjusted: f64| {
            MessageBuilder::new(
                MessageLevel::Warning,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_unit_conversion_constraint_adjusted",
            )
            .with_param("value", format_with_unit(&value, comparison_unit))
            .with_param("converted", format_with_unit(&converted, preferred_unit))
            .with_param("adjusted", format_with_unit(&adjusted, preferred_unit))
            .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
            .build()
        };
        let bound = match violation {
            ConstraintViolation::BelowMinimum { bound, .. }
            | ConstraintViolation::AboveMaximum { bound, .. } => bound,
        };
        // Only snap an accepted inclusive endpoint; never clamp an out-of-range input.
        if compare_source(bound) == Some(Ordering::Equal) {
            let endpoint = canonicalize_f64(base_unit_bound_in_unit(bound, preferred_unit));
            // The endpoint is the bound itself, so snapping to it changes nothing the user entered.
            if endpoint.is_finite() && check_output(endpoint).is_none() {
                return Ok((endpoint, None));
            }
        }
        // The input already satisfies the constraint, so conversion rounding pushed it out.
        // Search for the nearest representable output that satisfies the complete constraint.
        if let Some(nudged) = find_nearest_constrained_output(converted, &violation, check_output) {
            return Ok((nudged, Some(adjusted_warning(nudged))));
        }
        // No representable output in the preferred unit satisfies the constraint.
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_unit_conversion_constraint_precision_loss",
        )
        .with_param("value", format_with_unit(&value, comparison_unit))
        .with_param("converted", format_with_unit(&converted, preferred_unit))
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build());
    }
    Ok((converted, None))
}

/// Evaluates a number expression and checks its bounds after converting units.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn evaluate_number_with_units_expression(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    basic: &BasicInputWithUnitsData,
    table_cell: bool,
) -> Result<(ComputedItem, Option<Message>), Message> {
    let source = basic.data();
    let expression = string_to_expression(source)?;
    let span = expression_span(&expression);
    let is_identifier_reference =
        matches!(expression, Expression::Literal(_, Literal::Identifier(_)));
    let computed = evaluate_expression(computed_data, functions, source, expression)?;

    let NumberWithUnits(number_definition) = basic.definition() else {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::ExpressionEvaluation,
            "expression_engine_evaluation_expected_number_with_units_definition",
        )
        .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
        .build());
    };

    let (value, source_unit) = match computed {
        ComputedItem::Float(value) => {
            // Literals and unitless formulas use the selected unit. Bare references keep the
            // referenced value's unit, so a unitless reference still cannot gain a unit.
            let unit = if is_identifier_reference {
                UnitId::None
            } else {
                UnitId::from_unit_id_str(basic.units().as_str()).ok_or_else(|| {
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_unknown_unit",
                    )
                    .with_param("unit", basic.units())
                    .with_extra_detail(underline_string(source.clone(), &SpanSet::from_span(span)))
                    .build()
                })?
            };
            (value, unit)
        }
        ComputedItem::FloatWithUnit { value, unit } => (value, unit),
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            return Err(expected_definition_value_error(
                "number", &computed, source, span,
            ));
        }
    };

    let result_unit = number_definition.preferred_units();
    let output_value = convert(value, source_unit, result_unit)
        .map_err(|error| unit_conversion_error(error, source, span))?;
    let (output_value, warning) = constrain_number_with_units(
        value,
        source_unit,
        output_value,
        number_definition,
        table_cell,
        source,
        span,
    )?;
    Ok((computed_float(output_value, result_unit), warning))
}

/// Rejects missing constrained cells and validates adjacent values after unit conversion.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn validate_table_column_requirements<'a>(
    rows: &[Vec<f64>],
    columns: impl Iterator<Item = (&'a str, TableColumnRequirement)>,
    source_for_cell: impl Fn(usize, usize) -> ShareableString,
) -> Result<(), MessageCollector> {
    let mut errors = MessageCollector::new();
    for (column, (key, requirement)) in columns.enumerate() {
        // One fully translated message per requirement so the relation wording is localized.
        let failed_key = match requirement {
            TableColumnRequirement::None => continue,
            TableColumnRequirement::Increasing => {
                "expression_engine_evaluation_table_column_requirement_failed_increasing"
            }
            TableColumnRequirement::ConstantOrIncreasing => {
                "expression_engine_evaluation_table_column_requirement_failed_constant_or_increasing"
            }
            TableColumnRequirement::Decreasing => {
                "expression_engine_evaluation_table_column_requirement_failed_decreasing"
            }
            TableColumnRequirement::ConstantOrDecreasing => {
                "expression_engine_evaluation_table_column_requirement_failed_constant_or_decreasing"
            }
            TableColumnRequirement::Constant => {
                "expression_engine_evaluation_table_column_requirement_failed_constant"
            }
        };
        let mut previous = None;
        for (row, values) in rows.iter().enumerate() {
            let Some(&current) = values.get(column) else {
                previous = None;
                let source = source_for_cell(row, column);
                let span = Span::new(0, source.as_str().chars().count());
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_table_column_requirement_missing_cell",
                    )
                    .with_param("column", key)
                    .with_param("row", row.saturating_add(1).to_string())
                    .with_extra_detail(underline_string(source, &SpanSet::from_span(span)))
                    .build(),
                );
                continue;
            };
            let current = canonicalize_f64(current);
            let Some(previous) = previous.replace(current) else {
                continue;
            };
            let ordering = current.partial_cmp(&previous);
            let valid = match requirement {
                TableColumnRequirement::None => true,
                TableColumnRequirement::Increasing => ordering == Some(Ordering::Greater),
                TableColumnRequirement::ConstantOrIncreasing => {
                    matches!(ordering, Some(Ordering::Greater | Ordering::Equal))
                }
                TableColumnRequirement::Decreasing => ordering == Some(Ordering::Less),
                TableColumnRequirement::ConstantOrDecreasing => {
                    matches!(ordering, Some(Ordering::Less | Ordering::Equal))
                }
                TableColumnRequirement::Constant => ordering == Some(Ordering::Equal),
            };
            if !valid {
                let source = source_for_cell(row, column);
                let span = Span::new(0, source.as_str().chars().count());
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        failed_key,
                    )
                    .with_param("column", key)
                    .with_param("row", row.saturating_add(1).to_string())
                    .with_param("previous", previous.to_string())
                    .with_param("current", current.to_string())
                    .with_extra_detail(underline_string(source, &SpanSet::from_span(span)))
                    .build(),
                );
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Evaluates all cells in a [`TableInputData`] and returns the resulting rows of `f64` values.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn evaluate_table_expression(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    table: &TableInputData,
) -> Result<Vec<Vec<f64>>, MessageCollector> {
    let parameter = table.parameter();
    if !parameter.as_str().is_empty() {
        let parameter_source = ShareableString::from(parameter.as_str().to_string());
        let parameter_span = Span::new(0, parameter.as_str().chars().count());
        let referenced = lookup_variable(
            computed_data,
            parameter.as_str(),
            &parameter_source,
            parameter_span,
        )?;
        let referenced = match referenced {
            ComputedItem::TableWithUnits(referenced_table) => {
                ComputedItem::Table(referenced_table.into_table())
            }
            other @ (ComputedItem::Boolean(_)
            | ComputedItem::Integer(_)
            | ComputedItem::Float(_)
            | ComputedItem::FloatWithUnit { .. }
            | ComputedItem::String(_)
            | ComputedItem::Identifier(_)
            | ComputedItem::Path(_)
            | ComputedItem::Table(_)
            | ComputedItem::Unit(_)) => other,
        };
        return match referenced {
            ComputedItem::Table(referenced_table) => {
                let referenced_table = &referenced_table;
                let table_definition = table.definition();
                if table_definition.count() != referenced_table.keys().len() {
                    return Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_table_column_count_mismatch",
                    )
                    .with_param("parameter", parameter.to_string())
                    .with_param("actual", referenced_table.keys().len().to_string())
                    .with_param("expected", table.definition().count().to_string())
                    .with_extra_detail(underline_string(
                        parameter_source,
                        &SpanSet::from_span(parameter_span),
                    ))
                    .build()
                    .into());
                }

                let mut errors = MessageCollector::new();

                let mut converted_rows = Vec::with_capacity(referenced_table.row_count());
                for row in referenced_table.rows() {
                    let mut converted_row = Vec::with_capacity(row.len());
                    for (j, data) in row.iter().enumerate() {
                        let Some(column_definition) = table_definition.get_by_index(j) else {
                            errors.push(
                                MessageBuilder::new(
                                    MessageLevel::Error,
                                    MessageCategory::ExpressionEvaluation,
                                    "expression_engine_evaluation_table_missing_column_definition",
                                )
                                .with_param("parameter", parameter.to_string())
                                .with_param("index", j.to_string())
                                .with_extra_detail(underline_string(
                                    parameter_source.clone(),
                                    &SpanSet::from_span(parameter_span),
                                ))
                                .build(),
                            );
                            continue;
                        };
                        let data = canonicalize_f64(*data);
                        if let Some(violation) =
                            number_constraint_violation(data, &column_definition.constraint())
                        {
                            errors.push(constraint_violation_error(
                                violation,
                                &data,
                                Some(column_definition.description()),
                                &parameter_source,
                                parameter_span,
                            ));
                        }
                        converted_row.push(data);
                    }
                    converted_rows.push(converted_row);
                }

                if !errors.is_empty() {
                    return Err(errors);
                }

                validate_table_column_requirements(
                    &converted_rows,
                    table_definition
                        .column_requirements()
                        .map(|(key, requirement)| (key.as_str(), requirement)),
                    |_, _| parameter_source.clone(),
                )?;
                Ok(converted_rows)
            }
            other @ (ComputedItem::Boolean(_)
            | ComputedItem::Integer(_)
            | ComputedItem::Float(_)
            | ComputedItem::FloatWithUnit { .. }
            | ComputedItem::String(_)
            | ComputedItem::Identifier(_)
            | ComputedItem::Path(_)
            | ComputedItem::TableWithUnits(_)
            | ComputedItem::Unit(_)) => Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_expected_table_parameter",
            )
            .with_param("parameter", parameter.to_string())
            .with_param("actual", other.describe())
            .with_extra_detail(underline_string(
                parameter_source,
                &SpanSet::from_span(parameter_span),
            ))
            .build()
            .into()),
        };
    }

    let definition = table.definition();

    let mut evaluated_rows = Vec::new();

    for row in table.data() {
        let mut evaluated_row = Vec::new();
        for (i, basic_data) in row.iter().enumerate() {
            let Some(number_definition) = definition.get_by_index(i) else {
                let cell_source = ShareableString::from(basic_data.as_str().to_string());
                let cell_span = Span::new(0, basic_data.as_str().chars().count());
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_cell_missing_column_definition",
                )
                .with_param("index", i.to_string())
                .with_extra_detail(underline_string(
                    cell_source,
                    &SpanSet::from_span(cell_span),
                ))
                .build()
                .into());
            };

            let basic_input_data =
                BasicInputData::new(Number(number_definition.clone()), basic_data.clone());

            // Plain number cells are never adjusted, so they cannot produce warnings.
            match evaluate_basic_expression(computed_data, functions, &basic_input_data) {
                Ok((ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, .. }, _)) => {
                    evaluated_row.push(canonicalize_f64(value));
                }
                Ok((other, _)) => {
                    let cell_source = ShareableString::from(basic_data.as_str().to_string());
                    let cell_span = Span::new(0, basic_data.as_str().chars().count());
                    return Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_expected_table_cell_number",
                    )
                    .with_param("actual", other.describe())
                    .with_extra_detail(underline_string(
                        cell_source,
                        &SpanSet::from_span(cell_span),
                    ))
                    .build()
                    .into());
                }
                Err(e) => {
                    return Err(e.into());
                }
            }
        }
        evaluated_rows.push(evaluated_row);
    }
    validate_table_column_requirements(
        &evaluated_rows,
        definition
            .column_requirements()
            .map(|(key, requirement)| (key.as_str(), requirement)),
        |row, column| {
            table
                .data()
                .get(row)
                .and_then(|row| row.get(column))
                .cloned()
                .unwrap_or_default()
        },
    )?;
    Ok(evaluated_rows)
}

/// Evaluates all cells in a [`TableWithUnitsInputData`] and returns the resulting rows of `f64` values.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn evaluate_table_with_units_expression(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    table: &TableWithUnitsInputData,
) -> Result<(Vec<Vec<f64>>, MessageCollector), MessageCollector> {
    let mut warnings = MessageCollector::new();
    let parameter = table.parameter();
    if !parameter.as_str().is_empty() {
        let parameter_source = ShareableString::from(parameter.as_str().to_string());
        let parameter_span = Span::new(0, parameter.as_str().chars().count());
        let referenced = lookup_variable(
            computed_data,
            parameter.as_str(),
            &parameter_source,
            parameter_span,
        )?;

        let (referenced_table, source_units) = match referenced {
            ComputedItem::Table(referenced_table) => (referenced_table, None),
            ComputedItem::TableWithUnits(referenced_table) => {
                let (referenced_table, units) = referenced_table.into_table_and_units();
                (referenced_table, Some(units))
            }
            other @ (ComputedItem::Boolean(_)
            | ComputedItem::Integer(_)
            | ComputedItem::Float(_)
            | ComputedItem::FloatWithUnit { .. }
            | ComputedItem::String(_)
            | ComputedItem::Identifier(_)
            | ComputedItem::Path(_)
            | ComputedItem::Unit(_)) => {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_expected_table_parameter",
                )
                .with_param("parameter", parameter.to_string())
                .with_param("actual", other.describe())
                .with_extra_detail(underline_string(
                    parameter_source,
                    &SpanSet::from_span(parameter_span),
                ))
                .build()
                .into());
            }
        };

        let table_definition = table.definition();
        if table_definition.count() != referenced_table.keys().len() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_table_column_count_mismatch",
            )
            .with_param("parameter", parameter.to_string())
            .with_param("actual", referenced_table.keys().len().to_string())
            .with_param("expected", table.definition().count().to_string())
            .with_extra_detail(underline_string(
                parameter_source,
                &SpanSet::from_span(parameter_span),
            ))
            .build()
            .into());
        }
        if let Some(units) = &source_units
            && units.len() != referenced_table.column_count()
        {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_table_unit_count_mismatch",
            )
            .with_param("parameter", parameter.to_string())
            .with_param("actual", units.len().to_string())
            .with_param("expected", referenced_table.column_count().to_string())
            .with_extra_detail(underline_string(
                parameter_source,
                &SpanSet::from_span(parameter_span),
            ))
            .build()
            .into());
        }
        let mut errors = MessageCollector::new();

        let mut converted_rows = Vec::with_capacity(referenced_table.row_count());
        for row in referenced_table.rows() {
            let mut converted_row = Vec::with_capacity(row.len());
            for (j, data) in row.iter().enumerate() {
                let Some(column_definition) = table_definition.get_by_index(j) else {
                    errors.push(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::ExpressionEvaluation,
                            "expression_engine_evaluation_table_missing_column_definition",
                        )
                        .with_param("parameter", parameter.to_string())
                        .with_param("index", j.to_string())
                        .with_extra_detail(underline_string(
                            parameter_source.clone(),
                            &SpanSet::from_span(parameter_span),
                        ))
                        .build(),
                    );
                    continue;
                };
                let source_unit = source_units
                    .as_ref()
                    .and_then(|units| units.get(j))
                    .copied()
                    .unwrap_or(UnitId::None);
                let result_unit = column_definition.preferred_units();
                let converted = match convert(*data, source_unit, result_unit) {
                    Ok(value) => value,
                    Err(error) => {
                        errors.push(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::ExpressionEvaluation,
                                "expression_engine_evaluation_table_unit_conversion_failed",
                            )
                            .with_param("parameter", parameter.to_string())
                            .with_param("column", column_definition.description())
                            .with_param("source_unit", source_unit.string_id())
                            .with_param(
                                "target_unit",
                                column_definition.preferred_units().string_id().to_string(),
                            )
                            .with_param("error", error)
                            .with_extra_detail(underline_string(
                                parameter_source.clone(),
                                &SpanSet::from_span(parameter_span),
                            ))
                            .build(),
                        );
                        continue;
                    }
                };
                match constrain_number_with_units(
                    *data,
                    source_unit,
                    converted,
                    column_definition,
                    true,
                    &parameter_source,
                    parameter_span,
                ) {
                    Ok((value, warning)) => {
                        converted_row.push(value);
                        warnings.extend(warning);
                    }
                    Err(error) => errors.push(error),
                }
            }
            converted_rows.push(converted_row);
        }

        if !errors.is_empty() {
            errors.extend(warnings);
            return Err(errors);
        }

        if let Err(mut errors) = validate_table_column_requirements(
            &converted_rows,
            table_definition
                .column_requirements()
                .map(|(key, requirement)| (key.as_str(), requirement)),
            |_, _| parameter_source.clone(),
        ) {
            errors.extend(warnings);
            return Err(errors);
        }
        return Ok((converted_rows, warnings));
    }

    let definition = table.definition();

    let mut evaluated_rows = Vec::new();

    for row in table.data() {
        let mut evaluated_row = Vec::new();
        let units = table.units();

        for (i, basic_data) in row.iter().enumerate() {
            let Some(number_definition) = definition.get_by_index(i) else {
                let cell_source = ShareableString::from(basic_data.as_str().to_string());
                let cell_span = Span::new(0, basic_data.as_str().chars().count());
                let mut errors: MessageCollector = MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_cell_missing_column_definition",
                )
                .with_param("index", i.to_string())
                .with_extra_detail(underline_string(
                    cell_source,
                    &SpanSet::from_span(cell_span),
                ))
                .build()
                .into();
                errors.extend(warnings);
                return Err(errors);
            };
            let Some(unit) = units.get(i) else {
                let cell_source = ShareableString::from(basic_data.as_str().to_string());
                let cell_span = Span::new(0, basic_data.as_str().chars().count());
                let mut errors: MessageCollector = MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::ExpressionEvaluation,
                    "expression_engine_evaluation_table_cell_missing_unit",
                )
                .with_param("index", i.to_string())
                .with_extra_detail(underline_string(
                    cell_source,
                    &SpanSet::from_span(cell_span),
                ))
                .build()
                .into();
                errors.extend(warnings);
                return Err(errors);
            };

            let basic_input_data = BasicInputWithUnitsData::new(
                NumberWithUnits(number_definition.clone()),
                basic_data.clone(),
                unit.clone(),
            );

            match evaluate_number_with_units_expression(
                computed_data,
                functions,
                &basic_input_data,
                true,
            ) {
                Ok((
                    ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, unit: _ },
                    warning,
                )) => {
                    evaluated_row.push(value);
                    warnings.extend(warning);
                }
                Ok((other, _)) => {
                    let cell_source = ShareableString::from(basic_data.as_str().to_string());
                    let cell_span = Span::new(0, basic_data.as_str().chars().count());
                    let mut errors: MessageCollector = MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_expected_table_cell_number",
                    )
                    .with_param("actual", other.describe())
                    .with_extra_detail(underline_string(
                        cell_source,
                        &SpanSet::from_span(cell_span),
                    ))
                    .build()
                    .into();
                    errors.extend(warnings);
                    return Err(errors);
                }
                Err(e) => {
                    let mut errors: MessageCollector = e.into();
                    errors.extend(warnings);
                    return Err(errors);
                }
            }
        }
        evaluated_rows.push(evaluated_row);
    }
    if let Err(mut errors) = validate_table_column_requirements(
        &evaluated_rows,
        definition
            .column_requirements()
            .map(|(key, requirement)| (key.as_str(), requirement)),
        |row, column| {
            table
                .data()
                .get(row)
                .and_then(|row| row.get(column))
                .cloned()
                .unwrap_or_default()
        },
    ) {
        errors.extend(warnings);
        return Err(errors);
    }
    Ok((evaluated_rows, warnings))
}

/// Evaluates the given input data against the provided computed data, returning the computed values
/// for every item that succeeded along with all errors and warnings encountered during evaluation.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub(crate) fn evaluator(
    computed_data: &BTreeMap<ShareableString, ComputedItem>,
    functions: &FunctionDefinitions,
    input_data: &BTreeMap<ShareableString, ObjectItemInputData>,
) -> (BTreeMap<ShareableString, ComputedItem>, MessageCollector) {
    let mut result = BTreeMap::new();
    let mut all_messages = MessageCollector::new();

    for (key, data) in input_data {
        let mut messages = MessageCollector::new();
        match data {
            ObjectItemInputData::Basic(basic_data) => {
                match evaluate_basic_expression(computed_data, functions, basic_data) {
                    Ok((computed_item, warning)) => {
                        result.insert(key.clone(), computed_item);
                        messages.extend(warning);
                    }
                    Err(e) => {
                        messages.push(e);
                    }
                }
            }
            ObjectItemInputData::BasicWithUnits(basic_with_units_data) => {
                match evaluate_number_with_units_expression(
                    computed_data,
                    functions,
                    basic_with_units_data,
                    false,
                ) {
                    Ok((computed_item, warning)) => {
                        result.insert(key.clone(), computed_item);
                        messages.extend(warning);
                    }
                    Err(e) => {
                        messages.push(e);
                    }
                }
            }
            ObjectItemInputData::Table(table_data) => {
                // For table data, we need to evaluate the expression for each row.
                let keys = table_data
                    .definition()
                    .keys()
                    .map(ShareableString::from)
                    .collect();
                match evaluate_table_expression(computed_data, functions, table_data) {
                    Ok(evaluated_table) => {
                        result.insert(
                            key.clone(),
                            ComputedItem::Table(ComputedTable::new(keys, evaluated_table)),
                        );
                    }
                    Err(e) => {
                        messages.extend(e);
                    }
                }
            }
            ObjectItemInputData::TableWithUnits(table_data) => {
                // For table data, we need to evaluate the expression for each row.
                let keys = table_data
                    .definition()
                    .keys()
                    .map(ShareableString::from)
                    .collect::<Vec<_>>();
                let units: Vec<UnitId> = table_data
                    .definition()
                    .iter()
                    .map(|(_, definition)| definition.preferred_units())
                    .collect();
                match evaluate_table_with_units_expression(computed_data, functions, table_data) {
                    Ok((evaluated_table, warnings)) => {
                        messages.extend(warnings);
                        let computed_table = if units.iter().all(|unit| *unit == UnitId::None) {
                            ComputedItem::Table(ComputedTable::new(keys, evaluated_table))
                        } else {
                            ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                                keys,
                                units,
                                evaluated_table,
                            ))
                        };
                        result.insert(key.clone(), computed_table);
                    }
                    Err(e) => {
                        messages.extend(e);
                    }
                }
            }
        }
        let item_path = Path::new(key.clone());
        all_messages.extend(
            messages
                .into_iter()
                .map(|message| scope_item_path(message, &item_path)),
        );
    }

    debug_assert_eq!(
        all_messages.has_errors(),
        result.len() != input_data.len(),
        "every input item must produce either a computed value or an error",
    );
    (result, all_messages)
}

/// Prefixes `message`'s item path with `item_path`, the item that produced it.
fn scope_item_path(message: Message, item_path: &Path) -> Message {
    let mut scoped = item_path.clone();
    if let Some(path) = message.item_path() {
        scoped = scoped.with_segment(path.object_key().clone());
        for segment in path.segments() {
            scoped = scoped.with_segment(segment.clone());
        }
    }
    message.into_builder().with_item_path(scoped).build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use hrafnix_datastore::prelude::*;
    use hrafnix_message::message::MessageLevel;
    use std::ops::AddAssign;

    fn message_key(message: &Message) -> &str {
        message.translate_data().message_key().as_str()
    }

    fn assert_non_finite_expression_is_rejected(expression: &str, functions: &FunctionDefinitions) {
        let source = ShareableString::from(expression);
        let expression = string_to_expression(&source).expect("expression should parse");
        let result = evaluate_expression(&BTreeMap::new(), functions, &source, expression);

        assert!(
            result.is_err_and(|error| message_key(&error)
                == "expression_engine_evaluation_floating_point_not_finite"),
            "{source} should reject a non-finite result"
        );
    }

    #[test]
    fn rejects_non_finite_float_results() {
        let functions =
            crate::evaluation::expression::function_definitions_default::default_function_definitions();

        for expression in [
            "1e308 * 1e308",
            "(-1.0) ^ 0.5",
            "sqrt(-1.0)",
            "log(0.0)",
            "exp(1000.0)",
        ] {
            assert_non_finite_expression_is_rejected(expression, &functions);
        }
    }

    #[test]
    fn rejects_non_finite_computed_values_and_custom_function_results() {
        let source = ShareableString::from("value");
        let expression = string_to_expression(&source).expect("expression should parse");
        let computed_data = BTreeMap::from([(
            ShareableString::from("value"),
            ComputedItem::Float(f64::NAN),
        )]);
        assert!(
            evaluate_expression(
                &computed_data,
                &FunctionDefinitions::new(),
                &source,
                expression
            )
            .is_err()
        );

        let source = ShareableString::from("not_finite()");
        let expression = string_to_expression(&source).expect("expression should parse");
        let functions = FunctionDefinitions::new().with(FunctionDefinition::new(
            store_key!("not_finite"),
            "returns an invalid float",
            ArgumentCount::Exact { count: 0 },
            |_| Ok(ComputedItem::Float(f64::NAN)),
        ));
        assert!(evaluate_expression(&BTreeMap::new(), &functions, &source, expression).is_err());
    }

    fn create_number_basic_input_data(value: &str) -> ObjectItemInputData {
        let definition = Number(NumberDefinition::new("Test Number"));
        let data = ShareableString::from(value.to_string());
        ObjectItemInputData::Basic(BasicInputData::new(definition, data))
    }

    fn create_number_with_units_input_data(
        value: &str,
        units: &str,
        preferred_units: UnitId,
    ) -> ObjectItemInputData {
        let definition = NumberWithUnits(NumberWithUnitsDefinition::new(
            "Test Number With Units",
            preferred_units,
        ));
        ObjectItemInputData::BasicWithUnits(BasicInputWithUnitsData::new(
            definition,
            value.into(),
            units.into(),
        ))
    }

    fn check_number_float(computed_item: &ComputedItem, expected_value: f64) {
        match computed_item {
            ComputedItem::Float(value) => assert_eq!(*value, expected_value),
            ComputedItem::Boolean(_)
            | ComputedItem::Integer(_)
            | ComputedItem::FloatWithUnit { .. }
            | ComputedItem::String(_)
            | ComputedItem::Identifier(_)
            | ComputedItem::Path(_)
            | ComputedItem::Table(_)
            | ComputedItem::TableWithUnits(_)
            | ComputedItem::Unit(_) => panic!("Expected a numeric computed item"),
        }
    }

    fn create_integer_basic_input_data(value: &str) -> ObjectItemInputData {
        let definition = Integer(IntegerDefinition::new("Test Integer"));
        let data = ShareableString::from(value.to_string());
        ObjectItemInputData::Basic(BasicInputData::new(definition, data))
    }

    fn check_number_integer(computed_item: &ComputedItem, expected_value: i64) {
        match computed_item {
            ComputedItem::Integer(value) => assert_eq!(*value, expected_value),
            _ => panic!("Expected a numeric computed item"),
        }
    }

    fn create_boolean_basic_input_data(value: &str) -> ObjectItemInputData {
        let definition = Boolean(BooleanDefinition::new("Test Boolean"));
        let data = ShareableString::from(value.to_string());
        ObjectItemInputData::Basic(BasicInputData::new(definition, data))
    }

    fn check_boolean(computed_item: &ComputedItem, expected_value: bool) {
        match computed_item {
            ComputedItem::Boolean(value) => assert_eq!(*value, expected_value),
            _ => panic!("Expected a boolean computed item"),
        }
    }

    #[test]
    fn unit_definition_evaluates_to_a_typed_unit() {
        let definition = UnitDefinition::new("Length", hrafnix_units::UnitFamilyId::Length);
        let functions = FunctionDefinitions::new();
        let computed_data = BTreeMap::new();

        let bare_unit = BasicInputData::new(Unit(definition.clone()), "u_length_meter".into());
        assert_eq!(
            evaluate_basic_expression(&computed_data, &functions, &bare_unit),
            Ok((ComputedItem::Unit(UnitId::Length_Meter), None))
        );

        let quoted_unit = BasicInputData::new(Unit(definition), "\"u_length_foot\"".into());
        assert_eq!(
            evaluate_basic_expression(&computed_data, &functions, &quoted_unit),
            Ok((ComputedItem::Unit(UnitId::Length_Foot), None))
        );
    }

    #[test]
    fn unit_definition_rejects_a_unit_from_another_family() {
        let definition = UnitDefinition::new("Length", hrafnix_units::UnitFamilyId::Length);
        let source = ShareableString::from("selected_unit");

        let result = validate_unit_value(
            &definition,
            &ComputedItem::Unit(UnitId::Time_Second),
            &source,
            Span::new(0, source.as_str().chars().count()),
        );

        assert!(result.is_err());
    }

    #[test]
    fn empty_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::new();
        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(result.is_empty());
        assert!(errors.is_empty());
    }

    #[test]
    fn boolean_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([("x".into(), create_boolean_basic_input_data("true"))]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_boolean(&result["x"], true);
    }

    #[test]
    fn boolean_expression_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([(
            "x".into(),
            create_boolean_basic_input_data("true && false || true"),
        )]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_boolean(&result["x"], true);
    }

    #[test]
    fn multiple_boolean_expression_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([
            ("a".into(), create_boolean_basic_input_data("true && false")),
            ("b".into(), create_boolean_basic_input_data("true || false")),
            ("c".into(), create_boolean_basic_input_data("!true")),
            ("d".into(), create_boolean_basic_input_data("!false")),
            ("e".into(), create_boolean_basic_input_data("true == false")),
            ("f".into(), create_boolean_basic_input_data("true != false")),
        ]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_boolean(&result["a"], false);
        check_boolean(&result["b"], true);
        check_boolean(&result["c"], false);
        check_boolean(&result["d"], true);
        check_boolean(&result["e"], false);
        check_boolean(&result["f"], true);
    }

    #[test]
    fn integer_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([("x".into(), create_integer_basic_input_data("42"))]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_number_integer(&result["x"], 42);
    }

    #[test]
    fn integer_expression_test() {
        let computed_data = BTreeMap::new();
        let input_data =
            BTreeMap::from([("x".into(), create_integer_basic_input_data("1 + 2 * 3"))]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_number_integer(&result["x"], 7);
    }

    #[test]
    fn multiple_integer_expression_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([
            ("a".into(), create_integer_basic_input_data("1 + 2")),
            ("b".into(), create_integer_basic_input_data("1 - 2")),
            ("c".into(), create_integer_basic_input_data("1 * 2")),
            ("d".into(), create_integer_basic_input_data("1 / 2")),
            ("e".into(), create_integer_basic_input_data("1 % 2")),
            ("f".into(), create_integer_basic_input_data("1 ^ 2")),
            ("h".into(), create_integer_basic_input_data("-1 + 2")),
            (
                "g".into(),
                create_integer_basic_input_data("1 + 2 * 3 - 4 / 5 ^ 6"),
            ),
            ("i".into(), create_integer_basic_input_data("-(1 + 2)")),
            ("j".into(), create_integer_basic_input_data("--1")),
        ]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_number_integer(&result["a"], 3);
        check_number_integer(&result["b"], -1);
        check_number_integer(&result["c"], 2);
        check_number_integer(&result["d"], 0);
        check_number_integer(&result["e"], 1);
        check_number_integer(&result["f"], 1);
        check_number_integer(&result["g"], 7);
        check_number_integer(&result["h"], 1);
        check_number_integer(&result["i"], -3);
        check_number_integer(&result["j"], 1);
    }

    #[test]
    fn integer_power_overflow_returns_an_error() {
        let input_data = BTreeMap::from([("x".into(), create_integer_basic_input_data("2 ^ 63"))]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(result.is_empty());
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_integer_overflow"
        );
    }

    #[test]
    fn float_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([("x".into(), create_number_basic_input_data("42.0"))]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_number_float(&result["x"], 42.0);
    }

    #[test]
    fn float_literals_normalize_negative_zero_bits() {
        let input_data = BTreeMap::from([("x".into(), create_number_basic_input_data("-0.0"))]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        match result.get("x") {
            Some(ComputedItem::Float(value)) => assert_eq!(value.to_bits(), 0.0_f64.to_bits()),
            other => panic!("expected normalized float output, got {other:?}"),
        }
    }

    #[test]
    fn exact_float_expressions_preserve_expected_bits() {
        let input_data =
            BTreeMap::from([("x".into(), create_number_basic_input_data("1.5 + 2.25"))]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        match result.get("x") {
            Some(ComputedItem::Float(value)) => assert_eq!(value.to_bits(), 3.75_f64.to_bits()),
            other => panic!("expected exact float output, got {other:?}"),
        }
    }

    #[test]
    fn number_with_units_converts_float_to_preferred_units() {
        let input_data = BTreeMap::from([(
            "distance".into(),
            create_number_with_units_input_data("1.0", "u_length_meter", UnitId::Length_Foot),
        )]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        match result.get("distance") {
            Some(ComputedItem::FloatWithUnit { value, unit }) => {
                assert!((*value - 3.280_839_895_013_123).abs() < f64::EPSILON);
                assert_eq!(*unit, UnitId::Length_Foot);
            }
            other => panic!("expected converted float with unit, got {other:?}"),
        }
    }

    #[test]
    fn number_with_units_converts_negative_float_literal_to_preferred_units() {
        let input_data = BTreeMap::from([(
            "temperature".into(),
            create_number_with_units_input_data(
                "-1.0",
                "u_temperature_celsius",
                UnitId::Temperature_Fahrenheit,
            ),
        )]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        assert_eq!(
            result.get("temperature"),
            Some(&ComputedItem::FloatWithUnit {
                value: 30.2,
                unit: UnitId::Temperature_Fahrenheit,
            })
        );
    }

    #[test]
    fn numeric_operation_drops_units() {
        let input_data = BTreeMap::from([(
            "distance".into(),
            create_number_with_units_input_data(
                "1.0 + 1.0",
                "u_length_meter",
                UnitId::Length_Meter,
            ),
        )]);
        let computed_data = BTreeMap::from([
            (
                "left".into(),
                ComputedItem::FloatWithUnit {
                    value: 2.0,
                    unit: UnitId::Length_Meter,
                },
            ),
            (
                "right".into(),
                ComputedItem::FloatWithUnit {
                    value: 4.0,
                    unit: UnitId::Time_Second,
                },
            ),
        ]);
        let operation_input = BTreeMap::from([(
            "speed".into(),
            create_number_basic_input_data("left / right"),
        )]);

        let (distance, distance_errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);
        assert!(distance_errors.is_empty());
        assert_eq!(
            distance.get("distance"),
            Some(&ComputedItem::FloatWithUnit {
                value: 2.0,
                unit: UnitId::Length_Meter,
            })
        );

        let (result, errors) = evaluator(
            &computed_data,
            &FunctionDefinitions::new(),
            &operation_input,
        );
        assert!(errors.is_empty());
        assert_eq!(result.get("speed"), Some(&ComputedItem::Float(0.5)));
    }

    #[test]
    fn unitless_reference_cannot_be_converted_to_a_unit() {
        let computed_data = BTreeMap::from([("unitless".into(), ComputedItem::Float(2.0))]);
        let input_data = BTreeMap::from([(
            "distance".into(),
            create_number_with_units_input_data("unitless", "u_length_meter", UnitId::Length_Meter),
        )]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

        assert!(result.is_empty());
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_unit_conversion_failed"
        );
    }

    #[test]
    fn float_expression_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([(
            "x".into(),
            create_number_basic_input_data("1.0 + 2.0 * 3.0"),
        )]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_number_float(&result["x"], 7.0);
    }

    #[test]
    fn multiple_float_expression_test() {
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([
            ("a".into(), create_number_basic_input_data("1.0 + 2.0")),
            ("b".into(), create_number_basic_input_data("1.0 - 2.0")),
            ("c".into(), create_number_basic_input_data("1.0 * 2.0")),
            ("d".into(), create_number_basic_input_data("1.0 / 2.0")),
            ("e".into(), create_number_basic_input_data("1.0 % 2.0")),
            ("f".into(), create_number_basic_input_data("1.0 ^ 2.0")),
            (
                "g".into(),
                create_number_basic_input_data("1.0 + 2.0 * 3.0 - 4.0 / 5.0 ^ 6.0"),
            ),
            ("h".into(), create_number_basic_input_data("-1.0 + 2.0")),
            ("i".into(), create_number_basic_input_data("-(1.0 + 2.0)")),
            ("j".into(), create_number_basic_input_data("--1.0")),
        ]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(!result.is_empty());
        assert!(errors.is_empty());

        check_number_float(&result["a"], 3.0);
        check_number_float(&result["b"], -1.0);
        check_number_float(&result["c"], 2.0);
        check_number_float(&result["d"], 0.5);
        check_number_float(&result["e"], 1.0);
        check_number_float(&result["f"], 1.0);
        check_number_float(&result["g"], 6.999744);
        check_number_float(&result["h"], 1.0);
        check_number_float(&result["i"], -3.0);
        check_number_float(&result["j"], 1.0);
    }

    fn create_table_computed_item(rows: Vec<Vec<(&str, f64)>>) -> ComputedItem {
        let keys = rows
            .first()
            .map(|row| {
                row.iter()
                    .map(|(key, _)| ShareableString::from(*key))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let table_rows = rows
            .into_iter()
            .map(|row| row.into_iter().map(|(_, value)| value).collect())
            .collect();
        ComputedItem::Table(ComputedTable::new(keys, table_rows))
    }

    #[test]
    fn index_out_of_bounds_test() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 1.0)]]),
        )]);

        let source = ShareableString::from("t[5]");
        let expression = string_to_expression(&source).unwrap();
        assert!(
            evaluate_expression(
                &computed_data,
                &FunctionDefinitions::new(),
                &source,
                expression
            )
            .is_err()
        );
    }

    #[test]
    fn field_access_via_bracket_indexing_test() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 3.5)]]),
        )]);
        let source = ShareableString::from("t[0][col]");
        let expression = string_to_expression(&source).unwrap();

        let result = evaluate_expression(
            &computed_data,
            &FunctionDefinitions::new(),
            &source,
            expression,
        )
        .unwrap();

        check_number_float(&result, 3.5);
    }

    #[test]
    fn field_access_on_table_with_units_preserves_column_unit() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                vec!["length".into()],
                vec![UnitId::Length_Meter],
                vec![vec![3.5]],
            )),
        )]);
        let source = ShareableString::from("t[0][length]");
        let expression = string_to_expression(&source).unwrap();

        let result = evaluate_expression(
            &computed_data,
            &FunctionDefinitions::new(),
            &source,
            expression,
        )
        .unwrap();

        assert_eq!(
            result,
            ComputedItem::FloatWithUnit {
                value: 3.5,
                unit: UnitId::Length_Meter,
            }
        );
    }

    #[test]
    fn field_access_missing_field_test() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 3.5)]]),
        )]);

        let source = ShareableString::from("t[0][missing]");
        let expression = string_to_expression(&source).unwrap();
        assert!(
            evaluate_expression(
                &computed_data,
                &FunctionDefinitions::new(),
                &source,
                expression
            )
            .is_err()
        );
    }

    #[test]
    fn quoted_string_literal_evaluates_to_its_contents_without_variable_lookup() {
        // Unlike a bare atom, a quoted string is never looked up in `computed_data`, even if a
        // variable with a matching name exists.
        let computed_data = BTreeMap::from([("hello".into(), ComputedItem::Integer(1))]);
        let source = ShareableString::from("\"hello\"");
        let expression = string_to_expression(&source).unwrap();

        let result = evaluate_expression(
            &computed_data,
            &FunctionDefinitions::new(),
            &source,
            expression,
        )
        .unwrap();

        assert_eq!(result, ComputedItem::String(ShareableString::from("hello")));
    }

    #[test]
    fn quoted_string_used_as_field_index_is_a_literal_field_name() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 3.5)]]),
        )]);
        let source = ShareableString::from("t[0][\"col\"]");
        let expression = string_to_expression(&source).unwrap();

        let result = evaluate_expression(
            &computed_data,
            &FunctionDefinitions::new(),
            &source,
            expression,
        )
        .unwrap();

        check_number_float(&result, 3.5);
    }

    #[test]
    fn field_access_on_multi_row_table_test() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 1.0)], vec![("col", 2.0)]]),
        )]);

        let source = ShareableString::from("t[col]");
        let expression = string_to_expression(&source).unwrap();
        assert!(
            evaluate_expression(
                &computed_data,
                &FunctionDefinitions::new(),
                &source,
                expression
            )
            .is_err()
        );
    }

    #[test]
    fn field_access_and_index_via_evaluator_test() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 1.0)], vec![("col", 9.0)]]),
        )]);
        let input_data =
            BTreeMap::from([("x".into(), create_number_basic_input_data("t[1][col]"))]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(errors.is_empty());

        check_number_float(&result["x"], 9.0);
    }

    #[test]
    fn index_index_via_evaluator_test() {
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("col", 1.0)], vec![("col", 9.0)]]),
        )]);
        let input_data =
            BTreeMap::from([("x".into(), create_number_basic_input_data("t[1][col]"))]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(errors.is_empty());

        check_number_float(&result["x"], 9.0);
    }

    #[test]
    fn map_key_entry_index_index_test() {
        // A map-style variable stored under the key "map[key][entry]" holding a table.
        // The expression `map[key][entry][row][col]` should first resolve the map key,
        // then index into the resulting table using the remaining two indices.
        let computed_data = BTreeMap::from([(
            "map[key][entry]".into(),
            create_table_computed_item(vec![vec![("col", 1.0)], vec![("col", 9.0)]]),
        )]);

        let source = ShareableString::from("map[key][entry][1][col]");
        let expression = string_to_expression(&source).unwrap();
        let result = evaluate_expression(
            &computed_data,
            &FunctionDefinitions::new(),
            &source,
            expression,
        )
        .unwrap();

        check_number_float(&result, 9.0);
    }

    /// A helper that sums numeric arguments (Integer or Float) into a Float.
    fn sum_function(args: &[ComputedItem]) -> Result<ComputedItem, Message> {
        let mut total = 0.0;
        for arg in args {
            match arg {
                ComputedItem::Float(v) => total.add_assign(v),
                ComputedItem::Integer(v) => total.add_assign(*v as f64),
                other => {
                    return Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_sum_requires_numeric_arguments",
                    )
                    .with_param("actual", format!("{other:?}"))
                    .build());
                }
            }
        }
        Ok(ComputedItem::Float(total))
    }

    /// A function with no arguments that always returns the float value of `42.0`.
    fn constant_function(_args: &[ComputedItem]) -> Result<ComputedItem, Message> {
        Ok(ComputedItem::Float(42.0))
    }

    #[test]
    fn function_call_with_no_arguments_test() {
        let functions = FunctionDefinitions::new().with(FunctionDefinition::new(
            store_key!("constant"),
            "returns 42",
            ArgumentCount::Unbounded,
            constant_function,
        ));
        let input_data =
            BTreeMap::from([("x".into(), create_number_basic_input_data("constant()"))]);

        let (result, errors) = evaluator(&BTreeMap::new(), &functions, &input_data);
        assert!(errors.is_empty());
        match result.get("x") {
            Some(ComputedItem::Float(v)) => assert_eq!(*v, 42.0),
            other => panic!("expected float 42.0, got {other:?}"),
        }
    }

    #[test]
    fn function_call_with_arguments_test() {
        let functions = FunctionDefinitions::new().with(FunctionDefinition::new(
            store_key!("sum"),
            "sums its arguments",
            ArgumentCount::Unbounded,
            sum_function,
        ));
        let input_data = BTreeMap::from([(
            "x".into(),
            create_number_basic_input_data("sum(1.0, 2.0, 3.5)"),
        )]);

        let (result, errors) = evaluator(&BTreeMap::new(), &functions, &input_data);
        assert!(errors.is_empty());
        check_number_float(&result["x"], 6.5);
    }

    #[test]
    fn function_call_with_variable_arguments_test() {
        let functions = FunctionDefinitions::new().with(FunctionDefinition::new(
            store_key!("sum"),
            "sums its arguments",
            ArgumentCount::Unbounded,
            sum_function,
        ));
        let computed_data = BTreeMap::from([("a".into(), ComputedItem::Float(1.5))]);
        let input_data =
            BTreeMap::from([("x".into(), create_number_basic_input_data("sum(a, 2.0)"))]);

        let (result, errors) = evaluator(&computed_data, &functions, &input_data);
        assert!(errors.is_empty());
        check_number_float(&result["x"], 3.5);
    }

    #[test]
    fn nested_function_calls_test() {
        let functions = FunctionDefinitions::new().with(FunctionDefinition::new(
            store_key!("sum"),
            "sums its arguments",
            ArgumentCount::Unbounded,
            sum_function,
        ));
        let input_data = BTreeMap::from([(
            "x".into(),
            create_number_basic_input_data("sum(sum(1.0, 2.0), sum(3.0, 4.0))"),
        )]);

        let (result, errors) = evaluator(&BTreeMap::new(), &functions, &input_data);
        assert!(errors.is_empty());
        check_number_float(&result["x"], 10.0);
    }

    #[test]
    fn function_call_combined_with_operators_test() {
        let functions = FunctionDefinitions::new().with(FunctionDefinition::new(
            store_key!("sum"),
            "sums its arguments",
            ArgumentCount::Unbounded,
            sum_function,
        ));
        let input_data = BTreeMap::from([(
            "x".into(),
            create_number_basic_input_data("sum(1.0, 2.0) * 3.0 + 1.0"),
        )]);

        let (result, errors) = evaluator(&BTreeMap::new(), &functions, &input_data);
        assert!(errors.is_empty());
        check_number_float(&result["x"], 10.0);
    }

    #[test]
    fn undefined_function_call_returns_error_test() {
        let functions = FunctionDefinitions::new();
        let input_data =
            BTreeMap::from([("x".into(), create_number_basic_input_data("undefined()"))]);

        let (result, errors) = evaluator(&BTreeMap::new(), &functions, &input_data);
        assert!(result.is_empty());
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_function_not_defined"
        );
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_params()
                .get("function")
                .map(ShareableString::as_str),
            Some("undefined")
        );
    }

    use hrafnix_datastore::definition::TableDefinition;

    #[test]
    fn table_column_requirements_cover_literals_and_references() {
        use TableColumnRequirement::{
            Constant, ConstantOrDecreasing, ConstantOrIncreasing, Decreasing, Increasing, None,
        };
        let cases = [
            (None, [2.0, 1.0], true),
            (Increasing, [1.0, 2.0], true),
            (Increasing, [1.0, 1.0], false),
            (Increasing, [2.0, 1.0], false),
            (ConstantOrIncreasing, [1.0, 1.0], true),
            (ConstantOrIncreasing, [2.0, 1.0], false),
            (Decreasing, [2.0, 1.0], true),
            (Decreasing, [1.0, 1.0], false),
            (Decreasing, [1.0, 2.0], false),
            (ConstantOrDecreasing, [1.0, 1.0], true),
            (ConstantOrDecreasing, [1.0, 2.0], false),
            (Constant, [1.0, 1.0], true),
            (Constant, [1.0, 2.0], false),
            (Constant, [2.0, 1.0], false),
            (Constant, [-0.0, 0.0], true),
        ];
        for (requirement, values, valid) in cases {
            for referenced in [false, true] {
                let definition = TableDefinition::new_with_column_requirements(
                    "",
                    vec![
                        (
                            store_key!("value"),
                            NumberDefinition::new_with_constraint(
                                "not the key",
                                NumberConstraint::range(0.0, 2.0, true, true),
                            ),
                            requirement,
                        ),
                        (store_key!("free"), NumberDefinition::new(""), None),
                    ],
                );
                let rows = vec![vec![values[0], 9.0], vec![values[1], -9.0]];
                let computed_data = BTreeMap::from([(
                    "source".into(),
                    ComputedItem::Table(ComputedTable::new(
                        vec!["a".into(), "b".into()],
                        rows.clone(),
                    )),
                )]);
                let input = TableInputData::new(
                    definition,
                    if referenced {
                        "source".into()
                    } else {
                        "".into()
                    },
                    rows.into_iter()
                        .map(|row| {
                            row.into_iter()
                                .map(|value| format!("{value:?}").into())
                                .collect()
                        })
                        .collect(),
                );
                let result =
                    evaluate_table_expression(&computed_data, &FunctionDefinitions::new(), &input);
                assert_eq!(
                    result.is_ok(),
                    valid,
                    "{requirement:?}, reference={referenced}"
                );
                if !valid {
                    let errors = result.unwrap_err();
                    assert_eq!(errors.len(), 1);
                    let expected_key = match requirement {
                        None => panic!("None never fails validation"),
                        Increasing => {
                            "expression_engine_evaluation_table_column_requirement_failed_increasing"
                        }
                        ConstantOrIncreasing => {
                            "expression_engine_evaluation_table_column_requirement_failed_constant_or_increasing"
                        }
                        Decreasing => {
                            "expression_engine_evaluation_table_column_requirement_failed_decreasing"
                        }
                        ConstantOrDecreasing => {
                            "expression_engine_evaluation_table_column_requirement_failed_constant_or_decreasing"
                        }
                        Constant => {
                            "expression_engine_evaluation_table_column_requirement_failed_constant"
                        }
                    };
                    assert_eq!(message_key(errors.first().unwrap()), expected_key);
                    let params = errors.first().unwrap().translate_data().message_params();
                    assert!(params.get("relation").is_none());
                    assert_eq!(params.get("column").unwrap(), "value");
                    assert_eq!(params.get("row").unwrap(), "2");
                    assert_eq!(params.get("previous").unwrap(), &values[0].to_string());
                    assert_eq!(params.get("current").unwrap(), &values[1].to_string());
                    let source = if referenced {
                        "source".to_string()
                    } else {
                        format!("{:?}", values[1])
                    };
                    assert!(
                        errors
                            .first()
                            .unwrap()
                            .extra_detail()
                            .unwrap()
                            .as_str()
                            .contains(&source)
                    );
                }
            }
        }
    }

    #[test]
    fn table_column_requirements_treat_both_zero_signs_equally() {
        for requirement in [
            TableColumnRequirement::None,
            TableColumnRequirement::Constant,
            TableColumnRequirement::ConstantOrIncreasing,
            TableColumnRequirement::ConstantOrDecreasing,
            TableColumnRequirement::Increasing,
            TableColumnRequirement::Decreasing,
        ] {
            for values in [[-0.0, 0.0], [0.0, -0.0]] {
                let result = validate_table_column_requirements(
                    &values.map(|value| vec![value]),
                    [("value", requirement)].into_iter(),
                    |_, _| "source".into(),
                );
                let requires_change = matches!(
                    requirement,
                    TableColumnRequirement::Increasing | TableColumnRequirement::Decreasing
                );
                assert_eq!(result.is_err(), requires_change, "{requirement:?}");
                if let Err(errors) = result {
                    let params = errors.first().unwrap().translate_data().message_params();
                    assert_eq!(params.get("previous").unwrap(), "0");
                    assert_eq!(params.get("current").unwrap(), "0");
                }
            }
        }
    }

    #[test]
    fn table_column_requirements_reject_missing_cells() {
        for requirement in [
            TableColumnRequirement::None,
            TableColumnRequirement::Increasing,
            TableColumnRequirement::ConstantOrIncreasing,
            TableColumnRequirement::Decreasing,
            TableColumnRequirement::ConstantOrDecreasing,
            TableColumnRequirement::Constant,
        ] {
            for (rows, missing_rows) in [
                (vec![vec![3.0], vec![], vec![1.0]], vec!["2"]),
                (vec![vec![]], vec!["1"]),
                (vec![vec![], vec![]], vec!["1", "2"]),
            ] {
                let result = validate_table_column_requirements(
                    &rows,
                    [("value", requirement)].into_iter(),
                    |_, _| "".into(),
                );
                if requirement == TableColumnRequirement::None {
                    assert!(result.is_ok());
                    continue;
                }
                let errors = result.unwrap_err();
                assert_eq!(errors.len(), missing_rows.len());
                for (error, missing_row) in errors.iter().zip(&missing_rows) {
                    assert_eq!(
                        message_key(error),
                        "expression_engine_evaluation_table_column_requirement_missing_cell"
                    );
                    let params = error.translate_data().message_params();
                    assert_eq!(params.get("column").unwrap(), "value");
                    assert_eq!(params.get("row").unwrap().as_str(), *missing_row);
                }
            }
        }
    }

    #[test]
    fn table_column_requirements_allow_empty_and_single_rows_and_reject_nan() {
        for requirement in [
            TableColumnRequirement::Increasing,
            TableColumnRequirement::ConstantOrIncreasing,
            TableColumnRequirement::Decreasing,
            TableColumnRequirement::ConstantOrDecreasing,
            TableColumnRequirement::Constant,
        ] {
            for rows in [vec![], vec![vec![1.0]]] {
                for referenced in [false, true] {
                    let definition = TableDefinition::new_with_column_requirements(
                        "",
                        vec![(store_key!("value"), NumberDefinition::new(""), requirement)],
                    );
                    let computed_data = BTreeMap::from([(
                        "source".into(),
                        ComputedItem::Table(ComputedTable::new(vec!["value".into()], rows.clone())),
                    )]);
                    let input = TableInputData::new(
                        definition,
                        if referenced {
                            "source".into()
                        } else {
                            "".into()
                        },
                        rows.iter()
                            .map(|row| {
                                row.iter()
                                    .map(|value| format!("{value:?}").into())
                                    .collect()
                            })
                            .collect(),
                    );
                    assert!(
                        evaluate_table_expression(
                            &computed_data,
                            &FunctionDefinitions::new(),
                            &input,
                        )
                        .is_ok()
                    );
                }
                assert!(
                    validate_table_column_requirements(
                        &rows,
                        [("value", requirement)].into_iter(),
                        |_, _| "".into(),
                    )
                    .is_ok()
                );
            }
            for values in [[f64::NAN, 1.0], [1.0, f64::NAN], [f64::NAN, f64::NAN]] {
                assert!(
                    validate_table_column_requirements(
                        &values
                            .into_iter()
                            .map(|value| vec![value])
                            .collect::<Vec<_>>(),
                        [("value", requirement)].into_iter(),
                        |_, _| "source".into(),
                    )
                    .is_err()
                );
                let definition = TableDefinition::new_with_column_requirements(
                    "",
                    vec![(store_key!("value"), NumberDefinition::new(""), requirement)],
                );
                let computed_data = BTreeMap::from([(
                    "source".into(),
                    ComputedItem::Table(ComputedTable::new(
                        vec!["value".into()],
                        values.into_iter().map(|value| vec![value]).collect(),
                    )),
                )]);
                let input = TableInputData::new(definition, "source".into(), vec![]);
                let errors =
                    evaluate_table_expression(&computed_data, &FunctionDefinitions::new(), &input)
                        .unwrap_err();
                assert_eq!(
                    message_key(errors.first().unwrap()),
                    "expression_engine_evaluation_floating_point_not_finite"
                );
            }
        }
    }

    #[test]
    fn table_column_requirements_keep_numeric_bounds() {
        let definition = TableDefinition::new_with_column_requirements(
            "",
            vec![(
                store_key!("value"),
                NumberDefinition::new_with_constraint("", NumberConstraint::max(2.0, true)),
                TableColumnRequirement::Increasing,
            )],
        );
        for referenced in [false, true] {
            let computed_data = BTreeMap::from([(
                "source".into(),
                ComputedItem::Table(ComputedTable::new(
                    vec!["value".into()],
                    vec![vec![1.0], vec![3.0]],
                )),
            )]);
            let input = TableInputData::new(
                definition.clone(),
                if referenced {
                    "source".into()
                } else {
                    "".into()
                },
                vec![vec!["1.0".into()], vec!["3.0".into()]],
            );
            let errors =
                evaluate_table_expression(&computed_data, &FunctionDefinitions::new(), &input)
                    .unwrap_err();
            assert!(message_key(errors.first().unwrap()).ends_with("value_above_maximum"));
        }
    }

    #[test]
    fn table_with_units_constant_uses_numeric_equality_after_mixed_unit_conversion() {
        let definition = TableWithUnitsDefinition::new_with_column_requirements(
            "",
            vec![(
                store_key!("length"),
                NumberWithUnitsDefinition::new("", UnitId::Length_Meter),
                TableColumnRequirement::Constant,
            )],
        );
        let computed_data = BTreeMap::from([
            (
                "centimeters".into(),
                ComputedItem::FloatWithUnit {
                    value: 100.0,
                    unit: UnitId::Length_Centimeter,
                },
            ),
            (
                "meters".into(),
                ComputedItem::FloatWithUnit {
                    value: 1.0,
                    unit: UnitId::Length_Meter,
                },
            ),
        ]);
        let input = TableWithUnitsInputData::new(
            definition,
            "".into(),
            vec![UnitId::Length_Meter.string_id().into()],
            vec![vec!["centimeters".into()], vec!["meters".into()]],
        );
        assert_eq!(
            evaluate_table_with_units_expression(
                &computed_data,
                &FunctionDefinitions::new(),
                &input,
            )
            .unwrap(),
            (vec![vec![1.0], vec![1.0]], MessageCollector::new())
        );
    }

    #[test]
    fn table_with_units_column_requirements_compare_converted_values() {
        for requirement in [
            TableColumnRequirement::Increasing,
            TableColumnRequirement::ConstantOrIncreasing,
            TableColumnRequirement::Decreasing,
            TableColumnRequirement::ConstantOrDecreasing,
            TableColumnRequirement::Constant,
        ] {
            for values in [
                vec![],
                vec![100.0],
                vec![100.0, 200.0],
                vec![200.0, 100.0],
                vec![100.0, 100.0],
                vec![-0.0, 0.0],
                vec![0.0, -0.0],
            ] {
                for referenced in [false, true] {
                    let definition = TableWithUnitsDefinition::new_with_column_requirements(
                        "",
                        vec![(
                            store_key!("length"),
                            NumberWithUnitsDefinition::new_with_constraint(
                                "not the key",
                                NumberConstraint::range(0.0, 2.0, true, true),
                                UnitId::Length_Meter,
                            ),
                            requirement,
                        )],
                    );
                    let expected_rows: Vec<_> = values
                        .iter()
                        .map(|value| {
                            vec![
                                convert(*value, UnitId::Length_Centimeter, UnitId::Length_Meter)
                                    .unwrap(),
                            ]
                        })
                        .collect();
                    let expected = validate_table_column_requirements(
                        &expected_rows,
                        [("length", requirement)].into_iter(),
                        |_, _| "".into(),
                    );
                    let computed_data = BTreeMap::from([(
                        "source".into(),
                        ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                            vec!["a".into()],
                            vec![UnitId::Length_Centimeter],
                            values.iter().map(|value| vec![*value]).collect(),
                        )),
                    )]);
                    let input = TableWithUnitsInputData::new(
                        definition,
                        if referenced {
                            "source".into()
                        } else {
                            "".into()
                        },
                        vec![UnitId::Length_Centimeter.string_id().into()],
                        values
                            .iter()
                            .map(|value| vec![format!("{value:?}").into()])
                            .collect(),
                    );
                    let result = evaluate_table_with_units_expression(
                        &computed_data,
                        &FunctionDefinitions::new(),
                        &input,
                    );
                    assert_eq!(
                        result.is_ok(),
                        expected.is_ok(),
                        "{requirement:?}, {values:?}, reference={referenced}"
                    );
                    if let Ok((rows, warnings)) = result {
                        assert_eq!(rows, expected_rows);
                        assert!(warnings.is_empty());
                    } else {
                        let errors = result.unwrap_err();
                        let params = errors.first().unwrap().translate_data().message_params();
                        assert_eq!(params.get("column").unwrap(), "length");
                        assert_eq!(
                            params.get("current").unwrap(),
                            &expected_rows[1][0].to_string()
                        );
                        assert_eq!(
                            params.get("previous").unwrap(),
                            &expected_rows[0][0].to_string()
                        );
                        let source = if referenced {
                            "source".to_string()
                        } else {
                            format!("{:?}", values[1])
                        };
                        assert!(
                            errors
                                .first()
                                .unwrap()
                                .extra_detail()
                                .unwrap()
                                .as_str()
                                .contains(&source)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn table_parameter_test() {
        let computed_data = BTreeMap::from([(
            "table".into(),
            ComputedItem::Table(ComputedTable::new(
                vec!["a".into(), "b".into()],
                vec![vec![5.0, 6.0], vec![7.0, 8.0]],
            )),
        )]);

        let table_definition = TableDefinition::new(
            "Test Table",
            vec![
                (store_key!("col1"), NumberDefinition::new("")),
                (store_key!("col2"), NumberDefinition::new("")),
            ],
        );
        let table_data = vec![
            vec![ShareableString::from("1.0"), ShareableString::from("2.0")],
            vec![ShareableString::from("3.0"), ShareableString::from("4.0")],
        ];
        let table_input_data = ObjectItemInputData::Table(TableInputData::new(
            table_definition,
            "table".into(),
            table_data,
        ));

        let input_data = BTreeMap::from([("table".into(), table_input_data)]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert!(errors.is_empty());

        if let ComputedItem::Table(computed_table) = &result["table"] {
            assert_eq!(computed_table.rows().len(), 2);
            assert_eq!(computed_table.rows()[0], vec![5.0, 6.0]);
            assert_eq!(computed_table.rows()[1], vec![7.0, 8.0]);
        } else {
            panic!("Expected a computed table");
        }
    }

    #[test]
    fn table_with_units_parameter_converts_values_to_target_units() {
        let computed_data = BTreeMap::from([(
            "source".into(),
            ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                vec!["length".into()],
                vec![UnitId::Length_Centimeter],
                vec![vec![25.0], vec![35.0]],
            )),
        )]);
        let table_definition = TableWithUnitsDefinition::new(
            "Target Table",
            vec![(
                store_key!("length"),
                NumberWithUnitsDefinition::new_with_constraint(
                    "length",
                    NumberConstraint::max(0.35, true),
                    UnitId::Length_Meter,
                ),
            )],
        );
        let table_input_data = ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
            table_definition,
            "source".into(),
            vec![],
            vec![],
        ));
        let input_data = BTreeMap::from([("target".into(), table_input_data)]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        let ComputedItem::TableWithUnits(table) = &result["target"] else {
            panic!("Expected a computed table with units");
        };
        assert_eq!(table.units(), &[UnitId::Length_Meter]);
        assert_eq!(table.rows(), &[vec![0.25], vec![0.35]]);
    }

    #[test]
    fn table_with_only_none_units_produces_unitless_computed_table() {
        let table_definition = TableWithUnitsDefinition::new(
            "Unitless Table",
            vec![(
                store_key!("value"),
                NumberWithUnitsDefinition::new("value", UnitId::None),
            )],
        );
        let table_input_data = ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
            table_definition,
            "".into(),
            vec![UnitId::None.string_id().into()],
            vec![vec![ShareableString::from("1.0")]],
        ));
        let input_data = BTreeMap::from([("table".into(), table_input_data)]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        let ComputedItem::Table(table) = &result["table"] else {
            panic!("Expected a unitless computed table");
        };
        assert_eq!(table.rows(), &[vec![1.0]]);
    }

    #[test]
    fn number_with_units_checks_constraints_after_unit_conversion() {
        for (value, units, preferred_units, constraint, expected_output, expected_error) in [
            (
                "50.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Meter,
                NumberConstraint::min(1.0, true),
                None,
                Some("expression_engine_evaluation_value_below_minimum"),
            ),
            (
                "200.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Meter,
                NumberConstraint::min(1.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 2.0,
                    unit: UnitId::Length_Meter,
                }),
                None,
            ),
            (
                "50.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Meter,
                NumberConstraint::max(1.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 0.5,
                    unit: UnitId::Length_Meter,
                }),
                None,
            ),
            (
                "50.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(1.0, true),
                None,
                Some("expression_engine_evaluation_value_below_minimum"),
            ),
            (
                "150.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(1.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 150.0,
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "35.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::max(0.35, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 35.0,
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "35.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(0.35, false),
                None,
                Some("expression_engine_evaluation_value_not_above_minimum"),
            ),
            (
                "0.35000000000000003",
                UnitId::Length_Meter,
                UnitId::Length_Centimeter,
                NumberConstraint::max(0.35, true),
                None,
                Some("expression_engine_evaluation_value_above_maximum"),
            ),
            (
                "0.35000000000000003",
                UnitId::Length_Meter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(0.35, false),
                Some(ComputedItem::FloatWithUnit {
                    value: 35.0_f64.next_up(),
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "0.40900000000000003",
                UnitId::Length_Meter,
                UnitId::Length_Centimeter,
                NumberConstraint::range(0.409, 0.409_f64.next_up().next_up(), false, false),
                None,
                Some("expression_engine_evaluation_unit_conversion_constraint_precision_loss"),
            ),
            (
                "1.0000000000000002",
                UnitId::Length_Kilometer,
                UnitId::Length_Kilometer,
                NumberConstraint::min(1000.0, false),
                Some(ComputedItem::FloatWithUnit {
                    value: 1.0_f64.next_up(),
                    unit: UnitId::Length_Kilometer,
                }),
                None,
            ),
            (
                "1.0000000000000002",
                UnitId::Length_Kilometer,
                UnitId::Length_Kilometer,
                NumberConstraint::max(1000.0, true),
                None,
                Some("expression_engine_evaluation_value_above_maximum"),
            ),
            (
                "25.0 + 25.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(1.0, true),
                None,
                Some("expression_engine_evaluation_value_below_minimum"),
            ),
            (
                "50.0 + 50.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(1.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 100.0,
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "0.5 + 0.5",
                UnitId::Length_Meter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(1.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 100.0,
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "0.0 - 1.0",
                UnitId::Length_Meter,
                UnitId::Length_Meter,
                NumberConstraint::min(0.0, true),
                None,
                Some("expression_engine_evaluation_value_below_minimum"),
            ),
            (
                "1e308",
                UnitId::Length_Kilometer,
                UnitId::Length_Kilometer,
                NumberConstraint::none(),
                Some(ComputedItem::FloatWithUnit {
                    value: 1e308,
                    unit: UnitId::Length_Kilometer,
                }),
                None,
            ),
            (
                "1e308",
                UnitId::Length_Kilometer,
                UnitId::Length_Kilometer,
                NumberConstraint::min(1.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 1e308,
                    unit: UnitId::Length_Kilometer,
                }),
                None,
            ),
            (
                "1e308",
                UnitId::Length_Kilometer,
                UnitId::Length_Kilometer,
                NumberConstraint::max(1.0, true),
                None,
                Some("expression_engine_evaluation_value_above_maximum"),
            ),
            (
                "1e308",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(1e308, true),
                None,
                Some("expression_engine_evaluation_value_below_minimum"),
            ),
            (
                "0.1",
                UnitId::Temperature_Celsius,
                UnitId::Temperature_Kelvin,
                NumberConstraint::min(273.25, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 273.25,
                    unit: UnitId::Temperature_Kelvin,
                }),
                None,
            ),
            (
                "0.1",
                UnitId::Temperature_Celsius,
                UnitId::Temperature_Celsius,
                NumberConstraint::min(273.25, false),
                None,
                Some("expression_engine_evaluation_value_not_above_minimum"),
            ),
            (
                "-400.0",
                UnitId::Temperature_Fahrenheit,
                UnitId::Temperature_Fahrenheit,
                NumberConstraint::min(33.15, true),
                Some(ComputedItem::FloatWithUnit {
                    value: -400.0,
                    unit: UnitId::Temperature_Fahrenheit,
                }),
                None,
            ),
            (
                "-400.0",
                UnitId::Temperature_Fahrenheit,
                UnitId::Temperature_Fahrenheit,
                NumberConstraint::min(33.15, false),
                None,
                Some("expression_engine_evaluation_value_not_above_minimum"),
            ),
            (
                "-399.99999999999994",
                UnitId::Temperature_Fahrenheit,
                UnitId::Temperature_Fahrenheit,
                NumberConstraint::min(33.15, false),
                None,
                Some("expression_engine_evaluation_value_not_above_minimum"),
            ),
            (
                "7.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::min(0.07, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 7.0,
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "29.0",
                UnitId::Length_Centimeter,
                UnitId::Length_Centimeter,
                NumberConstraint::max(0.29, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 29.0,
                    unit: UnitId::Length_Centimeter,
                }),
                None,
            ),
            (
                "300.0",
                UnitId::Temperature_Kelvin,
                UnitId::Temperature_Fahrenheit,
                NumberConstraint::max(300.0, true),
                Some(ComputedItem::FloatWithUnit {
                    value: 80.330_000_000_000_04,
                    unit: UnitId::Temperature_Fahrenheit,
                }),
                None,
            ),
            (
                "-399.9999999999999",
                UnitId::Temperature_Fahrenheit,
                UnitId::Temperature_Fahrenheit,
                NumberConstraint::min(33.15, false),
                Some(ComputedItem::FloatWithUnit {
                    value: (-400.0_f64).next_up().next_up(),
                    unit: UnitId::Temperature_Fahrenheit,
                }),
                None,
            ),
        ] {
            let definition = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
                "length",
                constraint,
                preferred_units,
            ));
            let input_data = BTreeMap::from([(
                "length".into(),
                ObjectItemInputData::BasicWithUnits(BasicInputWithUnitsData::new(
                    definition,
                    value.into(),
                    units.string_id().into(),
                )),
            )]);

            let (computed, messages) =
                evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

            assert_eq!(
                messages
                    .iter()
                    .find(|message| message.level() == MessageLevel::Error)
                    .map(message_key),
                expected_error,
                "{value} {units:?} (preferred {preferred_units:?})"
            );
            assert_eq!(
                computed.get("length"),
                expected_output.as_ref(),
                "{value} {units:?} (preferred {preferred_units:?})"
            );
        }
    }

    #[test]
    fn adjusted_converted_number_returns_value_with_warning() {
        let definition = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
            "length",
            NumberConstraint::min(0.35, false),
            UnitId::Length_Centimeter,
        ));
        let input_data = BTreeMap::from([(
            "length".into(),
            ObjectItemInputData::BasicWithUnits(BasicInputWithUnitsData::new(
                definition,
                "0.35000000000000003".into(),
                UnitId::Length_Meter.string_id().into(),
            )),
        )]);

        let (computed, messages) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert_eq!(
            computed.get("length"),
            Some(&ComputedItem::FloatWithUnit {
                value: 35.0_f64.next_up(),
                unit: UnitId::Length_Centimeter,
            })
        );
        assert!(!messages.has_errors());
        assert_eq!(messages.len(), 1);
        let warning = messages.first().unwrap();
        assert_eq!(warning.level(), MessageLevel::Warning);
        assert_eq!(
            message_key(warning),
            "expression_engine_evaluation_unit_conversion_constraint_adjusted"
        );
        let params = warning.translate_data().message_params();
        assert_eq!(
            params[&ShareableString::from("converted")].as_str(),
            "35 cm"
        );
        assert_eq!(
            params[&ShareableString::from("adjusted")].as_str(),
            format!("{} cm", 35.0_f64.next_up())
        );
    }

    #[test]
    fn evaluator_returns_successful_values_alongside_errors() {
        let definition = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
            "length",
            NumberConstraint::min(1.0, true),
            UnitId::Length_Meter,
        ));
        let input_data = BTreeMap::from([
            (
                "short".into(),
                create_basic_with_units(definition.clone(), "50.0", UnitId::Length_Centimeter),
            ),
            (
                "long".into(),
                create_basic_with_units(definition, "2.0", UnitId::Length_Meter),
            ),
        ]);

        let (computed, messages) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(messages.has_errors());
        assert!(!computed.contains_key("short"));
        assert_eq!(
            computed.get("long"),
            Some(&ComputedItem::FloatWithUnit {
                value: 2.0,
                unit: UnitId::Length_Meter,
            })
        );
    }

    fn create_basic_with_units(
        definition: BasicDefinition,
        value: &str,
        unit: UnitId,
    ) -> ObjectItemInputData {
        ObjectItemInputData::BasicWithUnits(BasicInputWithUnitsData::new(
            definition,
            value.into(),
            unit.string_id().into(),
        ))
    }

    #[test]
    fn converted_number_preserves_inclusive_bound_when_referenced() {
        let definition = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
            "length",
            NumberConstraint::max(0.35, true),
            UnitId::Length_Meter,
        ));
        let functions = FunctionDefinitions::new();
        let input_data = BTreeMap::from([(
            "length".into(),
            ObjectItemInputData::BasicWithUnits(BasicInputWithUnitsData::new(
                definition.clone(),
                "35.0".into(),
                UnitId::Length_Centimeter.string_id().into(),
            )),
        )]);
        let (computed, errors) = evaluator(&BTreeMap::new(), &functions, &input_data);
        assert!(errors.is_empty());
        assert_eq!(
            computed.get("length"),
            Some(&ComputedItem::FloatWithUnit {
                value: 0.35,
                unit: UnitId::Length_Meter,
            })
        );

        let reference = BTreeMap::from([(
            "reference".into(),
            ObjectItemInputData::Basic(BasicInputData::new(definition, "length".into())),
        )]);
        let (output, errors) = evaluator(&computed, &functions, &reference);
        assert!(errors.is_empty());
        assert_eq!(output.get("reference"), computed.get("length"));
    }

    #[test]
    fn basic_number_with_units_checks_constraints_in_base_units() {
        let definition = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
            "length",
            NumberConstraint::min(1.0, true),
            UnitId::Length_Centimeter,
        ));
        for (value, expected_error) in [(50.0, true), (150.0, false)] {
            let computed_data = BTreeMap::from([(
                "x".into(),
                ComputedItem::FloatWithUnit {
                    value,
                    unit: UnitId::Length_Centimeter,
                },
            )]);
            let input_data = BTreeMap::from([(
                "length".into(),
                ObjectItemInputData::Basic(BasicInputData::new(definition.clone(), "x".into())),
            )]);

            let (output, errors) =
                evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

            if expected_error {
                assert!(output.is_empty());
                let error = errors.first().expect("constraint error");
                assert_eq!(
                    message_key(error),
                    "expression_engine_evaluation_value_below_minimum"
                );
                let params = error.translate_data().message_params();
                assert_eq!(params[&ShareableString::from("value")].as_str(), "50 cm");
                assert_eq!(params[&ShareableString::from("minimum")].as_str(), "1 m");
            } else {
                assert!(errors.is_empty());
                assert_eq!(
                    output.get("length"),
                    Some(&ComputedItem::FloatWithUnit {
                        value,
                        unit: UnitId::Length_Centimeter,
                    })
                );
            }
        }
    }

    #[test]
    fn table_with_units_checks_inline_and_referenced_cells_in_base_units() {
        let preferred_unit = UnitId::Length_Centimeter;
        let definition = TableWithUnitsDefinition::new(
            "Length Table",
            vec![(
                store_key!("length"),
                NumberWithUnitsDefinition::new_with_constraint(
                    "length",
                    NumberConstraint::min(1.0, true),
                    preferred_unit,
                ),
            )],
        );
        for (reference, formula, value, valid) in [
            ("", "25.0 + 25.0", 50.0, false),
            ("", "50.0 + 50.0", 100.0, true),
            ("source_table", "", 50.0, false),
            ("source_table", "", 100.0, true),
        ] {
            let computed_data = BTreeMap::from([(
                "source_table".into(),
                ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                    vec!["length".into()],
                    vec![preferred_unit],
                    vec![vec![value]],
                )),
            )]);
            let input_data = BTreeMap::from([(
                "table".into(),
                ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
                    definition.clone(),
                    reference.into(),
                    vec![preferred_unit.string_id().into()],
                    vec![vec![formula.into()]],
                )),
            )]);

            let (output, errors) =
                evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
            if valid {
                assert!(errors.is_empty());
                let ComputedItem::TableWithUnits(table) = &output["table"] else {
                    panic!("Expected a computed table with units");
                };
                assert_eq!(table.units(), &[preferred_unit]);
                assert_eq!(table.rows(), &[vec![value]]);
            } else {
                assert!(output.is_empty());
                assert_eq!(errors.len(), 1);
                assert_eq!(
                    message_key(errors.first().unwrap()),
                    "expression_engine_evaluation_table_value_below_minimum"
                );
                let params = errors.first().unwrap().translate_data().message_params();
                assert_eq!(params[&ShareableString::from("value")].as_str(), "50 cm");
                assert_eq!(params[&ShareableString::from("minimum")].as_str(), "1 m");
            }
        }
    }

    #[test]
    fn table_with_units_evaluates_cells_in_preferred_units() {
        let table_definition = TableWithUnitsDefinition::new(
            "Length Table",
            vec![(
                store_key!("length"),
                NumberWithUnitsDefinition::new("length", UnitId::Length_Meter),
            )],
        );
        let table_input_data = ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
            table_definition,
            "".into(),
            vec![UnitId::Length_Meter.string_id().into()],
            vec![vec![ShareableString::from("1.0")]],
        ));
        let input_data = BTreeMap::from([("table".into(), table_input_data)]);

        let (result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        let ComputedItem::TableWithUnits(table) = &result["table"] else {
            panic!("Expected a computed table with units");
        };
        assert_eq!(table.units(), &[UnitId::Length_Meter]);
        assert_eq!(table.rows(), &[vec![1.0]]);
    }

    #[test]
    fn nudge_search_handles_fahrenheit_and_celsius_boundaries_beyond_64_ulps() {
        // Exclusive max 255.37222222222223 K rounds to 0 °F, while 255.3722222222222 K converts
        // to ~1.0579e-14 °F — far more than 64 ULPs above 0 °F.
        let fahrenheit_def = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
            "temp",
            NumberConstraint::max(255.372_222_222_222_23, false),
            UnitId::Temperature_Fahrenheit,
        ));
        let fahrenheit_input = BTreeMap::from([(
            "temp".into(),
            create_basic_with_units(
                fahrenheit_def,
                "255.3722222222222",
                UnitId::Temperature_Kelvin,
            ),
        )]);
        let (computed, messages) = evaluator(
            &BTreeMap::new(),
            &FunctionDefinitions::new(),
            &fahrenheit_input,
        );
        assert!(!messages.has_errors(), "{messages:?}");
        assert_eq!(messages.len(), 1);
        assert_eq!(messages.first().unwrap().level(), MessageLevel::Warning);
        assert_eq!(
            message_key(messages.first().unwrap()),
            "expression_engine_evaluation_unit_conversion_constraint_adjusted"
        );
        assert_eq!(
            computed.get("temp"),
            Some(&ComputedItem::FloatWithUnit {
                value: (-0.0_f64).next_down(),
                unit: UnitId::Temperature_Fahrenheit,
            })
        );

        // Celsius forward rounding (`c + 273.15 == bound`) spans far more than 64 ULPs around
        // small positive Celsius values. Inputs that round onto the bound are rejected, and the
        // first input below it converts without adjustment.
        let bound_k = 273.15_f64.add(1e-12);
        let celsius_def = NumberWithUnits(NumberWithUnitsDefinition::new_with_constraint(
            "temp",
            NumberConstraint::max(bound_k, false),
            UnitId::Temperature_Celsius,
        ));
        let celsius_input = |fahrenheit: f64| {
            BTreeMap::from([(
                "temp".into(),
                create_basic_with_units(
                    celsius_def.clone(),
                    &format!("{fahrenheit:.17e}"),
                    UnitId::Temperature_Fahrenheit,
                ),
            )])
        };
        let fahrenheit_just_below =
            base_unit_bound_in_unit(bound_k, UnitId::Temperature_Fahrenheit).next_down();
        let (_, messages) = evaluator(
            &BTreeMap::new(),
            &FunctionDefinitions::new(),
            &celsius_input(fahrenheit_just_below),
        );
        assert_eq!(
            messages.first().map(message_key),
            Some("expression_engine_evaluation_value_not_below_maximum")
        );

        let mut accepted_fahrenheit = fahrenheit_just_below;
        while compare_to_base_unit_bound(
            accepted_fahrenheit,
            UnitId::Temperature_Fahrenheit,
            bound_k,
        ) != Some(Ordering::Less)
        {
            accepted_fahrenheit = accepted_fahrenheit.next_down();
        }
        let (computed, messages) = evaluator(
            &BTreeMap::new(),
            &FunctionDefinitions::new(),
            &celsius_input(accepted_fahrenheit),
        );
        assert!(messages.is_empty(), "{messages:?}");
        let Some(ComputedItem::FloatWithUnit {
            value: converted_c,
            unit: UnitId::Temperature_Celsius,
        }) = computed.get("temp")
        else {
            panic!("expected converted Celsius output");
        };
        assert_eq!(
            compare_to_base_unit_bound(*converted_c, UnitId::Temperature_Celsius, bound_k),
            Some(Ordering::Less)
        );
    }

    #[test]
    fn table_with_units_preserves_adjustment_warnings_on_cell_and_column_errors() {
        let adjusted_input = "0.35000000000000003";
        let adjusted_value: f64 = adjusted_input.parse().unwrap();
        let definition = TableWithUnitsDefinition::new_with_column_requirements(
            "Length Table",
            vec![(
                store_key!("length"),
                NumberWithUnitsDefinition::new_with_constraint(
                    "length",
                    NumberConstraint::min(0.35, false),
                    UnitId::Length_Centimeter,
                ),
                TableColumnRequirement::Increasing,
            )],
        );

        let assert_has_warning_and_error = |messages: &MessageCollector, expected_error: &str| {
            assert!(messages.has_errors(), "{messages:?}");
            assert!(
                messages.iter().any(|m| {
                    m.level() == MessageLevel::Warning
                        && message_key(m)
                            == "expression_engine_evaluation_unit_conversion_constraint_adjusted"
                }),
                "expected adjustment warning alongside error: {messages:?}"
            );
            assert!(
                messages
                    .iter()
                    .any(|m| m.level() == MessageLevel::Error && message_key(m) == expected_error),
                "expected error {expected_error}: {messages:?}"
            );
        };

        // Inline table: row 0 adjusts with warning, row 1 fails cell constraint.
        let inline_cell_error = BTreeMap::from([(
            "table".into(),
            ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
                definition.clone(),
                "".into(),
                vec![UnitId::Length_Meter.string_id().into()],
                vec![vec![adjusted_input.into()], vec!["0.1".into()]],
            )),
        )]);
        let (output, messages) = evaluator(
            &BTreeMap::new(),
            &FunctionDefinitions::new(),
            &inline_cell_error,
        );
        assert!(output.is_empty());
        assert_has_warning_and_error(
            &messages,
            "expression_engine_evaluation_table_value_not_above_minimum",
        );

        // Inline table: row 0 adjusts with warning, row 1 fails column requirement.
        let inline_column_error = BTreeMap::from([(
            "table".into(),
            ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
                definition.clone(),
                "".into(),
                vec![UnitId::Length_Meter.string_id().into()],
                vec![vec![adjusted_input.into()], vec![adjusted_input.into()]],
            )),
        )]);
        let (output, messages) = evaluator(
            &BTreeMap::new(),
            &FunctionDefinitions::new(),
            &inline_column_error,
        );
        assert!(output.is_empty());
        assert_has_warning_and_error(
            &messages,
            "expression_engine_evaluation_table_column_requirement_failed_increasing",
        );

        // Referenced table: row 0 adjusts with warning, row 1 fails cell constraint.
        let ref_cell_error_source = BTreeMap::from([(
            "src".into(),
            ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                vec!["length".into()],
                vec![UnitId::Length_Meter],
                vec![vec![adjusted_value], vec![0.1]],
            )),
        )]);
        let ref_input = BTreeMap::from([(
            "table".into(),
            ObjectItemInputData::TableWithUnits(TableWithUnitsInputData::new(
                definition,
                "src".into(),
                vec![],
                vec![],
            )),
        )]);
        let (output, messages) = evaluator(
            &ref_cell_error_source,
            &FunctionDefinitions::new(),
            &ref_input,
        );
        assert!(output.is_empty());
        assert_has_warning_and_error(
            &messages,
            "expression_engine_evaluation_table_value_not_above_minimum",
        );

        // Referenced table: row 0 adjusts with warning, row 1 fails column requirement.
        let ref_column_error_source = BTreeMap::from([(
            "src".into(),
            ComputedItem::TableWithUnits(ComputedTableWithUnits::new(
                vec!["length".into()],
                vec![UnitId::Length_Meter],
                vec![vec![adjusted_value], vec![adjusted_value]],
            )),
        )]);
        let (output, messages) = evaluator(
            &ref_column_error_source,
            &FunctionDefinitions::new(),
            &ref_input,
        );
        assert!(output.is_empty());
        assert_has_warning_and_error(
            &messages,
            "expression_engine_evaluation_table_column_requirement_failed_increasing",
        );
    }

    #[test]
    fn table_parameter_not_found_test() {
        // Why: A parameter that names a non-existent variable produces an error.
        let table_definition = TableDefinition::new(
            "Test Table",
            vec![(store_key!("col1"), NumberDefinition::new(""))],
        );
        let table_input_data = ObjectItemInputData::Table(TableInputData::new(
            table_definition,
            "missing".into(),
            vec![vec![ShareableString::from("1.0")]],
        ));

        let input_data = BTreeMap::from([("t".into(), table_input_data)]);
        let (_result, errors) =
            evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_variable_not_found"
        );
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_params()
                .get("variable")
                .map(ShareableString::as_str),
            Some("missing")
        );
    }

    #[test]
    fn table_parameter_not_a_table_test() {
        // Why: A parameter that references a non-table computed item produces an error.
        let computed_data = BTreeMap::from([("not_a_table".into(), ComputedItem::Float(1.0))]);
        let table_definition = TableDefinition::new(
            "Test Table",
            vec![(store_key!("col1"), NumberDefinition::new(""))],
        );
        let table_input_data = ObjectItemInputData::Table(TableInputData::new(
            table_definition,
            "not_a_table".into(),
            vec![vec![ShareableString::from("1.0")]],
        ));

        let input_data = BTreeMap::from([("t".into(), table_input_data)]);
        let (_result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_expected_table_parameter"
        );
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_params()
                .get("parameter")
                .map(ShareableString::as_str),
            Some("not_a_table")
        );
    }

    #[test]
    fn table_parameter_mismatched_size_test() {
        let computed_data = BTreeMap::from([(
            "table".into(),
            ComputedItem::Table(ComputedTable::new(
                vec!["a".into(), "b".into(), "c".into()],
                vec![vec![5.0, 6.0, 7.0], vec![8.0, 9.0, 10.0]],
            )),
        )]);

        let table_definition = TableDefinition::new(
            "Test Table",
            vec![
                (store_key!("col1"), NumberDefinition::new("")),
                (store_key!("col2"), NumberDefinition::new("")),
            ],
        );
        let table_data = vec![
            vec![ShareableString::from("1.0"), ShareableString::from("2.0")],
            vec![ShareableString::from("3.0"), ShareableString::from("4.0")],
        ];
        let table_input_data = ObjectItemInputData::Table(TableInputData::new(
            table_definition,
            "table".into(),
            table_data,
        ));

        let input_data = BTreeMap::from([("table".into(), table_input_data)]);

        let (_, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_table_column_count_mismatch"
        );
    }

    #[test]
    fn table_parameter_constraint_test() {
        let computed_data = BTreeMap::from([(
            "table".into(),
            ComputedItem::Table(ComputedTable::new(
                vec!["a".into(), "b".into()],
                vec![vec![5.0, 6.1], vec![8.2, 9.0]],
            )),
        )]);

        let table_definition = TableDefinition::new(
            "Test Table",
            vec![
                (
                    store_key!("col1"),
                    NumberDefinition::new_with_constraint(
                        "column 1",
                        NumberConstraint::max(5.0, true),
                    ),
                ),
                (
                    store_key!("col2"),
                    NumberDefinition::new_with_constraint(
                        "column 2",
                        NumberConstraint::min(10.0, true),
                    ),
                ),
            ],
        );
        let table_data = vec![
            vec![ShareableString::from("1.0"), ShareableString::from("2.0")],
            vec![ShareableString::from("3.0"), ShareableString::from("4.0")],
        ];
        let table_input_data = ObjectItemInputData::Table(TableInputData::new(
            table_definition,
            "table".into(),
            table_data,
        ));

        let input_data = BTreeMap::from([("table".into(), table_input_data)]);

        let (_, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);
        assert_eq!(errors.len(), 3);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_table_value_below_minimum"
        );
        assert_eq!(
            message_key(errors.get(1).unwrap()),
            "expression_engine_evaluation_table_value_above_maximum"
        );
        assert_eq!(
            message_key(errors.get(2).unwrap()),
            "expression_engine_evaluation_table_value_below_minimum"
        );
    }

    #[test]
    fn logical_operators_short_circuit() {
        // Why: The right operand must not be evaluated when the left decides the result.
        let computed_data = BTreeMap::new();
        let input_data = BTreeMap::from([
            (
                "a".into(),
                create_boolean_basic_input_data("false && (1 / 0 == 0)"),
            ),
            (
                "b".into(),
                create_boolean_basic_input_data("true || (1 / 0 == 0)"),
            ),
            (
                "c".into(),
                create_boolean_basic_input_data("true && (1 / 0 == 0)"),
            ),
        ]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

        check_boolean(&result["a"], false);
        check_boolean(&result["b"], true);
        assert!(!result.contains_key("c"));
        assert_eq!(errors.len(), 1);
        assert_eq!(
            message_key(errors.first().unwrap()),
            "expression_engine_evaluation_division_by_zero"
        );
    }

    #[test]
    fn negation_keeps_units() {
        let computed_data = BTreeMap::from([(
            "p_meters".into(),
            ComputedItem::FloatWithUnit {
                value: 1.0,
                unit: UnitId::Length_Meter,
            },
        )]);
        let input_data = BTreeMap::from([(
            "distance".into(),
            create_number_with_units_input_data(
                "-p_meters",
                "u_length_meter",
                UnitId::Length_Meter,
            ),
        )]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        assert_eq!(
            result.get("distance"),
            Some(&ComputedItem::FloatWithUnit {
                value: -1.0,
                unit: UnitId::Length_Meter,
            })
        );
    }

    fn unit_data() -> BTreeMap<ShareableString, ComputedItem> {
        BTreeMap::from([
            (
                "p_meters".into(),
                ComputedItem::FloatWithUnit {
                    value: 1.0,
                    unit: UnitId::Length_Meter,
                },
            ),
            (
                "p_feet".into(),
                ComputedItem::FloatWithUnit {
                    value: 1.0,
                    unit: UnitId::Length_Foot,
                },
            ),
            (
                "p_seconds".into(),
                ComputedItem::FloatWithUnit {
                    value: 1.0,
                    unit: UnitId::Time_Second,
                },
            ),
        ])
    }

    #[test]
    fn none_units_match_plain_float_arithmetic_and_comparisons() {
        for unit in [
            UnitId::None,
            UnitId::Length_Meter,
            UnitId::Temperature_Celsius,
            UnitId::Temperature_Fahrenheit,
        ] {
            let computed_data = BTreeMap::from([
                (
                    "p_value".into(),
                    ComputedItem::FloatWithUnit { value: 20.0, unit },
                ),
                (
                    "p_none".into(),
                    ComputedItem::FloatWithUnit {
                        value: 10.0,
                        unit: UnitId::None,
                    },
                ),
                ("p_plain".into(), ComputedItem::Float(10.0)),
            ]);
            for unitless in ["p_none", "p_plain"] {
                let input_data = BTreeMap::from([
                    (
                        "add".into(),
                        create_number_basic_input_data(&format!("p_value + {unitless}")),
                    ),
                    (
                        "add_rev".into(),
                        create_number_basic_input_data(&format!("{unitless} + p_value")),
                    ),
                    (
                        "sub".into(),
                        create_number_basic_input_data(&format!("p_value - {unitless}")),
                    ),
                    (
                        "sub_rev".into(),
                        create_number_basic_input_data(&format!("{unitless} - p_value")),
                    ),
                    (
                        "lt".into(),
                        create_boolean_basic_input_data(&format!("p_value < {unitless}")),
                    ),
                    (
                        "lt_rev".into(),
                        create_boolean_basic_input_data(&format!("{unitless} < p_value")),
                    ),
                    (
                        "le".into(),
                        create_boolean_basic_input_data(&format!("p_value <= {unitless}")),
                    ),
                    (
                        "le_rev".into(),
                        create_boolean_basic_input_data(&format!("{unitless} <= p_value")),
                    ),
                    (
                        "gt".into(),
                        create_boolean_basic_input_data(&format!("p_value > {unitless}")),
                    ),
                    (
                        "gt_rev".into(),
                        create_boolean_basic_input_data(&format!("{unitless} > p_value")),
                    ),
                    (
                        "ge".into(),
                        create_boolean_basic_input_data(&format!("p_value >= {unitless}")),
                    ),
                    (
                        "ge_rev".into(),
                        create_boolean_basic_input_data(&format!("{unitless} >= p_value")),
                    ),
                    (
                        "eq".into(),
                        create_boolean_basic_input_data(&format!("p_value == {unitless}")),
                    ),
                    (
                        "eq_rev".into(),
                        create_boolean_basic_input_data(&format!("{unitless} == p_value")),
                    ),
                    (
                        "ne".into(),
                        create_boolean_basic_input_data(&format!("p_value != {unitless}")),
                    ),
                    (
                        "ne_rev".into(),
                        create_boolean_basic_input_data(&format!("{unitless} != p_value")),
                    ),
                ]);

                let (result, errors) =
                    evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

                // The concrete unit (if any) is kept; `None` and plain floats stay plain.
                // Celsius and Fahrenheit reject `+` and `-` even against unitless operands.
                let is_offset_scale = matches!(
                    unit,
                    UnitId::Temperature_Celsius | UnitId::Temperature_Fahrenheit
                );
                let additive_keys = [
                    ("add", 30.0),
                    ("add_rev", 30.0),
                    ("sub", 10.0),
                    ("sub_rev", -10.0),
                ];
                for (key, expected) in additive_keys {
                    if is_offset_scale {
                        assert!(
                            !result.contains_key(key),
                            "{unit:?}: {key} with {unitless} should not evaluate"
                        );
                    } else {
                        assert_eq!(
                            result.get(key),
                            Some(&computed_float(expected, unit)),
                            "{unit:?}: {key} with {unitless}"
                        );
                    }
                }
                for (key, expected) in [
                    ("lt", false),
                    ("lt_rev", true),
                    ("le", false),
                    ("le_rev", true),
                    ("gt", true),
                    ("gt_rev", false),
                    ("ge", true),
                    ("ge_rev", false),
                ] {
                    check_boolean(&result[key], expected);
                }
                for key in ["eq", "eq_rev", "ne", "ne_rev"] {
                    assert!(
                        !result.contains_key(key),
                        "{unit:?}: {key} with {unitless} should not evaluate"
                    );
                }
                let count = |expected_key: &str| {
                    errors
                        .iter()
                        .filter(|error| message_key(error) == expected_key)
                        .count()
                };
                let offset_errors =
                    count("expression_engine_evaluation_offset_temperature_arithmetic");
                assert_eq!(
                    count("expression_engine_evaluation_unsupported_operator"),
                    4,
                    "{unit:?}: {unitless}"
                );
                assert_eq!(
                    offset_errors,
                    if is_offset_scale { 4 } else { 0 },
                    "{unit:?}: {unitless}"
                );
                assert_eq!(errors.len(), 4 + offset_errors, "{unit:?}: {unitless}");
            }
        }
    }

    #[test]
    fn adding_or_comparing_incompatible_units_is_an_error() {
        let input_data = BTreeMap::from([
            (
                "a".into(),
                create_number_basic_input_data("p_meters + p_seconds"),
            ),
            (
                "b".into(),
                create_number_basic_input_data("p_meters - p_seconds"),
            ),
            (
                "c".into(),
                create_boolean_basic_input_data("p_meters < p_seconds"),
            ),
        ]);

        let (result, errors) = evaluator(&unit_data(), &FunctionDefinitions::new(), &input_data);

        assert!(result.is_empty());
        assert_eq!(errors.len(), 3);
        for error in &errors {
            assert_eq!(
                message_key(error),
                "expression_engine_evaluation_incompatible_units"
            );
        }
    }

    #[test]
    fn same_family_units_are_converted_to_the_left_unit() {
        let input_data = BTreeMap::from([
            (
                "sum".into(),
                create_number_with_units_input_data(
                    "p_meters + p_feet",
                    "u_length_meter",
                    UnitId::Length_Meter,
                ),
            ),
            (
                "difference".into(),
                create_number_with_units_input_data(
                    "p_feet - p_meters",
                    "u_length_foot",
                    UnitId::Length_Foot,
                ),
            ),
            (
                "a".into(),
                create_boolean_basic_input_data("p_meters > p_feet"),
            ),
            (
                "b".into(),
                create_boolean_basic_input_data("p_feet > p_meters"),
            ),
        ]);

        let (result, errors) = evaluator(&unit_data(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        let Some(ComputedItem::FloatWithUnit { value: sum, unit }) = result.get("sum") else {
            panic!("expected a float with units");
        };
        assert_eq!(*unit, UnitId::Length_Meter);
        assert!((sum - 1.3048).abs() < 1e-12, "{sum}");
        let Some(ComputedItem::FloatWithUnit {
            value: difference,
            unit,
        }) = result.get("difference")
        else {
            panic!("expected a float with units");
        };
        assert_eq!(*unit, UnitId::Length_Foot);
        assert!(
            (difference - (1.0 - 3.280_839_895_013_123)).abs() < 1e-12,
            "{difference}"
        );
        check_boolean(&result["a"], true);
        check_boolean(&result["b"], false);
    }

    #[test]
    fn multiplying_and_dividing_mixed_units_is_allowed() {
        let input_data = BTreeMap::from([(
            "ratio".into(),
            create_number_basic_input_data("p_meters / p_seconds"),
        )]);

        let (result, errors) = evaluator(&unit_data(), &FunctionDefinitions::new(), &input_data);

        assert!(errors.is_empty());
        check_number_float(&result["ratio"], 1.0);
    }

    #[test]
    fn adding_or_subtracting_offset_temperatures_is_an_error() {
        let computed_data = BTreeMap::from([
            (
                "p_celsius".into(),
                ComputedItem::FloatWithUnit {
                    value: 20.0,
                    unit: UnitId::Temperature_Celsius,
                },
            ),
            (
                "p_fahrenheit".into(),
                ComputedItem::FloatWithUnit {
                    value: 50.0,
                    unit: UnitId::Temperature_Fahrenheit,
                },
            ),
            (
                "p_kelvin".into(),
                ComputedItem::FloatWithUnit {
                    value: 300.0,
                    unit: UnitId::Temperature_Kelvin,
                },
            ),
        ]);
        let input_data = BTreeMap::from([
            (
                "a".into(),
                create_number_basic_input_data("p_celsius + p_celsius"),
            ),
            (
                "b".into(),
                create_number_basic_input_data("p_celsius - p_celsius"),
            ),
            (
                "c".into(),
                create_number_basic_input_data("p_celsius + p_fahrenheit"),
            ),
            (
                "d".into(),
                create_number_basic_input_data("p_kelvin - p_fahrenheit"),
            ),
            (
                "comparison".into(),
                create_boolean_basic_input_data("p_celsius > p_fahrenheit"),
            ),
            (
                "kelvin_sum".into(),
                create_number_with_units_input_data(
                    "p_kelvin + p_kelvin",
                    "u_temperature_kelvin",
                    UnitId::Temperature_Kelvin,
                ),
            ),
        ]);

        let (result, errors) = evaluator(&computed_data, &FunctionDefinitions::new(), &input_data);

        assert_eq!(errors.len(), 4);
        for error in &errors {
            assert_eq!(
                message_key(error),
                "expression_engine_evaluation_offset_temperature_arithmetic"
            );
        }
        for key in ["a", "b", "c", "d"] {
            assert!(!result.contains_key(key), "{key} should not evaluate");
        }
        check_boolean(&result["comparison"], true);
        assert_eq!(
            result.get("kelvin_sum"),
            Some(&ComputedItem::FloatWithUnit {
                value: 600.0,
                unit: UnitId::Temperature_Kelvin,
            })
        );
    }

    #[test]
    fn drop_units_allows_combining_incompatible_units() {
        let functions =
            crate::evaluation::expression::function_definitions_default::default_function_definitions();
        let input_data = BTreeMap::from([(
            "sum".into(),
            create_number_basic_input_data("p_meters + drop_units(p_seconds)"),
        )]);

        let (result, errors) = evaluator(&unit_data(), &functions, &input_data);

        assert!(errors.is_empty());
        assert_eq!(
            result.get("sum"),
            Some(&ComputedItem::FloatWithUnit {
                value: 2.0,
                unit: UnitId::Length_Meter,
            })
        );
    }

    fn evaluate_str(
        computed_data: &BTreeMap<ShareableString, ComputedItem>,
        expression: &str,
    ) -> Result<ComputedItem, Message> {
        let source = ShareableString::from(expression);
        let parsed = string_to_expression(&source)?;
        let functions =
            crate::evaluation::expression::function_definitions_default::default_function_definitions();
        evaluate_expression(computed_data, &functions, &source, parsed)
    }

    #[test]
    fn indexing_a_non_table_value_is_an_error() {
        // Why: Indexing a scalar used to silently return the scalar itself.
        let computed_data = BTreeMap::from([("p_int".into(), ComputedItem::Integer(7))]);
        let error = evaluate_str(&computed_data, "p_int[0][1]").unwrap_err();
        assert_eq!(
            message_key(&error),
            "expression_engine_evaluation_expected_table_for_indexing"
        );
    }

    #[test]
    fn indexing_a_table_with_four_indices_is_an_error() {
        // Why: Extra indices on a table used to be silently ignored.
        let computed_data = BTreeMap::from([(
            "t".into(),
            create_table_computed_item(vec![vec![("a", 1.0)]]),
        )]);
        let error = evaluate_str(&computed_data, "t[0][a][0][a]").unwrap_err();
        assert_eq!(
            message_key(&error),
            "expression_engine_evaluation_table_index_count"
        );
    }

    #[test]
    fn map_entry_holding_a_table_can_be_indexed_further() {
        // Why: A flattened map entry consumes the first two indices; the rest index into it.
        let computed_data = BTreeMap::from([(
            "m[entry][field]".into(),
            create_table_computed_item(vec![vec![("a", 4.0)]]),
        )]);
        let result = evaluate_str(&computed_data, "m[entry][field][0][a]").unwrap();
        check_number_float(&result, 4.0);
    }

    #[test]
    fn unsupported_operator_error_uses_operator_symbol() {
        // Why: Error parameters should be user-facing, not Rust `Debug` output.
        let error = evaluate_str(&BTreeMap::new(), "true + false").unwrap_err();
        assert_eq!(
            error
                .translate_data()
                .message_params()
                .get("operator")
                .map(ShareableString::as_str),
            Some("+")
        );
    }

    #[test]
    fn expected_definition_value_error_describes_actual_value() {
        let input_data = BTreeMap::from([("x".into(), create_number_basic_input_data("2"))]);
        let (_, errors) = evaluator(&BTreeMap::new(), &FunctionDefinitions::new(), &input_data);
        assert_eq!(
            errors
                .first()
                .unwrap()
                .translate_data()
                .message_params()
                .get("actual")
                .map(ShareableString::as_str),
            Some("integer 2")
        );
    }
}
