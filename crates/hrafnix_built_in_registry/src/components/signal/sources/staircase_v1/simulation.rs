//! Simulation implementation for `signal::staircase` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Staircase signal increasing by `step_height` every `step_period` seconds starting at `start_time`.
#[derive(Debug)]
struct StaircaseSource {
    /// Initial baseline value.
    base_value: f64,
    /// Increment per step.
    step_height: f64,
    /// Time interval between steps (`s`).
    step_period: f64,
    /// First step start time (`s`).
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl StaircaseSource {
    /// Evaluates the staircase signal at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time < self.start_time || self.step_period <= 0.0 {
            return self.base_value;
        }
        let steps = libm::floor(time.sub(self.start_time).div(self.step_period)).add(1.0);
        self.base_value.add(steps.mul(self.step_height))
    }
}

impl SignalComponent for StaircaseSource {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_signal_scalar(out, self.eval(context.time()))?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_signal_scalar(out, self.eval(context.time()))?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::staircase` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let base_value = extract_number(parameters, "p_base_value")?;
    let step_height = extract_number(parameters, "p_step_height")?;
    let step_period = extract_number(parameters, "p_step_period")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(StaircaseSource {
        base_value,
        step_height,
        step_period,
        start_time,
        output,
    }))
}
