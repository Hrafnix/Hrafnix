//! TLM Q-type simulation implementation for `petri_net::edge` v1.

use crate::definitions::built_in_component_definition::extract_bool;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};

/// Petri-net transition edge moving a token from `a` to `b` when `event` triggers.
#[derive(Debug)]
struct PetriNetEdge {
    /// Whether to trigger on rising edges (`true`) or high levels (`false`).
    edge_triggered: bool,
    /// Previous `event` level for rising-edge detection.
    prev_event: bool,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `event` signal input.
    event: PortHandle,
}

impl QComponent for PetriNetEdge {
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
        let port_a = self.port_a;
        let port_b = self.port_b;
        let event_port = self.event;

        let high = ports.signal_scalar(event_port)? >= 0.5;
        let triggered = if self.edge_triggered {
            high && !self.prev_event
        } else {
            high
        };
        self.prev_event = high;

        let s_a = ports.petri_net(port_a)?.state;
        let s_b = ports.petri_net(port_b)?.state;
        let (q_a, q_b) = if triggered && s_a >= 0.5 && s_b < 0.5 {
            (-1.0, 1.0)
        } else {
            (0.0, 0.0)
        };
        ports.petri_net_mut(port_a)?.flow = q_a;
        ports.petri_net_mut(port_b)?.flow = q_b;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::edge` v1.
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
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let event = ports.port("event")?;
    Ok(SimulationComponent::from_q(PetriNetEdge {
        edge_triggered,
        prev_event: false,
        port_a,
        port_b,
        event,
    }))
}
