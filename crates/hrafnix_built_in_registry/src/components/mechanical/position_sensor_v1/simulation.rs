//! Simulation implementation for `mechanical::position_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads position (`m`) from a passive `PowerRead` translational mechanical node.
#[derive(Debug)]
struct PositionSensor {
    /// Bound `mechanical` read port handle.
    mechanical: PortHandle,
    /// Bound `output` scalar signal port handle.
    output: PortHandle,
}

impl SignalComponent for PositionSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let output = self.output;
        let position = ports.translational_mechanical(mechanical)?.position;
        ports.set_signal_scalar(output, position)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let output = self.output;
        let position = ports.translational_mechanical(mechanical)?.position;
        ports.set_signal_scalar(output, position)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::position_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let mechanical = ports.port("mechanical")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(PositionSensor {
        mechanical,
        output,
    }))
}
