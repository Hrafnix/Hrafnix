//! TLM Q-type simulation implementation for `mechanical::gear_clutch` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Geared rotational inertia with torque-limiting clutch (`|tau| <= p_maximum_torque`).
#[derive(Debug)]
struct GearClutch {
    /// Gear ratio `n`.
    gear_ratio: f64,
    /// Maximum clutch transmissible torque (`N*m`).
    max_torque: f64,
    /// Moment of inertia `J` (`kg*m^2`).
    inertia: f64,
    /// Viscous damping `B` (`N*m*s/rad`).
    damping: f64,
    /// Gear friction torque (`N*m`).
    gear_friction: f64,
    /// Friction transition speed (`rad/s`).
    friction_speed: f64,
    /// Current angle (`rad`).
    angle: f64,
    /// Current angular velocity (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque (`N*m`).
    prev_net_torque: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl QComponent for GearClutch {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        ports.rotational_mechanical_mut(port_a)?.equivalent_inertia = self.inertia;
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
            let a = ports.rotational_mechanical(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c_b, z_b) = {
            let b = ports.rotational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let n = self.gear_ratio;
        let n2 = n.mul(n);
        let tau_fric = if self.friction_speed > 0.0 {
            self.gear_friction
                .mul(libm::tanh(self.angular_velocity.div(self.friction_speed)))
        } else {
            0.0
        };
        let clamped_c_a = c_a.clamp(self.max_torque.neg(), self.max_torque);
        let drive = clamped_c_a.sub(n.mul(c_b)).sub(tau_fric);
        let total_damp = self.damping.add(z_a).add(n2.mul(z_b));

        let half_dt = 0.5_f64.mul(context.time_step());
        let w_old = self.angular_velocity;
        let w_new = self
            .inertia
            .mul(w_old)
            .add(half_dt.mul(self.prev_net_torque.add(drive)))
            .div(self.inertia.add(half_dt.mul(total_damp)));
        let theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));

        let w_a = w_new.neg();
        let w_b = n.mul(w_new);
        let tau_a = c_a
            .add(z_a.mul(w_a))
            .clamp(self.max_torque.neg(), self.max_torque);
        let tau_b = c_b.add(z_b.mul(w_b));

        self.angular_velocity = w_new;
        self.angle = theta_new;
        self.prev_net_torque = tau_a
            .sub(n.mul(tau_b))
            .sub(self.damping.mul(w_new))
            .sub(tau_fric);

        let a = ports.rotational_mechanical_mut(port_a)?;
        a.torque = tau_a;
        a.angle = theta_new.neg();
        a.angular_velocity = w_a;
        a.equivalent_inertia = self.inertia;

        let b = ports.rotational_mechanical_mut(port_b)?;
        b.torque = tau_b;
        b.angle = n.mul(theta_new);
        b.angular_velocity = w_b;
        b.equivalent_inertia = self.inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::gear_clutch` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let gear_ratio = extract_number(parameters, "p_gear_ratio")?;
    let max_torque = extract_number(parameters, "p_maximum_torque")?;
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let gear_friction = extract_number(parameters, "p_gear_friction")?;
    let friction_speed = extract_number(parameters, "p_friction_speed")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(GearClutch {
        gear_ratio,
        max_torque,
        inertia,
        damping,
        gear_friction,
        friction_speed,
        angle: 0.0,
        angular_velocity: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
    }))
}
