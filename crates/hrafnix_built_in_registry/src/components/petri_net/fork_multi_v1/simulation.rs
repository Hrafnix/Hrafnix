//! TLM Q-type simulation implementation for `petri_net::fork_multi` v1.

use crate::definitions::built_in_component_definition::extract_bool;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, PortHandle, QComponent, SimulationComponent,
    SimulationContext,
};

/// Forks one token from `in_port` into all connected `branches` when `event` triggers.
#[derive(Debug)]
struct PetriNetForkMulti {
    /// Whether `event` is rising-edge triggered.
    edge_triggered: bool,
    /// Previous `event` level.
    prev_event: bool,
    /// Bound `in_port`.
    in_port: PortHandle,
    /// Bound `branches` multiport.
    branches: Option<MultiPortHandle>,
    /// Bound `event`.
    event: PortHandle,
    /// Bound `state` signal output.
    state_port: PortHandle,
}

impl QComponent for PetriNetForkMulti {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let event = self.event;
        let state_port = self.state_port;
        self.prev_event = ports.signal_scalar(event)? >= 0.5;
        ports.set_signal_scalar(state_port, 0.0)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in_port = self.in_port;
        let event_port = self.event;
        let state_port = self.state_port;

        let high = ports.signal_scalar(event_port)? >= 0.5;
        let triggered = if self.edge_triggered {
            high && !self.prev_event
        } else {
            high
        };
        self.prev_event = high;

        let mut can_fire = triggered && ports.petri_net(in_port)?.state >= 0.5;
        if let Some(branches) = self.branches {
            let count = ports.multi_port_len(branches)?;
            for i in 0..count {
                if ports.petri_net_subport_mut(branches, i)?.state >= 0.5 {
                    can_fire = false;
                }
            }
            let (q_in, q_b) = if can_fire && count > 0 {
                (-1.0, 1.0)
            } else {
                (0.0, 0.0)
            };
            ports.petri_net_mut(in_port)?.flow = q_in;
            for i in 0..count {
                ports.petri_net_subport_mut(branches, i)?.flow = q_b;
            }
            ports.set_signal_scalar(state_port, if can_fire && count > 0 { 1.0 } else { 0.0 })?;
        } else {
            ports.petri_net_mut(in_port)?.flow = 0.0;
            ports.set_signal_scalar(state_port, 0.0)?;
        }
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::fork_multi` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_edge_triggered` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let edge_triggered = extract_bool(parameters, "p_edge_triggered")?;
    let in_port = ports.port("in_port")?;
    let branches = ports.multi_port("branches").ok();
    let event = ports.port("event")?;
    let state_port = ports.port("state")?;
    Ok(SimulationComponent::from_q(PetriNetForkMulti {
        edge_triggered,
        prev_event: false,
        in_port,
        branches,
        event,
        state_port,
    }))
}
