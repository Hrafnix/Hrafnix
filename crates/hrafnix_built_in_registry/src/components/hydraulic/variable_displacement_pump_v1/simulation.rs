//! TLM Q-type simulation implementation for `hydraulic::variable_displacement_pump` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Variable-displacement hydraulic pump controlled by `displacement_command` (or default setting).
#[derive(Debug)]
struct VariableDisplacementPump {
    /// Default normalized displacement setting.
    default_setting: f64,
    /// Full-displacement ideal flow `D * w / (2*pi)` (`m^3/s`).
    max_ideal_flow: f64,
    /// Internal leakage coefficient (`m^3 / (s * Pa)`).
    leakage: f64,
    /// Bound inlet port `a`.
    port_a: PortHandle,
    /// Bound outlet port `b`.
    port_b: PortHandle,
    /// Bound `displacement_command` signal input.
    cmd_port: PortHandle,
}

impl QComponent for VariableDisplacementPump {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let cmd_port = self.cmd_port;

        let setting = if ports.is_connected(cmd_port)? {
            ports.signal_scalar(cmd_port)?.clamp(-1.0, 1.0)
        } else {
            self.default_setting
        };
        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let q_ideal = self.max_ideal_flow.mul(setting);
        let q2 = q_ideal
            .add(self.leakage.mul(c1.sub(c2)))
            .div(1.0_f64.add(self.leakage.mul(z1.add(z2))));
        let q1 = q2.neg();
        let p1 = c1.add(z1.mul(q1)).max(0.0);
        let p2 = c2.add(z2.mul(q2)).max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::variable_displacement_pump` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let default_setting = extract_number(parameters, "p_displacement_setting")?;
    let omega = extract_number(parameters, "p_angular_velocity")?;
    let displacement = extract_number(parameters, "p_displacement")?;
    let leakage = extract_number(parameters, "p_leakage_coefficient")?;
    let max_ideal_flow = displacement.mul(omega).div(std::f64::consts::TAU);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let cmd_port = ports.port("displacement_command")?;
    Ok(SimulationComponent::from_q(VariableDisplacementPump {
        default_setting,
        max_ideal_flow,
        leakage,
        port_a,
        port_b,
        cmd_port,
    }))
}
