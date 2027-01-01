//! TLM Q-type simulation implementation for `hydraulic::flow_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Constant hydraulic volumetric flow source (`q = p_flow`, `p = max(0, c + Zc * q)`).
#[derive(Debug)]
struct HydraulicFlowSource {
    /// Imposed volumetric flow (`m^3/s`, positive out of source into connected C-node).
    flow: f64,
    /// Bound `hydraulic` port handle.
    port: PortHandle,
}

impl QComponent for HydraulicFlowSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.hydraulic_mut(handle)?;
        node.flow = self.flow;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.hydraulic_mut(handle)?;
        node.flow = self.flow;
        node.pressure = node
            .wave_variable
            .add(node.char_impedance.mul(self.flow))
            .max(0.0);
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::flow_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_flow` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let flow = extract_number(parameters, "p_flow")?;
    let port = ports.port("hydraulic")?;
    Ok(SimulationComponent::from_q(HydraulicFlowSource {
        flow,
        port,
    }))
}
