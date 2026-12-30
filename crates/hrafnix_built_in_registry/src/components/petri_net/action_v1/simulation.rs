//! TLM C-type simulation implementation for `petri_net::action` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::Add;

/// Two-port Petri-net action place emitting binary token `state` (`0.0` or `1.0`).
#[derive(Debug)]
struct PetriNetAction {
    /// Current token state (`0.0` or `1.0`).
    state: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `state` signal output port.
    state_port: PortHandle,
}

impl CComponent for PetriNetAction {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let state_port = self.state_port;

        ports.petri_net_mut(port_a)?.state = self.state;
        ports.petri_net_mut(port_b)?.state = self.state;
        ports.set_signal_scalar(state_port, self.state)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let state_port = self.state_port;

        let total = self
            .state
            .add(ports.petri_net(port_a)?.flow)
            .add(ports.petri_net(port_b)?.flow);
        self.state = if total >= 0.5 { 1.0 } else { 0.0 };

        ports.petri_net_mut(port_a)?.state = self.state;
        ports.petri_net_mut(port_b)?.state = self.state;
        ports.set_signal_scalar(state_port, self.state)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::action` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let state_port = ports.port("state")?;
    Ok(SimulationComponent::from_c(PetriNetAction {
        state: 0.0,
        port_a,
        port_b,
        state_port,
    }))
}
