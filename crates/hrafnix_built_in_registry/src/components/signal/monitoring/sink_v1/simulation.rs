//! Simulation implementation for `signal::sink` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, SignalComponent, SimulationComponent, SimulationContext,
};

/// Consumes connected scalar signals without producing an output.
#[derive(Debug)]
struct SignalSink;

impl SignalComponent for SignalSink {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sink` v1.
#[allow(clippy::unnecessary_wraps)]
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    _ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    Ok(SimulationComponent::from_signal(SignalSink))
}
