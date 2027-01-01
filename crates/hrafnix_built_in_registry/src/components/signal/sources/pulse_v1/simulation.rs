//! Simulation implementation for `signal::pulse` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Add;

/// Outputs `base_value + amplitude` for `start_time <= t <= stop_time`, else `base_value`.
#[derive(Debug)]
struct PulseSource {
    /// Baseline output outside the pulse window.
    base_value: f64,
    /// Pulse amplitude added during the pulse window.
    amplitude: f64,
    /// Pulse start time (`s`).
    start_time: f64,
    /// Pulse stop time (`s`).
    stop_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl PulseSource {
    /// Evaluates the pulse signal at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time >= self.start_time && time <= self.stop_time {
            self.base_value.add(self.amplitude)
        } else {
            self.base_value
        }
    }
}

impl SignalComponent for PulseSource {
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

/// Constructs a [`SimulationComponent`] for `signal::pulse` v1.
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
    let start_time = extract_number(parameters, "p_start_time")?;
    let stop_time = extract_number(parameters, "p_stop_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(PulseSource {
        base_value,
        amplitude,
        start_time,
        stop_time,
        output,
    }))
}
