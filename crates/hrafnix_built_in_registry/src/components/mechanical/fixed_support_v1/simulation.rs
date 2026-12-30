//! TLM Q-type simulation implementation for `mechanical::fixed_support` v1
//! (based on Hopsan's `MechanicFixedPosition`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};

/// Stationary boundary for 1D translational mechanical motion (Hopsan `MechanicFixedPosition`).
#[derive(Debug)]
struct FixedSupport {
    /// Fixed boundary position in meters.
    position: f64,
    /// Equivalent mass reported on the node (`1.0 kg`, matching Hopsan default).
    equivalent_mass: f64,
    /// Bound `mechanical` port handle.
    port: PortHandle,
}

impl QComponent for FixedSupport {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.translational_mechanical_mut(handle)?;
        node.position = self.position;
        node.velocity = 0.0;
        node.equivalent_mass = self.equivalent_mass;
        Ok(())
    }

    fn post_initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.translational_mechanical_mut(handle)?;
        node.force = node.wave_variable;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.translational_mechanical_mut(handle)?;
        // Stationary boundary: v = 0, so f = c + Zc * 0 = c.
        node.position = self.position;
        node.velocity = 0.0;
        node.force = node.wave_variable;
        node.equivalent_mass = self.equivalent_mass;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::fixed_support` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_position` cannot be read in meters.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let position = extract_number(parameters, "p_position")?;
    let port = ports.port("mechanical")?;
    Ok(SimulationComponent::from_q(FixedSupport {
        position,
        equivalent_mass: 1.0,
        port,
    }))
}
