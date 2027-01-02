//! Simulation implementation for `signal::stop_simulation` v1.

use crate::definitions::built_in_component_definition::{extract_number, extract_string};
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Comparison operator used by [`StopSimulation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComparisonOp {
    /// `input < threshold`
    LessThan,
    /// `input <= threshold`
    LessThanOrEqual,
    /// `input > threshold`
    GreaterThan,
    /// `input >= threshold`
    GreaterThanOrEqual,
}

/// Halts the simulation with a diagnostic when `input` satisfies the configured comparison.
#[derive(Debug)]
struct StopSimulation {
    /// Selected comparison operator.
    comparison: ComparisonOp,
    /// Trigger threshold.
    threshold: f64,
    /// Optional custom stop message.
    stop_message: String,
    /// Bound `input` port handle.
    input: PortHandle,
}

impl StopSimulation {
    /// Returns whether `value` triggers the stop condition.
    fn triggered(&self, value: f64) -> bool {
        match self.comparison {
            ComparisonOp::LessThan => value < self.threshold,
            ComparisonOp::LessThanOrEqual => value <= self.threshold,
            ComparisonOp::GreaterThan => value > self.threshold,
            ComparisonOp::GreaterThanOrEqual => value >= self.threshold,
        }
    }
}

impl SignalComponent for StopSimulation {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let value = ports.signal_scalar(input)?;
        if self.triggered(value) {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_stopped_by_component",
                )
                .with_param("message", self.stop_message.clone())
                .build(),
            );
            return Err(errors);
        }
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::stop_simulation` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let comparison_str = extract_string(parameters, "p_comparison")?;
    let comparison = match comparison_str.as_str() {
        "less_than" => ComparisonOp::LessThan,
        "less_than_or_equal" => ComparisonOp::LessThanOrEqual,
        "greater_than_or_equal" => ComparisonOp::GreaterThanOrEqual,
        _ => ComparisonOp::GreaterThan,
    };
    let threshold = extract_number(parameters, "p_threshold")?;
    let stop_message = extract_string(parameters, "p_stop_message")?;
    let input = ports.port("input")?;
    Ok(SimulationComponent::from_signal(StopSimulation {
        comparison,
        threshold,
        stop_message,
        input,
    }))
}
