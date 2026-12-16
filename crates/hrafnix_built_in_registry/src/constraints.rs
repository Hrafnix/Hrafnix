use hrafnix_expression_engine::prelude::{ComputedItem, ParameterObjectComputedData};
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
