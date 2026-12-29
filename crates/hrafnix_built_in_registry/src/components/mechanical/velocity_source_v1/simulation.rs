//! TLM Q-type simulation implementation for `mechanical::velocity_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Constant translational velocity source (`v = p_velocity`, `x += v * dt`, `f = c + Zc * v`).
#[derive(Debug)]
struct VelocitySource {
    /// Imposed linear velocity (`m/s`).
    velocity: f64,
    /// Integrated position (`m`).
    position: f64,
    /// Bound `mechanical` port handle.
    port: PortHandle,
}

impl QComponent for VelocitySource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.translational_mechanical_mut(handle)?;
        self.position = node.position;
        node.velocity = self.velocity;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        self.position = self.position.add(self.velocity.mul(context.time_step()));
        let node = ports.translational_mechanical_mut(handle)?;
        node.velocity = self.velocity;
        node.position = self.position;
        node.force = node
            .wave_variable
            .add(node.char_impedance.mul(self.velocity));
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::velocity_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_velocity` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let velocity = extract_number(parameters, "p_velocity")?;
    let port = ports.port("mechanical")?;
    Ok(SimulationComponent::from_q(VelocitySource {
        velocity,
        position: 0.0,
        port,
    }))
}
