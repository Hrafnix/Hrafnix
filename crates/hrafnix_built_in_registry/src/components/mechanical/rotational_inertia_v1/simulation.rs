//! TLM Q-type simulation implementation for `mechanical::rotational_inertia` v1
//! (based on Hopsan's `MechanicRotationalInertia`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Two-port rotational inertia with viscous damping, optional internal spring stiffness, and
/// hard-stop angle limits (`[min_angle, max_angle]`).
#[derive(Debug)]
struct RotationalInertia {
    /// Moment of inertia `J` (`kg * m^2`).
    inertia: f64,
    /// Viscous rotational damping `B` (`N * m * s / rad`).
    damping: f64,
    /// Internal restoring stiffness `k` (`N * m / rad`).
    stiffness: f64,
    /// Minimum allowed angle (`rad`).
    min_angle: f64,
    /// Maximum allowed angle (`rad`).
    max_angle: f64,
    /// Current angle of port `b` (`rad`).
    angle: f64,
    /// Current angular velocity of port `b` (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque `tau_a - tau_b - B*w - k*theta` for trapezoidal integration.
    prev_net_torque: f64,
    /// Whether `prev_net_torque` has been seeded from initial wave variables.
    seeded_initial_torque: bool,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl QComponent for RotationalInertia {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        self.seeded_initial_torque = false;

        let b = ports.rotational_mechanical(port_b)?;
        self.angle = b.angle.clamp(self.min_angle, self.max_angle);
        self.angular_velocity = b.angular_velocity;

        let a = ports.rotational_mechanical_mut(port_a)?;
        a.angle = self.angle.neg();
        a.angular_velocity = self.angular_velocity.neg();
        a.equivalent_inertia = self.inertia;

        let b_mut = ports.rotational_mechanical_mut(port_b)?;
        b_mut.angle = self.angle;
        b_mut.angular_velocity = self.angular_velocity;
        b_mut.equivalent_inertia = self.inertia;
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
            let a = ports.rotational_mechanical(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c_b, z_b) = {
            let b = ports.rotational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let total_damping = self.damping.add(z_a).add(z_b);
        if !self.seeded_initial_torque {
            self.seeded_initial_torque = true;
            self.prev_net_torque = c_a
                .sub(c_b)
                .sub(total_damping.mul(self.angular_velocity))
                .sub(self.stiffness.mul(self.angle));
        }

        let half_dt = 0.5_f64.mul(context.time_step());
        let w_old = self.angular_velocity;
        let predicted_angle = self.angle.add(half_dt.mul(w_old));
        let denom = self
            .inertia
            .add(half_dt.mul(total_damping))
            .add(half_dt.mul(half_dt).mul(self.stiffness));
        let rhs = self.inertia.mul(w_old).add(
            half_dt.mul(
                self.prev_net_torque
                    .add(c_a)
                    .sub(c_b)
                    .sub(self.stiffness.mul(predicted_angle)),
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
        let tau_a = c_a.add(z_a.mul(w_a));
        let tau_b = c_b.add(z_b.mul(w_new));

        self.angular_velocity = w_new;
        self.angle = theta_new;
        self.prev_net_torque = tau_a
            .sub(tau_b)
            .sub(self.damping.mul(w_new))
            .sub(self.stiffness.mul(theta_new));

        let a = ports.rotational_mechanical_mut(port_a)?;
        a.torque = tau_a;
        a.angle = theta_a;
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

/// Constructs a [`SimulationComponent`] for `mechanical::rotational_inertia` v1.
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
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(RotationalInertia {
        inertia,
        damping,
        stiffness,
        min_angle,
        max_angle,
        angle: 0.0,
        angular_velocity: 0.0,
        prev_net_torque: 0.0,
        seeded_initial_torque: false,
        port_a,
        port_b,
    }))
}
