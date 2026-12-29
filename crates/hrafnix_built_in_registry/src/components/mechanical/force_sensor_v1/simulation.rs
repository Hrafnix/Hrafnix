//! Simulation implementation for `mechanical::force_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads force (`N`) from a passive `PowerRead` translational mechanical node.
#[derive(Debug)]
struct ForceSensor {
    /// Bound `mechanical` read port handle.
    mechanical: PortHandle,
    /// Bound `output` scalar signal port handle.
    output: PortHandle,
}

impl SignalComponent for ForceSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let output = self.output;
        let force = ports.translational_mechanical(mechanical)?.force;
        ports.set_signal_scalar(output, force)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let output = self.output;
        let force = ports.translational_mechanical(mechanical)?.force;
        ports.set_signal_scalar(output, force)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::force_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let mechanical = ports.port("mechanical")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(ForceSensor {
        mechanical,
        output,
    }))
}
