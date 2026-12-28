//! TLM Q-type simulation implementation for `mechanical::theta_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Rotational angle and angular-velocity boundary source (uses signal inputs when connected,
/// otherwise configured parameter values).
#[derive(Debug)]
struct ThetaSource {
    /// Default angle (`rad`).
    default_angle: f64,
    /// Default angular velocity (`rad/s`).
    default_omega: f64,
    /// Bound `mechanical` port.
    mechanical: PortHandle,
    /// Bound `angle` signal port.
    angle_port: PortHandle,
    /// Bound `angular_velocity` signal port.
    omega_port: PortHandle,
}

impl QComponent for ThetaSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let angle_port = self.angle_port;
        let omega_port = self.omega_port;

        let theta = if ports.is_connected(angle_port)? {
            ports.signal_scalar(angle_port)?
        } else {
            self.default_angle
        };
        let omega = if ports.is_connected(omega_port)? {
            ports.signal_scalar(omega_port)?
        } else {
            self.default_omega
        };
        let node = ports.rotational_mechanical_mut(mechanical)?;
        node.angle = theta;
        node.angular_velocity = omega;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let angle_port = self.angle_port;
        let omega_port = self.omega_port;

        let theta = if ports.is_connected(angle_port)? {
            ports.signal_scalar(angle_port)?
        } else {
            self.default_angle
        };
        let omega = if ports.is_connected(omega_port)? {
            ports.signal_scalar(omega_port)?
        } else {
            self.default_omega
        };
        let node = ports.rotational_mechanical_mut(mechanical)?;
        node.angle = theta;
        node.angular_velocity = omega;
        node.torque = node.wave_variable.add(node.char_impedance.mul(omega));
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::theta_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let default_angle = extract_number(parameters, "p_angle")?;
    let default_omega = extract_number(parameters, "p_angular_velocity")?;
    let mechanical = ports.port("mechanical")?;
    let angle_port = ports.port("angle")?;
    let omega_port = ports.port("angular_velocity")?;
    Ok(SimulationComponent::from_q(ThetaSource {
        default_angle,
        default_omega,
        mechanical,
        angle_port,
        omega_port,
    }))
}
