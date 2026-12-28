//! TLM C-type simulation implementation for `petri_net::final_node` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, MultiPortHandle, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::Add;

/// Absorbing multi-port Petri-net final place.
#[derive(Debug)]
struct PetriNetFinalNode {
    /// Current token state (`0.0` or `1.0`).
    state: f64,
    /// Bound `petri_net` multiport handle.
    petri_net: Option<MultiPortHandle>,
    /// Bound `state` signal output port.
    state_port: Option<PortHandle>,
}

impl CComponent for PetriNetFinalNode {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.petri_net = ports.multi_port("petri_net").ok();
        let state_port = ports.port("state")?;
        self.state_port = Some(state_port);
        if let Some(handle) = self.petri_net {
            let count = ports.multi_port_len(handle)?;
            for i in 0..count {
                ports.petri_net_subport_mut(handle, i)?.state = self.state;
            }
        }
        ports.set_signal_scalar(state_port, self.state)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let state_port = match self.state_port {
            Some(handle) => handle,
            None => ports.port("state")?,
        };

        let mut total = self.state;
        if let Some(handle) = self.petri_net {
            let count = ports.multi_port_len(handle)?;
            for i in 0..count {
                let flow = ports.petri_net_subport_mut(handle, i)?.flow;
                total = total.add(flow);
            }
            self.state = if self.state >= 0.5 || total >= 0.5 { 1.0 } else { 0.0 };
            for i in 0..count {
                ports.petri_net_subport_mut(handle, i)?.state = self.state;
            }
        }
        ports.set_signal_scalar(state_port, self.state)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::final_node` v1.
#[allow(clippy::unnecessary_wraps)]
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    Ok(SimulationComponent::from_c(PetriNetFinalNode {
        state: 0.0,
        petri_net: None,
        state_port: None,
    }))
}
