//! TLM Q-type simulation implementation for `hydraulic::variable_displacement_motor` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Positive-displacement hydraulic motor coupling hydraulic `a`/`b` to rotational `mechanical`.
#[derive(Debug)]
struct VariableDisplacementMotor {
    /// Maximum displacement per radian `D / (2*pi)` (`m^3 / rad`).
    disp_per_rad: f64,
    /// Viscous rotational damping (`N*m*s/rad`).
    damping: f64,
    /// Internal leakage coefficient (`m^3 / (s * Pa)`).
    leakage: f64,
    /// Rotor moment of inertia (`kg*m^2`).
    inertia: f64,
    /// Current rotor angular velocity (`rad/s`).
    omega: f64,
    /// Current rotor angle (`rad`).
    angle: f64,
    /// Previous net rotor torque (`N*m`).
    prev_net_torque: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `mechanical` rotational port.
    mechanical: PortHandle,
    /// Bound `displacement_setting` signal input.
    setting_port: PortHandle,
}

impl QComponent for VariableDisplacementMotor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let m = ports.rotational_mechanical_mut(mechanical)?;
        self.omega = m.angular_velocity;
        self.angle = m.angle;
        m.equivalent_inertia = self.inertia;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let mechanical = self.mechanical;
        let setting_port = self.setting_port;
        let setting = if ports.is_connected(setting_port)? {
            ports.signal_scalar(setting_port)?.clamp(-1.0, 1.0)
        } else {
            1.0
        };
        let d_rad = self.disp_per_rad.mul(setting);

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let (c_m, z_m) = {
            let m = ports.rotational_mechanical(mechanical)?;
            (m.wave_variable, m.char_impedance)
        };

        let z_hyd = z1.add(z2);
        let hyd_denom = 1.0_f64.add(self.leakage.mul(z_hyd));
        let d2_z = d_rad.mul(d_rad).mul(z_hyd).div(hyd_denom);
        let drive_torque = d_rad.mul(c1.sub(c2)).div(hyd_denom).sub(c_m);
        let total_damp = self.damping.add(z_m).add(d2_z);

        let half_dt = 0.5_f64.mul(context.time_step());
        let w_old = self.omega;
        let w_new = self
            .inertia
            .mul(w_old)
            .add(half_dt.mul(self.prev_net_torque.add(drive_torque)))
            .div(self.inertia.add(half_dt.mul(total_damp)));
        let theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));

        let q2 = d_rad
            .mul(w_new)
            .add(self.leakage.mul(c1.sub(c2)))
            .div(hyd_denom);
        let q1 = q2.neg();
        let p1 = c1.add(z1.mul(q1)).max(0.0);
        let p2 = c2.add(z2.mul(q2)).max(0.0);
        let shaft_torque = c_m.add(z_m.mul(w_new));

        self.omega = w_new;
        self.angle = theta_new;
        self.prev_net_torque = d_rad
            .mul(p1.sub(p2))
            .sub(self.damping.mul(w_new))
            .sub(shaft_torque);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;

        let m = ports.rotational_mechanical_mut(mechanical)?;
        m.angular_velocity = w_new;
        m.angle = theta_new;
        m.torque = shaft_torque;
        m.equivalent_inertia = self.inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::variable_displacement_motor` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let displacement = extract_number(parameters, "p_displacement")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let leakage = extract_number(parameters, "p_leakage_coefficient")?;
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let mechanical = ports.port("mechanical")?;
    let setting_port = ports.port("displacement_setting")?;
    Ok(SimulationComponent::from_q(VariableDisplacementMotor {
        disp_per_rad: displacement.div(std::f64::consts::TAU),
        damping,
        leakage,
        inertia,
        omega: 0.0,
        angle: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
        mechanical,
        setting_port,
    }))
}
