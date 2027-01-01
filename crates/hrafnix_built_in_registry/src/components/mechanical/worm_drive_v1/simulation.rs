//! TLM Q-type simulation implementation for `mechanical::worm_drive` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Rotational worm drive with gear ratio `n`, inertia `J`, and viscous friction `B`.
#[derive(Debug)]
struct WormDrive {
    /// Gear ratio `n`.
    gear_ratio: f64,
    /// Moment of inertia `J` (`kg*m^2`).
    inertia: f64,
    /// Viscous damping `B` (`N*m*s/rad`).
    damping: f64,
    /// Current angle of port `a` (`rad`).
    angle: f64,
    /// Current angular velocity of port `a` (`rad/s`).
    angular_velocity: f64,
    /// Previous net torque (`N*m`).
    prev_net_torque: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl QComponent for WormDrive {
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
        // Worm drive self-locking when output tries to back-drive a high ratio.
        let drive = if self.gear_ratio.abs() > 1.0 && c_a.abs() < 1e-6 && c_b.abs() > 0.0 {
            0.0
        } else {
            c_a.sub(n.mul(c_b))
        };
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
        let tau_a = c_a.add(z_a.mul(w_a));
        let tau_b = c_b.add(z_b.mul(w_b));

        self.angular_velocity = w_new;
        self.angle = theta_new;
        self.prev_net_torque = tau_a.sub(n.mul(tau_b)).sub(self.damping.mul(w_new));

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

/// Constructs a [`SimulationComponent`] for `mechanical::worm_drive` v1.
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
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(WormDrive {
        gear_ratio,
        inertia,
        damping,
        angle: 0.0,
        angular_velocity: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
    }))
}
