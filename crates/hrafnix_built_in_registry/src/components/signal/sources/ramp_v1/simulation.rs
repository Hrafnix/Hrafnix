//! Simulation implementation for `signal::ramp` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Outputs `base_value` before `start_time`, ramps linearly by `amplitude` until `stop_time`,
/// and holds `base_value + amplitude` thereafter.
#[derive(Debug)]
struct RampSource {
    /// Initial output before `start_time`.
    base_value: f64,
    /// Total ramp change between `start_time` and `stop_time`.
    amplitude: f64,
    /// Ramp start time in seconds.
    start_time: f64,
    /// Ramp stop time in seconds.
    stop_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl RampSource {
    /// Evaluates the ramp signal at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time <= self.start_time {
            self.base_value
        } else if time >= self.stop_time {
            self.base_value.add(self.amplitude)
        } else {
            let span = self.stop_time.sub(self.start_time);
            if span <= 0.0 {
                self.base_value.add(self.amplitude)
            } else {
                self.base_value
                    .add(self.amplitude.mul(time.sub(self.start_time).div(span)))
            }
        }
    }
}

impl SignalComponent for RampSource {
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

/// Constructs a [`SimulationComponent`] for `signal::ramp` v1.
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
    Ok(SimulationComponent::from_signal(RampSource {
        base_value,
        amplitude,
        start_time,
        stop_time,
        output,
    }))
}
