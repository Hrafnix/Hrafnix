//! Simulation implementation for `signal::step_exponential_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, SignalComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Exponentially delayed step: `base_value + amplitude * (1 - exp(-(t - step_time) / tau))`.
#[derive(Debug)]
struct StepExponentialDelaySource {
    /// Baseline value before `step_time`.
    base_value: f64,
    /// Asymptotic step amplitude.
    amplitude: f64,
    /// Exponential time constant `tau` (`s`).
    time_constant: f64,
    /// Step start time (`s`).
    step_time: f64,
    /// Bound `output` port handle.
    output: Option<PortHandle>,
}

impl StepExponentialDelaySource {
    /// Evaluates the exponentially delayed step at `time`.
    fn eval(&self, time: f64) -> f64 {
        if time < self.step_time {
            return self.base_value;
        }
        if self.time_constant <= 0.0 {
            return self.base_value.add(self.amplitude);
        }
        let decay = libm::exp(time.sub(self.step_time).div(self.time_constant).neg());
        self.base_value
            .add(self.amplitude.mul(1.0_f64.sub(decay)))
    }
}

impl SignalComponent for StepExponentialDelaySource {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = ports.port("output")?;
        self.output = Some(out);
        ports.set_signal_scalar(out, self.eval(context.time()))?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = match self.output {
            Some(handle) => handle,
            None => ports.port("output")?,
        };
        ports.set_signal_scalar(out, self.eval(context.time()))?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::step_exponential_delay` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let base_value = extract_number(parameters, "p_base_value")?;
    let amplitude = extract_number(parameters, "p_amplitude")?;
    let time_constant = extract_number(parameters, "p_time_constant")?;
    let step_time = extract_number(parameters, "p_step_time")?;
    Ok(SimulationComponent::from_signal(
        StepExponentialDelaySource {
            base_value,
            amplitude,
            time_constant,
            step_time,
            output: None,
        },
    ))
}
