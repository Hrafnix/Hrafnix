//! TLM Q-type simulation implementation for `mechanical::rotational_inertia_with_coulomb_friction` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Rotational inertia with viscous damping, Coulomb static/kinetic friction, and angle limits.
#[derive(Debug)]
struct RotationalInertiaCoulomb {
    /// Moment of inertia `J` (`kg*m^2`).
    inertia: f64,
    /// Viscous damping `B` (`N*m*s/rad`).
    damping: f64,
    /// Static friction breakaway torque (`N*m`).
    static_friction: f64,
    /// Kinetic friction torque (`N*m`).
    kinetic_friction: f64,
    /// Minimum angle (`rad`).
    min_angle: f64,
    /// Maximum angle (`rad`).
    max_angle: f64,
    /// Current angle (`rad`).
    angle: f64,
    /// Current angular velocity (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque (`N*m`).
    prev_net_torque: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
}

impl QComponent for RotationalInertiaCoulomb {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);
        ports.rotational_mechanical_mut(port_a)?.equivalent_inertia = self.inertia;
        ports.rotational_mechanical_mut(port_b)?.equivalent_inertia = self.inertia;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = match self.port_a {
            Some(handle) => handle,
            None => ports.port("a")?,
        };
        let port_b = match self.port_b {
            Some(handle) => handle,
            None => ports.port("b")?,
        };

        let (c_a, z_a) = {
            let a = ports.rotational_mechanical(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c_b, z_b) = {
            let b = ports.rotational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let drive = c_a.sub(c_b);
        let half_dt = 0.5_f64.mul(context.time_step());
        let total_damp = self.damping.add(z_a).add(z_b);

        let (mut w_new, tau_fric) = if self.angular_velocity.abs() < 1e-6
            && drive.abs() <= self.static_friction
        {
            (0.0, drive)
        } else {
            let dir = if self.angular_velocity.abs() >= 1e-6 {
                self.angular_velocity.signum()
            } else {
                drive.signum()
            };
            let tk = self.kinetic_friction.mul(dir);
            let w_cand = self
                .inertia
                .mul(self.angular_velocity)
                .add(half_dt.mul(self.prev_net_torque.add(drive).sub(tk)))
                .div(self.inertia.add(half_dt.mul(total_damp)));
            (w_cand, tk)
        };

        let mut theta_new = self
            .angle
            .add(half_dt.mul(w_new.add(self.angular_velocity)));
        if theta_new < self.min_angle {
            theta_new = self.min_angle;
            w_new = 0.0;
        } else if theta_new > self.max_angle {
            theta_new = self.max_angle;
            w_new = 0.0;
        }

        let w_a = w_new.neg();
        let tau_a = c_a.add(z_a.mul(w_a));
        let tau_b = c_b.add(z_b.mul(w_new));

        self.angular_velocity = w_new;
        self.angle = theta_new;
        self.prev_net_torque = tau_a
            .sub(tau_b)
            .sub(self.damping.mul(w_new))
            .sub(tau_fric);

        let a = ports.rotational_mechanical_mut(port_a)?;
        a.torque = tau_a;
        a.angle = theta_new.neg();
        a.angular_velocity = w_a;
        a.equivalent_inertia = self.inertia;

        let b = ports.rotational_mechanical_mut(port_b)?;
        b.torque = tau_b;
        b.angle = theta_new;
        b.angular_velocity = w_new;
        b.equivalent_inertia = self.inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::rotational_inertia_with_coulomb_friction` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let static_friction = extract_number(parameters, "p_static_friction")?;
    let kinetic_friction = extract_number(parameters, "p_kinetic_friction")?;
    let min_angle = extract_number(parameters, "p_minimum_angle")?;
    let max_angle = extract_number(parameters, "p_maximum_angle")?;
    Ok(SimulationComponent::from_q(RotationalInertiaCoulomb {
        inertia,
        damping,
        static_friction,
        kinetic_friction,
        min_angle,
        max_angle,
        angle: 0.0,
        angular_velocity: 0.0,
        prev_net_torque: 0.0,
        port_a: None,
        port_b: None,
    }))
}
