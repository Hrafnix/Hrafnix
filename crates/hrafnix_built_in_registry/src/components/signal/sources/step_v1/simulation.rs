//! Simulation implementation for `signal::step` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Add;

/// Outputs `base_value` for `t < step_time` and `base_value + amplitude` for `t >= step_time`.
#[derive(Debug)]
struct StepSource {
    /// Initial output before `step_time`.
    base_value: f64,
    /// Step increment added at `step_time`.
    amplitude: f64,
    /// Time in seconds at which the step occurs.
    step_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl StepSource {
    /// Evaluates the step signal at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time >= self.step_time {
            self.base_value.add(self.amplitude)
        } else {
            self.base_value
        }
    }
}

impl SignalComponent for StepSource {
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

/// Constructs a [`SimulationComponent`] for `signal::step` v1.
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
    let amplitude = extract_number(parameters, "p_amplitude")?;
    let step_time = extract_number(parameters, "p_step_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(StepSource {
        base_value,
        amplitude,
        step_time,
        output,
    }))
}
