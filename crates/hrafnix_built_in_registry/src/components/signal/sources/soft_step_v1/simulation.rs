//! Simulation implementation for `signal::soft_step` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, SignalComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Smooth sigmoidal step centered at `step_time` with transition `time_constant`.
#[derive(Debug)]
struct SoftStepSource {
    /// Baseline value before the step.
    base_value: f64,
    /// Total step amplitude.
    amplitude: f64,
    /// Center time of the smooth step (`s`).
    step_time: f64,
    /// Transition time constant (`s`).
    time_constant: f64,
    /// Bound `output` port handle.
    output: Option<PortHandle>,
}

impl SoftStepSource {
    /// Evaluates the smooth step at `time`.
    fn eval(&self, time: f64) -> f64 {
        if self.time_constant <= 0.0 {
            return if time >= self.step_time {
                self.base_value.add(self.amplitude)
            } else {
                self.base_value
            };
        }
        let arg = 2.0_f64.mul(time.sub(self.step_time)).div(self.time_constant);
        let frac = 0.5_f64.mul(1.0_f64.add(libm::tanh(arg)));
        self.base_value.add(self.amplitude.mul(frac))
    }
}

impl SignalComponent for SoftStepSource {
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

/// Constructs a [`SimulationComponent`] for `signal::soft_step` v1.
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
    let step_time = extract_number(parameters, "p_step_time")?;
    let time_constant = extract_number(parameters, "p_time_constant")?;
    Ok(SimulationComponent::from_signal(SoftStepSource {
        base_value,
        amplitude,
        step_time,
        time_constant,
        output: None,
    }))
}
