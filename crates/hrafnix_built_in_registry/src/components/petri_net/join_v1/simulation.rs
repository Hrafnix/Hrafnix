//! TLM Q-type simulation implementation for `petri_net::join` v1.

use crate::definitions::built_in_component_definition::extract_bool;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};

/// Synchronizes tokens from both `branch_1` and `branch_2` into `out_port` when `event` triggers.
#[derive(Debug)]
struct PetriNetJoin {
    /// Whether `event` is rising-edge triggered.
    edge_triggered: bool,
    /// Previous `event` level.
    prev_event: bool,
    /// Bound `branch_1`.
    branch_1: PortHandle,
    /// Bound `branch_2`.
    branch_2: PortHandle,
    /// Bound `out_port`.
    out_port: PortHandle,
    /// Bound `event`.
    event: PortHandle,
}

impl QComponent for PetriNetJoin {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let event = self.event;
        self.prev_event = ports.signal_scalar(event)? >= 0.5;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let branch_1 = self.branch_1;
        let branch_2 = self.branch_2;
        let out_port = self.out_port;
        let event_port = self.event;

        let high = ports.signal_scalar(event_port)? >= 0.5;
        let triggered = if self.edge_triggered {
            high && !self.prev_event
        } else {
            high
        };
        self.prev_event = high;

        let fire = triggered
            && ports.petri_net(branch_1)?.state >= 0.5
            && ports.petri_net(branch_2)?.state >= 0.5
            && ports.petri_net(out_port)?.state < 0.5;
        let (q_b, q_out) = if fire { (-1.0, 1.0) } else { (0.0, 0.0) };

        ports.petri_net_mut(branch_1)?.flow = q_b;
        ports.petri_net_mut(branch_2)?.flow = q_b;
        ports.petri_net_mut(out_port)?.flow = q_out;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::join` v1.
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
    let branch_1 = ports.port("branch_1")?;
    let branch_2 = ports.port("branch_2")?;
    let out_port = ports.port("out_port")?;
    let event = ports.port("event")?;
    Ok(SimulationComponent::from_q(PetriNetJoin {
        edge_triggered,
        prev_event: false,
        branch_1,
        branch_2,
        out_port,
        event,
    }))
}
