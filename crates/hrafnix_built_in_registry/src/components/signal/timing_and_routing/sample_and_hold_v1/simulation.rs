//! Simulation implementation for `signal::sample_and_hold` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Add;

/// Zero-order sample-and-hold block refreshing `output` every `sample_period` seconds.
#[derive(Debug)]
struct SampleAndHold {
    /// Sampling interval (`s`).
    sample_period: f64,
    /// Last sampled value.
    held_value: f64,
    /// Next simulation time at which to sample (`s`).
    next_sample_time: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for SampleAndHold {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        self.held_value = ports.signal_scalar(input)?;
        self.next_sample_time = context.time().add(self.sample_period);
        ports.set_signal_scalar(output, self.held_value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        if self.sample_period <= 0.0 || context.time() >= self.next_sample_time {
            self.held_value = ports.signal_scalar(input)?;
            if self.sample_period > 0.0 {
                while self.next_sample_time <= context.time() {
                    self.next_sample_time = self.next_sample_time.add(self.sample_period);
                }
            }
        }
        ports.set_signal_scalar(output, self.held_value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sample_and_hold` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_sample_period` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let sample_period = extract_number(parameters, "p_sample_period")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SampleAndHold {
        sample_period,
        held_value: 0.0,
        next_sample_time: 0.0,
        input,
        output,
    }))
}
