//! TLM C-type simulation implementation for `mechanical::torque_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};

/// Constant rotational torque source (`c = p_torque`, `Zc = 0`).
#[derive(Debug)]
struct TorqueSource {
    /// Imposed torque (`N*m`).
    torque: f64,
    /// Bound `mechanical` port handle.
    port: PortHandle,
}

impl CComponent for TorqueSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.rotational_mechanical_mut(handle)?;
        node.torque = self.torque;
        node.wave_variable = self.torque;
        node.char_impedance = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.rotational_mechanical_mut(handle)?;
        node.wave_variable = self.torque;
        node.char_impedance = 0.0;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::torque_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_torque` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let torque = extract_number(parameters, "p_torque")?;
    let port = ports.port("mechanical")?;
    Ok(SimulationComponent::from_c(TorqueSource { torque, port }))
}
