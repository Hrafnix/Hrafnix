//! TLM Q-type simulation implementation for `mechanical::angular_velocity_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Constant angular velocity source (`w = p_angular_velocity`, `theta += w * dt`, `tau = c + Zc * w`).
#[derive(Debug)]
struct AngularVelocitySource {
    /// Imposed angular velocity (`rad/s`).
    angular_velocity: f64,
    /// Integrated angle (`rad`).
    angle: f64,
    /// Bound `mechanical` port handle.
    port: PortHandle,
}

impl QComponent for AngularVelocitySource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.rotational_mechanical_mut(handle)?;
        self.angle = node.angle;
        node.angular_velocity = self.angular_velocity;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        self.angle = self
            .angle
            .add(self.angular_velocity.mul(context.time_step()));
        let node = ports.rotational_mechanical_mut(handle)?;
        node.angular_velocity = self.angular_velocity;
        node.angle = self.angle;
        node.torque = node
            .wave_variable
            .add(node.char_impedance.mul(self.angular_velocity));
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::angular_velocity_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_angular_velocity` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let angular_velocity = extract_number(parameters, "p_angular_velocity")?;
    let port = ports.port("mechanical")?;
    Ok(SimulationComponent::from_q(AngularVelocitySource {
        angular_velocity,
        angle: 0.0,
        port,
    }))
}
