//! TLM Q-type simulation implementation for `electric::current_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Constant DC current source (`i = p_current`, `u = c + Zc * i`).
#[derive(Debug)]
struct ElectricCurrentSource {
    /// Source current (`A`).
    current: f64,
    /// Bound `electric` port handle.
    port: PortHandle,
}

impl QComponent for ElectricCurrentSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.electric_mut(handle)?;
        node.current = self.current;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.electric_mut(handle)?;
        node.current = self.current;
        node.voltage = node
            .wave_variable
            .add(node.char_impedance.mul(self.current));
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::current_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_current` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let current = extract_number(parameters, "p_current")?;
    let port = ports.port("electric")?;
    Ok(SimulationComponent::from_q(ElectricCurrentSource {
        current,
        port,
    }))
}
