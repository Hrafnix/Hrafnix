//! TLM Q-type simulation implementation for `petri_net::merge_multi` v1.

use crate::definitions::built_in_component_definition::extract_bool;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, PortHandle, QComponent, SimulationComponent,
    SimulationContext,
};

/// Merges a token from the first active branch in `branches` into `out_port` when `event` triggers.
#[derive(Debug)]
struct PetriNetMergeMulti {
    /// Whether `event` is rising-edge triggered.
    edge_triggered: bool,
    /// Previous `event` level.
    prev_event: bool,
    /// Bound `branches` multiport.
    branches: Option<MultiPortHandle>,
    /// Bound `out_port`.
    out_port: PortHandle,
    /// Bound `event`.
    event: PortHandle,
}

impl QComponent for PetriNetMergeMulti {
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
        let out_port = self.out_port;
        let event_port = self.event;

        let high = ports.signal_scalar(event_port)? >= 0.5;
        let triggered = if self.edge_triggered {
            high && !self.prev_event
        } else {
            high
        };
        self.prev_event = high;

        let can_receive = triggered && ports.petri_net(out_port)?.state < 0.5;
        let mut fired_index: Option<usize> = None;

        if let Some(branches) = self.branches {
            let count = ports.multi_port_len(branches)?;
            if can_receive {
                for i in 0..count {
                    if ports.petri_net_subport_mut(branches, i)?.state >= 0.5 {
                        fired_index = Some(i);
                        break;
                    }
                }
            }
            for i in 0..count {
                ports.petri_net_subport_mut(branches, i)?.flow =
                    if fired_index == Some(i) { -1.0 } else { 0.0 };
            }
        }

        ports.petri_net_mut(out_port)?.flow = if fired_index.is_some() { 1.0 } else { 0.0 };
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `petri_net::merge_multi` v1.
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
    let branches = ports.multi_port("branches").ok();
    let out_port = ports.port("out_port")?;
    let event = ports.port("event")?;
    Ok(SimulationComponent::from_q(PetriNetMergeMulti {
        edge_triggered,
        prev_event: false,
        branches,
        out_port,
        event,
    }))
}
