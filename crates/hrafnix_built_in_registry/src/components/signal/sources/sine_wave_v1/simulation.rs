//! Simulation implementation for `signal::sine_wave` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul, Sub};

/// Outputs `offset` before `start_time`, and `offset + amplitude * sin(2 * pi * f * (t - start_time))`
/// for `t >= start_time`.
#[derive(Debug)]
struct SineWaveSource {
    /// Frequency in Hertz.
    frequency: f64,
    /// Sine wave amplitude.
    amplitude: f64,
    /// Constant DC offset.
    offset: f64,
    /// Start time in seconds.
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SineWaveSource {
    /// Evaluates the sine wave at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time < self.start_time {
            self.offset
        } else {
            let phase = std::f64::consts::TAU
                .mul(self.frequency)
                .mul(time.sub(self.start_time));
            self.offset.add(self.amplitude.mul(libm::sin(phase)))
        }
    }
}

impl SignalComponent for SineWaveSource {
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

/// Constructs a [`SimulationComponent`] for `signal::sine_wave` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let frequency = extract_number(parameters, "p_frequency")?;
    let amplitude = extract_number(parameters, "p_amplitude")?;
    let offset = extract_number(parameters, "p_offset")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SineWaveSource {
        frequency,
        amplitude,
        offset,
        start_time,
        output,
    }))
}
