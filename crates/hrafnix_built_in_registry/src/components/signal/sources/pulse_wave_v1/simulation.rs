//! Simulation implementation for `signal::pulse_wave` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul, Sub};

/// Periodic pulse wave with configurable frequency and duty cycle.
#[derive(Debug)]
struct PulseWaveSource {
    /// Baseline output value.
    base_value: f64,
    /// Pulse amplitude added while high.
    amplitude: f64,
    /// Wave frequency (`Hz`).
    frequency: f64,
    /// Duty cycle in `[0, 1]`.
    duty_cycle: f64,
    /// Start time (`s`).
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl PulseWaveSource {
    /// Evaluates the pulse wave at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time < self.start_time {
            return self.base_value;
        }
        let cycles = time.sub(self.start_time).mul(self.frequency);
        let phase = cycles.sub(libm::floor(cycles));
        if phase < self.duty_cycle {
            self.base_value.add(self.amplitude)
        } else {
            self.base_value
        }
    }
}

impl SignalComponent for PulseWaveSource {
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

/// Constructs a [`SimulationComponent`] for `signal::pulse_wave` v1.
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
    let duty_cycle = extract_number(parameters, "p_duty_cycle")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(PulseWaveSource {
        base_value,
        amplitude,
        frequency,
        duty_cycle,
        start_time,
        output,
    }))
}
