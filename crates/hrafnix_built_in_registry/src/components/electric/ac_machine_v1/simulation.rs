//! TLM Q-type simulation implementation for `electric::ac_machine` v1 (induction machine).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Simplified AC induction machine coupling electric ports `a`/`b` to rotational port `mechanical`.
#[derive(Debug)]
struct AcMachine {
    /// Synchronous angular speed `w_sync = 2*pi*f / (poles / 2)` (`rad/s`).
    w_sync: f64,
    /// EMF / torque constant (`V*s/rad`).
    ke: f64,
    /// Equivalent winding resistance (`Ohm`).
    resistance: f64,
    /// Static friction torque (`N*m`).
    static_friction: f64,
    /// Friction transition speed (`rad/s`).
    friction_speed: f64,
    /// Maximum slip magnitude.
    max_slip: f64,
    /// Viscous damping (`N*m*s/rad`).
    viscous_friction: f64,
    /// Rotor moment of inertia (`kg*m^2`).
    inertia: f64,
    /// Rotor angular velocity (`rad/s`).
    omega: f64,
    /// Rotor angle (`rad`).
    angle: f64,
    /// Previous net rotor torque (`N*m`).
    prev_net_torque: f64,
    /// Bound `a` electric port.
    port_a: PortHandle,
    /// Bound `b` electric port.
    port_b: PortHandle,
    /// Bound `mechanical` rotational port.
    mechanical: PortHandle,
}

impl QComponent for AcMachine {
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

        let (c1, zc1) = {
            let a = ports.electric(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, zc2) = {
            let b = ports.electric(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let (c_m, z_m) = {
            let m = ports.rotational_mechanical(mechanical)?;
            (m.wave_variable, m.char_impedance)
        };

        let r_tot = self.resistance.add(zc1).add(zc2).max(1e-9);
        let slip = if self.w_sync > 0.0 {
            self.w_sync
                .sub(self.omega)
                .div(self.w_sync)
                .clamp(self.max_slip.neg(), self.max_slip)
        } else {
            0.0
        };
        let i2 = c1.sub(c2).mul(slip).div(r_tot);
        let i1 = i2.neg();
        let u1 = c1.add(i1.mul(zc1));
        let u2 = c2.add(i2.mul(zc2));

        let tau_em = self.ke.mul(i2);
        let tau_static = if self.friction_speed > 0.0 {
            self.static_friction
                .mul(libm::tanh(self.omega.div(self.friction_speed)))
        } else {
            0.0
        };
        let total_damp = self.viscous_friction.add(z_m);
        let half_dt = 0.5_f64.mul(context.time_step());
        let w_old = self.omega;
        let w_new = self
            .inertia
            .mul(w_old)
            .add(half_dt.mul(self.prev_net_torque.add(tau_em).sub(tau_static).sub(c_m)))
            .div(self.inertia.add(half_dt.mul(total_damp)));
        let theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));
        let shaft_torque = c_m.add(z_m.mul(w_new));

        self.omega = w_new;
        self.angle = theta_new;
        self.prev_net_torque = tau_em
            .sub(self.viscous_friction.mul(w_new))
            .sub(tau_static)
            .sub(shaft_torque);

        let a = ports.electric_mut(port_a)?;
        a.voltage = u1;
        a.current = i1;

        let b = ports.electric_mut(port_b)?;
        b.voltage = u2;
        b.current = i2;

        let m = ports.rotational_mechanical_mut(mechanical)?;
        m.angular_velocity = w_new;
        m.angle = theta_new;
        m.torque = shaft_torque;
        m.equivalent_inertia = self.inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::ac_machine` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let frequency = extract_number(parameters, "p_frequency")?;
    let ke = extract_number(parameters, "p_emf_constant")?;
    let resistance = extract_number(parameters, "p_resistance")?;
    let static_friction = extract_number(parameters, "p_static_friction")?;
    let friction_speed = extract_number(parameters, "p_friction_speed")?;
    let poles = extract_number(parameters, "p_number_of_poles")?;
    let max_slip = extract_number(parameters, "p_max_slip_factor")?;
    let viscous_friction = extract_number(parameters, "p_viscous_friction")?;
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let pole_pairs = poles.div(2.0).max(1.0);
    let w_sync = std::f64::consts::TAU.mul(frequency).div(pole_pairs);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let mechanical = ports.port("mechanical")?;

    Ok(SimulationComponent::from_q(AcMachine {
        w_sync,
        ke,
        resistance,
        static_friction,
        friction_speed,
        max_slip,
        viscous_friction,
        inertia,
        omega: 0.0,
        angle: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
        mechanical,
    }))
}
