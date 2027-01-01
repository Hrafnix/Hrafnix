//! TLM C-type simulation implementation for `petri_net::connector` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::Add;

/// Two-port Petri-net connector place forwarding token state between `a` and `b`.
#[derive(Debug)]
struct PetriNetConnector {
    /// Current token state (`0.0` or `1.0`).
    state: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl CComponent for PetriNetConnector {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        ports.petri_net_mut(port_a)?.state = self.state;
        ports.petri_net_mut(port_b)?.state = self.state;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let total = self
            .state
            .add(ports.petri_net(port_a)?.flow)
            .add(ports.petri_net(port_b)?.flow);
        self.state = if total >= 0.5 { 1.0 } else { 0.0 };
        ports.petri_net_mut(port_a)?.state = self.state;
        ports.petri_net_mut(port_b)?.state = self.state;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::connector` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_c(PetriNetConnector {
        state: 0.0,
        port_a,
        port_b,
    }))
}
