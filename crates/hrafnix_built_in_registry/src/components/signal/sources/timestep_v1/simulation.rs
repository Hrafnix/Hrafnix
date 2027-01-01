//! Simulation implementation for `signal::timestep` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs the fixed simulation time step in seconds.
#[derive(Debug)]
struct TimeStepSource {
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for TimeStepSource {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_finite_signal_scalar(out, context.time_step())?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_finite_signal_scalar(out, context.time_step())?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::timestep` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(TimeStepSource { output }))
}
