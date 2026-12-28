//! TLM Q-type simulation implementation for `mechanical::rack_and_pinion` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Rack-and-pinion coupling translational port `a` (`x = r * theta`) to rotational port `b`.
#[derive(Debug)]
struct RackAndPinion {
    /// Pitch radius / conversion ratio `r` (`m / rad`).
    ratio: f64,
    /// Rotational moment of inertia `J` (`kg*m^2`).
    inertia: f64,
    /// Viscous rotational damping `B` (`N*m*s/rad`).
    damping: f64,
    /// Internal rotational stiffness `k` (`N*m/rad`).
    stiffness: f64,
    /// Current pinion angle (`rad`).
    angle: f64,
    /// Current pinion angular velocity (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque (`N*m`).
    prev_net_torque: f64,
    /// Bound translational port `a`.
    port_a: PortHandle,
    /// Bound rotational port `b`.
    port_b: PortHandle,
}

impl QComponent for RackAndPinion {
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
        let r2 = r.mul(r);
        let half_dt = 0.5_f64.mul(context.time_step());
        let total_damp = self.damping.add(z_b).add(r2.mul(z_a));
        let w_old = self.angular_velocity;
        let pred_theta = self.angle.add(half_dt.mul(w_old));
        let denom = self
            .inertia
            .add(half_dt.mul(total_damp))
            .add(half_dt.mul(half_dt).mul(self.stiffness));
        let drive = r.mul(c_a).sub(c_b).sub(self.stiffness.mul(pred_theta));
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
        self.prev_net_torque = r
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

/// Constructs a [`SimulationComponent`] for `mechanical::rack_and_pinion` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let ratio = extract_number(parameters, "p_gear_ratio")?;
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(RackAndPinion {
        ratio,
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
