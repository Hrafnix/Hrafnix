//! TLM Q-type simulation implementation for `mechanical::fixed_support_multi_port` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, QComponent, SimulationComponent,
    SimulationContext,
};

/// Multi-port stationary translational mechanical boundary (`v = 0`, `x = p_position`, `f = c`).
#[derive(Debug)]
struct FixedSupportMultiPort {
    /// Fixed position (`m`).
    position: f64,
    /// Bound `mechanical` multiport handle.
    port: Option<MultiPortHandle>,
}

impl QComponent for FixedSupportMultiPort {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        if let Some(handle) = self.port {
            let count = ports.multi_port_len(handle)?;
            for i in 0..count {
                let node = ports.translational_mechanical_subport_mut(handle, i)?;
                node.position = self.position;
                node.velocity = 0.0;
                node.equivalent_mass = 1.0;
            }
        }
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        if let Some(handle) = self.port {
            let count = ports.multi_port_len(handle)?;
            for i in 0..count {
                let node = ports.translational_mechanical_subport_mut(handle, i)?;
                node.position = self.position;
                node.velocity = 0.0;
                node.force = node.wave_variable;
                node.equivalent_mass = 1.0;
            }
        }
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::fixed_support_multi_port` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_position` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let position = extract_number(parameters, "p_position")?;
    let port = ports.multi_port("mechanical").ok();
    Ok(SimulationComponent::from_q(FixedSupportMultiPort {
        position,
        port,
    }))
}
