//! TLM Q-type simulation implementation for `hydraulic::plug` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};

/// Closed hydraulic end-cap (`q = 0`, `p = max(0, c)`).
#[derive(Debug)]
struct HydraulicPlug {
    /// Bound `hydraulic` port.
    port: PortHandle,
}

impl QComponent for HydraulicPlug {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        ports.hydraulic_mut(handle)?.flow = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.hydraulic_mut(handle)?;
        node.flow = 0.0;
        node.pressure = node.wave_variable.max(0.0);
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::plug` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port = ports.port("hydraulic")?;
    Ok(SimulationComponent::from_q(HydraulicPlug { port }))
}
