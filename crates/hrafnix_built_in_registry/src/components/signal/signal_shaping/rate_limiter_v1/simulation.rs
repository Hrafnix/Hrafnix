//! Simulation implementation for `signal::rate_limiter` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul, Neg, Sub};

/// Limits the rising and falling slew rate of a scalar input signal.
#[derive(Debug)]
struct RateLimiter {
    /// Maximum positive slope (`units / s`).
    max_increase: f64,
    /// Maximum negative slope magnitude (`units / s`).
    max_decrease: f64,
    /// Previous rate-limited output value.
    prev_output: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for RateLimiter {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        self.prev_output = ports.signal_scalar(input)?;
        ports.set_signal_scalar(output, self.prev_output)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let target = ports.signal_scalar(input)?;
        let max_up = self.max_increase.abs().mul(context.time_step());
        let max_down = self.max_decrease.abs().mul(context.time_step()).neg();
        let delta = target.sub(self.prev_output).clamp(max_down, max_up);
        let next = self.prev_output.add(delta);
        self.prev_output = next;
        ports.set_signal_scalar(output, next)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::rate_limiter` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let max_increase = extract_number(parameters, "p_maximum_increase_rate")?;
    let max_decrease = extract_number(parameters, "p_maximum_decrease_rate")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(RateLimiter {
        max_increase,
        max_decrease,
        prev_output: 0.0,
        input,
        output,
    }))
}
