//! Simulation implementation for `signal::constant` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs a constant scalar value.
#[derive(Debug)]
struct ConstantSource {
    /// Constant output value.
    value: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for ConstantSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_finite_signal_scalar(out, self.value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_finite_signal_scalar(out, self.value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::constant` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_value` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let value = extract_number(parameters, "p_value")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(ConstantSource {
        value,
        output,
    }))
}
