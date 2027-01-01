//! TLM Q-type simulation implementation for `pneumatic::machine` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Positive-displacement pneumatic motor/compressor coupling pneumatic `a`/`b` to rotational
/// port `mechanical`.
#[derive(Debug)]
struct PneumaticMachine {
    /// Displacement per radian `D_rad = D / (2*pi)` (`m^3 / rad`).
    disp_per_rad: f64,
    /// Internal leakage coefficient (`m^3 / (s * Pa)`).
    leakage: f64,
    /// Viscous rotational damping (`N * m * s / rad`).
    viscous_friction: f64,
    /// Rotor moment of inertia (`kg * m^2`).
    inertia: f64,
    /// Specific gas constant `R` (`J / (kg * K)`).
    gas_constant: f64,
    /// Specific heat capacity `c_p` (`J / (kg * K)`).
    cp: f64,
    /// Rotor angular velocity (`rad/s`).
    omega: f64,
    /// Rotor angle (`rad`).
    angle: f64,
    /// Previous net rotor torque (`N*m`).
    prev_net_torque: f64,
    /// Bound pneumatic port `a`.
    port_a: PortHandle,
    /// Bound pneumatic port `b`.
    port_b: PortHandle,
    /// Bound rotational `mechanical` port.
    mechanical: PortHandle,
}

impl QComponent for PneumaticMachine {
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

        let (c1, zc1, crho1, zcrho1, t1) = {
            let a = ports.pneumatic(port_a)?;
            (
                a.wave_variable,
                a.char_impedance,
                a.density_wave_variable.max(1e-6),
                a.density_char_impedance,
                a.temperature.max(1.0),
            )
        };
        let (c2, zc2, crho2, zcrho2, t2) = {
            let b = ports.pneumatic(port_b)?;
            (
                b.wave_variable,
                b.char_impedance,
                b.density_wave_variable.max(1e-6),
                b.density_char_impedance,
                b.temperature.max(1.0),
            )
        };
        let (c_m, z_m) = {
            let m = ports.rotational_mechanical(mechanical)?;
            (m.wave_variable, m.char_impedance)
        };

        let (rho_up, t_up) = if c1 >= c2 { (crho1, t1) } else { (crho2, t2) };
        let drive_torque = self.disp_per_rad.mul(c1.sub(c2)).sub(c_m);
        let total_damp = self.viscous_friction.add(z_m);

        let half_dt = 0.5_f64.mul(context.time_step());
        let w_old = self.omega;
        let w_new = self
            .inertia
            .mul(w_old)
            .add(half_dt.mul(self.prev_net_torque.add(drive_torque)))
            .div(self.inertia.add(half_dt.mul(total_damp)));
        let theta_new = self.angle.add(half_dt.mul(w_new.add(w_old)));

        let q_vol = self
            .disp_per_rad
            .mul(w_new)
            .add(self.leakage.mul(c1.sub(c2)));
        let mdot2 = rho_up.mul(q_vol);
        let qdot2 = mdot2.mul(self.cp).mul(t_up);
        let mdot1 = mdot2.neg();
        let qdot1 = qdot2.neg();

        let p1 = c1.add(qdot1.mul(zc1)).max(0.0);
        let p2 = c2.add(qdot2.mul(zc2)).max(0.0);
        let rho1 = crho1.add(mdot1.mul(zcrho1)).max(1e-6);
        let rho2 = crho2.add(mdot2.mul(zcrho2)).max(1e-6);
        let shaft_torque = c_m.add(z_m.mul(w_new));

        self.omega = w_new;
        self.angle = theta_new;
        self.prev_net_torque = self
            .disp_per_rad
            .mul(p1.sub(p2))
            .sub(self.viscous_friction.mul(w_new))
            .sub(shaft_torque);

        let a = ports.pneumatic_mut(port_a)?;
        a.pressure = p1;
        a.mass_flow = mdot1;
        a.energy_flow = qdot1;
        a.density = rho1;
        a.temperature = p1.div(self.gas_constant.mul(rho1)).max(1.0);

        let b = ports.pneumatic_mut(port_b)?;
        b.pressure = p2;
        b.mass_flow = mdot2;
        b.energy_flow = qdot2;
        b.density = rho2;
        b.temperature = p2.div(self.gas_constant.mul(rho2)).max(1.0);

        let m = ports.rotational_mechanical_mut(mechanical)?;
        m.angular_velocity = w_new;
        m.angle = theta_new;
        m.torque = shaft_torque;
        m.equivalent_inertia = self.inertia;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `pneumatic::machine` v1.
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
    let leakage = extract_number(parameters, "p_leakage_coefficient")?;
    let viscous_friction = extract_number(parameters, "p_viscous_friction")?;
    let inertia = extract_number(parameters, "p_moment_of_inertia")?;
    let gas_constant = extract_number(parameters, "p_gas_constant")?;
    let cp = extract_number(parameters, "p_specific_heat_capacity")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let mechanical = ports.port("mechanical")?;
    Ok(SimulationComponent::from_q(PneumaticMachine {
        disp_per_rad: displacement.div(std::f64::consts::TAU),
        leakage,
        viscous_friction,
        inertia,
        gas_constant,
        cp,
        omega: 0.0,
        angle: 0.0,
        prev_net_torque: 0.0,
        port_a,
        port_b,
        mechanical,
    }))
}
