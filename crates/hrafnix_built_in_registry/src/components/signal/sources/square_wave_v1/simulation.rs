//! Simulation implementation for `signal::square_wave` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul, Sub};

/// Symmetric square wave alternating between `base_value + amplitude` and `base_value - amplitude`.
#[derive(Debug)]
struct SquareWaveSource {
    /// Baseline offset value.
    base_value: f64,
    /// Wave amplitude.
    amplitude: f64,
    /// Wave frequency (`Hz`).
    frequency: f64,
    /// Start time (`s`).
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SquareWaveSource {
    /// Evaluates the square wave at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time < self.start_time {
            return self.base_value;
        }
        let cycles = time.sub(self.start_time).mul(self.frequency);
        let phase = cycles.sub(libm::floor(cycles));
        if phase < 0.5 {
            self.base_value.add(self.amplitude)
        } else {
            self.base_value.sub(self.amplitude)
        }
    }
}

impl SignalComponent for SquareWaveSource {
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

/// Constructs a [`SimulationComponent`] for `signal::square_wave` v1.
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
    let frequency = extract_number(parameters, "p_frequency")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SquareWaveSource {
        base_value,
        amplitude,
        frequency,
        start_time,
        output,
    }))
}
