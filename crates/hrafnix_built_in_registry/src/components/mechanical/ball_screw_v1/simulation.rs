//! TLM Q-type simulation implementation for `mechanical::ball_screw` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Ball screw coupling translational port `a` to rotational port `b` via `lead / (2*pi)`.
#[derive(Debug)]
struct BallScrew {
    /// Linear travel per radian `l / (2*pi)` (`m / rad`).
    ratio: f64,
    /// Forward screw efficiency.
    fwd_eff: f64,
    /// Reverse (back-driving) efficiency.
    rev_eff: f64,
    /// Rotational moment of inertia `J` (`kg*m^2`).
    inertia: f64,
    /// Viscous rotational damping `B` (`N*m*s/rad`).
    damping: f64,
    /// Internal rotational stiffness `k` (`N*m/rad`).
    stiffness: f64,
    /// Current screw angle (`rad`).
    angle: f64,
    /// Current screw angular velocity (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque (`N*m`).
    prev_net_torque: f64,
    /// Bound translational port `a`.
    port_a: PortHandle,
    /// Bound rotational port `b`.
    port_b: PortHandle,
}

impl QComponent for BallScrew {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_b = self.port_b;
        ports.rotational_mechanical_mut(port_b)?.equivalent_inertia = self.inertia;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let (c_a, z_a) = {
            let a = ports.translational_mechanical(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c_b, z_b) = {
            let b = ports.rotational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let r = self.ratio;
        let eff_scale = if c_a.mul(self.angular_velocity) >= 0.0 {
            self.rev_eff
        } else {
            1.0_f64.div(self.fwd_eff.max(1e-6))
        };
        let r_eff = r.mul(eff_scale);
        let half_dt = 0.5_f64.mul(context.time_step());
        let total_damp = self.damping.add(z_b).add(r.mul(r_eff).mul(z_a));
        let w_old = self.angular_velocity;
        let pred_theta = self.angle.add(half_dt.mul(w_old));
        let denom = self
            .inertia
            .add(half_dt.mul(total_damp))
            .add(half_dt.mul(half_dt).mul(self.stiffness));
        let drive = r_eff.mul(c_a).sub(c_b).sub(self.stiffness.mul(pred_theta));
        let w_new = self
            .inertia
            .mul(w_old)
            .add(half_dt.mul(self.prev_net_torque.add(drive)))
            .div(denom);
        let theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));

        let v_a = r.mul(w_new).neg();
        let f_a = c_a.add(z_a.mul(v_a));
        let tau_b = c_b.add(z_b.mul(w_new));

        self.angular_velocity = w_new;
        self.angle = theta_new;
        self.prev_net_torque = r_eff
            .mul(f_a)
            .sub(tau_b)
            .sub(self.damping.mul(w_new))
            .sub(self.stiffness.mul(theta_new));

        let a = ports.translational_mechanical_mut(port_a)?;
        a.velocity = v_a;
        a.position = r.mul(theta_new).neg();
        a.force = f_a;

        let b = ports.rotational_mechanical_mut(port_b)?;
        b.angular_velocity = w_new;
        b.angle = theta_new;
        b.torque = tau_b;
        b.equivalent_inertia = self.inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::ball_screw` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let lead = extract_number(parameters, "p_screw_lead")?;
    let fwd_eff = extract_number(parameters, "p_screw_efficiency")?;
    let rev_eff = extract_number(parameters, "p_reverse_efficiency")?;
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(BallScrew {
        ratio: lead.div(std::f64::consts::TAU),
        fwd_eff,
        rev_eff,
        inertia,
        damping,
        stiffness,
        angle: 0.0,
        angular_velocity: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
    }))
}
