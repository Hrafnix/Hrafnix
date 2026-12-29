//! TLM C-type simulation implementation for `electric::ground` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};

/// Electric reference ground (`u = 0 V`, `c = 0`, `Zc = 0`).
#[derive(Debug)]
struct ElectricGround {
    /// Bound `electric` port handle.
    port: PortHandle,
}

impl CComponent for ElectricGround {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.electric_mut(handle)?;
        node.voltage = 0.0;
        node.wave_variable = 0.0;
        node.char_impedance = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.electric_mut(handle)?;
        node.wave_variable = 0.0;
        node.char_impedance = 0.0;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::ground` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port = ports.port("electric")?;
    Ok(SimulationComponent::from_c(ElectricGround { port }))
}
