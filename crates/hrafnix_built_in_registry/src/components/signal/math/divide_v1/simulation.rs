//! Simulation implementation for `signal::divide` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Div;

/// Divides the first scalar input by the second (`in1 / in2`), rejecting division by zero.
#[derive(Debug)]
struct Divide {
    /// Bound `in1` (numerator) port handle.
    in1: PortHandle,
    /// Bound `in2` (denominator) port handle.
    in2: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Divide {
    /// Evaluates `numerator / denominator`, returning a diagnostic error if `denominator == 0.0`.
    fn checked_div(numerator: f64, denominator: f64) -> Result<f64, MessageCollector> {
        if denominator == 0.0 {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_divide_by_zero",
                )
                .build(),
            );
            return Err(errors);
        }
        Ok(numerator.div(denominator))
    }
}

impl SignalComponent for Divide {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let denom = ports.signal_scalar(in2)?;
        if denom != 0.0 {
            let value = ports.signal_scalar(in1)?.div(denom);
            ports.set_signal_scalar(output, value)?;
        }
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let value = Self::checked_div(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?)?;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::divide` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Divide {
        in1,
        in2,
        output,
    }))
}
