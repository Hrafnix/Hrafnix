//! TLM Q-type simulation implementation for `petri_net::final_transition` v1.

use crate::definitions::built_in_component_definition::extract_bool;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};

/// Consumes a token from `petri_net` when `event` triggers.
#[derive(Debug)]
struct PetriNetFinalTransition {
    /// Whether to trigger on rising edges (`true`) or high levels (`false`).
    edge_triggered: bool,
    /// Previous `event` level.
    prev_event: bool,
    /// Bound `petri_net` port handle.
    petri_net: PortHandle,
    /// Bound `event` signal input.
    event: PortHandle,
}

impl QComponent for PetriNetFinalTransition {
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
        let petri_net = self.petri_net;
        let event_port = self.event;

        let high = ports.signal_scalar(event_port)? >= 0.5;
        let triggered = if self.edge_triggered {
            high && !self.prev_event
        } else {
            high
        };
        self.prev_event = high;

        let s = ports.petri_net(petri_net)?.state;
        ports.petri_net_mut(petri_net)?.flow = if triggered && s >= 0.5 { -1.0 } else { 0.0 };
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::final_transition` v1.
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
    let petri_net = ports.port("petri_net")?;
    let event = ports.port("event")?;
    Ok(SimulationComponent::from_q(PetriNetFinalTransition {
        edge_triggered,
        prev_event: false,
        petri_net,
        event,
    }))
}
