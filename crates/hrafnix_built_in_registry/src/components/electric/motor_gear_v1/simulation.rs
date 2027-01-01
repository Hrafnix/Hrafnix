//! TLM Q-type simulation implementation for `electric::motor_gear` v1 (geared DC motor).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Permanent-magnet DC motor coupled to a rotational output shaft through a gear ratio.
#[derive(Debug)]
struct GearedElectricMotor {
    /// Gear ratio `n = w_motor / w_load`.
    gear_ratio: f64,
    /// Back-EMF / torque constant `Ke` (`V*s/rad`).
    ke: f64,
    /// Armature resistance `R` (`Ohm`).
    resistance: f64,
    /// Static friction torque (`N*m`).
    static_friction: f64,
    /// Friction transition speed (`rad/s`).
    friction_speed: f64,
    /// Effective inertia reflected to output shaft (`kg*m^2`).
    effective_inertia: f64,
    /// Effective viscous damping reflected to output shaft (`N*m*s/rad`).
    effective_damping: f64,
    /// Gear efficiency factor `1 - gear_friction`.
    gear_efficiency: f64,
    /// Output shaft angular velocity (`rad/s`).
    omega: f64,
    /// Output shaft angle (`rad`).
    angle: f64,
    /// Previous net shaft torque (`N*m`).
    prev_net_torque: f64,
    /// Bound `a` electric port.
    port_a: PortHandle,
    /// Bound `b` electric port.
    port_b: PortHandle,
    /// Bound `mechanical` rotational port.
    mechanical: PortHandle,
}

impl QComponent for GearedElectricMotor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;

        let m = ports.rotational_mechanical_mut(mechanical)?;
        self.omega = m.angular_velocity;
        self.angle = m.angle;
        m.equivalent_inertia = self.effective_inertia;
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

        let n = self.gear_ratio;
        let ke_eff = self.ke.mul(n);
        let r_tot = self.resistance.add(zc1).add(zc2).max(1e-9);
        let ke2_over_r = ke_eff.mul(ke_eff).mul(self.gear_efficiency).div(r_tot);
        let tau_static = if self.friction_speed > 0.0 {
            self.static_friction
                .mul(n.abs())
                .mul(libm::tanh(self.omega.mul(n).div(self.friction_speed)))
        } else {
            0.0
        };

        let drive_torque = ke_eff
            .mul(self.gear_efficiency)
            .mul(c1.sub(c2))
            .div(r_tot)
            .sub(tau_static)
            .sub(c_m);
        let total_damp = self.effective_damping.add(z_m).add(ke2_over_r);

        let half_dt = 0.5_f64.mul(context.time_step());
        let w_old = self.omega;
        let w_new = self
            .effective_inertia
            .mul(w_old)
            .add(half_dt.mul(self.prev_net_torque.add(drive_torque)))
            .div(self.effective_inertia.add(half_dt.mul(total_damp)));
        let theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));

        let i2 = c1.sub(c2).sub(ke_eff.mul(w_new)).div(r_tot);
        let i1 = i2.neg();
        let u1 = c1.add(i1.mul(zc1));
        let u2 = c2.add(i2.mul(zc2));
        let tau_m = c_m.add(z_m.mul(w_new));

        self.omega = w_new;
        self.angle = theta_new;
        self.prev_net_torque = ke_eff
            .mul(self.gear_efficiency)
            .mul(i2)
            .sub(self.effective_damping.mul(w_new))
            .sub(tau_static)
            .sub(tau_m);

        let a = ports.electric_mut(port_a)?;
        a.voltage = u1;
        a.current = i1;

        let b = ports.electric_mut(port_b)?;
        b.voltage = u2;
        b.current = i2;

        let m = ports.rotational_mechanical_mut(mechanical)?;
        m.angular_velocity = w_new;
        m.angle = theta_new;
        m.torque = tau_m;
        m.equivalent_inertia = self.effective_inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::motor_gear` v1.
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
    let ke = extract_number(parameters, "p_emf_constant")?;
    let resistance = extract_number(parameters, "p_resistance")?;
    let static_friction = extract_number(parameters, "p_static_friction")?;
    let friction_speed = extract_number(parameters, "p_friction_speed")?;
    let motor_damp = extract_number(parameters, "p_viscous_friction")?;
    let motor_inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let load_damp = extract_number(parameters, "p_load_viscous_friction")?;
    let load_inertia = extract_number(parameters, "p_load_moment_of_inertia")?;
    let gear_friction = extract_number(parameters, "p_gear_friction")?;

    let n2 = gear_ratio.mul(gear_ratio);
    let effective_inertia = load_inertia.add(n2.mul(motor_inertia));
    let effective_damping = load_damp.add(n2.mul(motor_damp));
    let gear_efficiency = 1.0_f64.sub(gear_friction).clamp(0.0, 1.0);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let mechanical = ports.port("mechanical")?;

    Ok(SimulationComponent::from_q(GearedElectricMotor {
        gear_ratio,
        ke,
        resistance,
        static_friction,
        friction_speed,
        effective_inertia,
        effective_damping,
        gear_efficiency,
        omega: 0.0,
        angle: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
        mechanical,
    }))
}
