//! Simulation implementation for `signal::gain` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Mul;

/// Multiplies a scalar input signal by a constant gain.
#[derive(Debug)]
struct Gain {
    /// Constant scalar multiplier.
    factor: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for Gain {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = ports.signal_scalar(input)?;
        ports.set_finite_signal_scalar(output, value.mul(self.factor))?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = ports.signal_scalar(input)?;
        ports.set_finite_signal_scalar(output, value.mul(self.factor))?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::gain` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_gain` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let factor = extract_number(parameters, "p_gain")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Gain {
        factor,
        input,
        output,
    }))
}
