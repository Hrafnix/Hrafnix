//! TLM Q-type simulation implementation for `mechanical::rotational_inertia_multi_port` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, QComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Multi-port rotational inertia with viscous damping, restoring stiffness, and angle limits.
#[derive(Debug)]
struct RotationalInertiaMultiPort {
    /// Moment of inertia `J` (`kg*m^2`).
    inertia: f64,
    /// Viscous damping `B` (`N*m*s/rad`).
    damping: f64,
    /// Internal stiffness `k` (`N*m/rad`).
    stiffness: f64,
    /// Minimum allowed angle (`rad`).
    min_angle: f64,
    /// Maximum allowed angle (`rad`).
    max_angle: f64,
    /// Current angle (`rad`).
    angle: f64,
    /// Current angular velocity (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque (`N*m`).
    prev_net_torque: f64,
    /// Bound `a` multiport handle.
    port_a: Option<MultiPortHandle>,
    /// Bound `b` multiport handle.
    port_b: Option<MultiPortHandle>,
}

impl QComponent for RotationalInertiaMultiPort {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.angle = self.angle.clamp(self.min_angle, self.max_angle);

        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                let node = ports.rotational_mechanical_subport_mut(a, i)?;
                node.angle = self.angle.neg();
                node.angular_velocity = self.angular_velocity.neg();
                node.equivalent_inertia = self.inertia;
            }
        }
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.rotational_mechanical_subport_mut(b, i)?;
                node.angle = self.angle;
                node.angular_velocity = self.angular_velocity;
                node.equivalent_inertia = self.inertia;
            }
        }
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mut c_sum_a = 0.0_f64;
        let mut z_sum_a = 0.0_f64;
        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                let node = ports.rotational_mechanical_subport_mut(a, i)?;
                c_sum_a = c_sum_a.add(node.wave_variable);
                z_sum_a = z_sum_a.add(node.char_impedance);
            }
        }

        let mut c_sum_b = 0.0_f64;
        let mut z_sum_b = 0.0_f64;
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.rotational_mechanical_subport_mut(b, i)?;
                c_sum_b = c_sum_b.add(node.wave_variable);
                z_sum_b = z_sum_b.add(node.char_impedance);
            }
        }

        let half_dt = 0.5_f64.mul(context.time_step());
        let total_damp = self.damping.add(z_sum_a).add(z_sum_b);
        let w_old = self.angular_velocity;
        let pred_theta = self.angle.add(half_dt.mul(w_old));
        let denom = self
            .inertia
            .add(half_dt.mul(total_damp))
            .add(half_dt.mul(half_dt).mul(self.stiffness));
        let rhs = self.inertia.mul(w_old).add(
            half_dt.mul(
                self.prev_net_torque
                    .add(c_sum_a)
                    .sub(c_sum_b)
                    .sub(self.stiffness.mul(pred_theta)),
            ),
        );

        let mut w_new = rhs.div(denom);
        let mut theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));
        if theta_new < self.min_angle {
            theta_new = self.min_angle;
            w_new = 0.0;
        } else if theta_new > self.max_angle {
            theta_new = self.max_angle;
            w_new = 0.0;
        }

        let w_a = w_new.neg();
        let theta_a = theta_new.neg();
        let mut t_sum_a = 0.0_f64;
        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                let node = ports.rotational_mechanical_subport_mut(a, i)?;
                node.angular_velocity = w_a;
                node.angle = theta_a;
                node.torque = node.wave_variable.add(node.char_impedance.mul(w_a));
                node.equivalent_inertia = self.inertia;
                t_sum_a = t_sum_a.add(node.torque);
            }
        }
        let mut t_sum_b = 0.0_f64;
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.rotational_mechanical_subport_mut(b, i)?;
                node.angular_velocity = w_new;
                node.angle = theta_new;
                node.torque = node.wave_variable.add(node.char_impedance.mul(w_new));
                node.equivalent_inertia = self.inertia;
                t_sum_b = t_sum_b.add(node.torque);
            }
        }

        self.angular_velocity = w_new;
        self.angle = theta_new;
        self.prev_net_torque = t_sum_a
            .sub(t_sum_b)
            .sub(self.damping.mul(w_new))
            .sub(self.stiffness.mul(theta_new));
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::rotational_inertia_multi_port` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let min_angle = extract_number(parameters, "p_minimum_angle")?;
    let max_angle = extract_number(parameters, "p_maximum_angle")?;
    let port_a = ports.multi_port("a").ok();
    let port_b = ports.multi_port("b").ok();
    Ok(SimulationComponent::from_q(RotationalInertiaMultiPort {
        inertia,
        damping,
        stiffness,
        min_angle,
        max_angle,
        angle: 0.0,
        angular_velocity: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
    }))
}
