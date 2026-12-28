//! TLM Q-type simulation implementation for `petri_net::merge` v1.

use crate::definitions::built_in_component_definition::extract_bool;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};

/// Merges a token from either `branch_1` (on `event_1`) or `branch_2` (on `event_2`) into `out_port`.
#[derive(Debug)]
struct PetriNetMerge {
    /// Whether events are rising-edge triggered.
    edge_triggered: bool,
    /// Previous `event_1` level.
    prev_e1: bool,
    /// Previous `event_2` level.
    prev_e2: bool,
    /// Bound `branch_1`.
    branch_1: PortHandle,
    /// Bound `branch_2`.
    branch_2: PortHandle,
    /// Bound `out_port`.
    out_port: PortHandle,
    /// Bound `event_1`.
    event_1: PortHandle,
    /// Bound `event_2`.
    event_2: PortHandle,
}

impl QComponent for PetriNetMerge {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let event_1 = self.event_1;
        let event_2 = self.event_2;
        self.prev_e1 = ports.signal_scalar(event_1)? >= 0.5;
        self.prev_e2 = ports.signal_scalar(event_2)? >= 0.5;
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
        let event_1 = self.event_1;
        let event_2 = self.event_2;

        let h1 = ports.signal_scalar(event_1)? >= 0.5;
        let h2 = ports.signal_scalar(event_2)? >= 0.5;
        let trig1 = if self.edge_triggered {
            h1 && !self.prev_e1
        } else {
            h1
        };
        let trig2 = if self.edge_triggered {
            h2 && !self.prev_e2
        } else {
            h2
        };
        self.prev_e1 = h1;
        self.prev_e2 = h2;

        let s_b1 = ports.petri_net(branch_1)?.state;
        let s_b2 = ports.petri_net(branch_2)?.state;
        let s_out = ports.petri_net(out_port)?.state;

        let (q_b1, q_b2, q_out) = if s_out < 0.5 && trig1 && s_b1 >= 0.5 {
            (-1.0, 0.0, 1.0)
        } else if s_out < 0.5 && trig2 && s_b2 >= 0.5 {
            (0.0, -1.0, 1.0)
        } else {
            (0.0, 0.0, 0.0)
        };

        ports.petri_net_mut(branch_1)?.flow = q_b1;
        ports.petri_net_mut(branch_2)?.flow = q_b2;
        ports.petri_net_mut(out_port)?.flow = q_out;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::merge` v1.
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
    let event_1 = ports.port("event_1")?;
    let event_2 = ports.port("event_2")?;
    Ok(SimulationComponent::from_q(PetriNetMerge {
        edge_triggered,
        prev_e1: false,
        prev_e2: false,
        branch_1,
        branch_2,
        out_port,
        event_1,
        event_2,
    }))
}
