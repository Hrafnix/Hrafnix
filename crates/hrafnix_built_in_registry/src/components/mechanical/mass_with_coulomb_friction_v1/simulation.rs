//! TLM Q-type simulation implementation for `mechanical::mass_with_coulomb_friction` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Translating mass with viscous damping, Coulomb static/kinetic friction, and position limits.
#[derive(Debug)]
struct MassWithCoulombFriction {
    /// Mass (`kg`).
    mass: f64,
    /// Viscous damping (`N*s/m`).
    damping: f64,
    /// Static friction breakaway force (`N`).
    static_friction: f64,
    /// Kinetic sliding friction force (`N`).
    kinetic_friction: f64,
    /// Minimum position (`m`).
    min_pos: f64,
    /// Maximum position (`m`).
    max_pos: f64,
    /// Current position (`m`).
    position: f64,
    /// Current velocity (`m/s`).
    velocity: f64,
    /// Previous net force (`N`).
    prev_net_force: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
}

impl QComponent for MassWithCoulombFriction {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);

        let b = ports.translational_mechanical(port_b)?;
        self.position = b.position.clamp(self.min_pos, self.max_pos);
        self.velocity = b.velocity;
        ports.translational_mechanical_mut(port_a)?.equivalent_mass = self.mass;
        ports.translational_mechanical_mut(port_b)?.equivalent_mass = self.mass;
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
            let a = ports.translational_mechanical(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c_b, z_b) = {
            let b = ports.translational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let drive = c_a.sub(c_b);
        let half_dt = 0.5_f64.mul(context.time_step());
        let total_damp = self.damping.add(z_a).add(z_b);

        let (mut v_new, f_fric) = if self.velocity.abs() < 1e-6 && drive.abs() <= self.static_friction
        {
            (0.0, drive)
        } else {
            let dir = if self.velocity.abs() >= 1e-6 {
                self.velocity.signum()
            } else {
                drive.signum()
            };
            let fk = self.kinetic_friction.mul(dir);
            let v_cand = self
                .mass
                .mul(self.velocity)
                .add(half_dt.mul(self.prev_net_force.add(drive).sub(fk)))
                .div(self.mass.add(half_dt.mul(total_damp)));
            (v_cand, fk)
        };

        let mut x_new = self
            .position
            .add(half_dt.mul(v_new.add(self.velocity)));
        if x_new < self.min_pos {
            x_new = self.min_pos;
            v_new = 0.0;
        } else if x_new > self.max_pos {
            x_new = self.max_pos;
            v_new = 0.0;
        }

        let v_a = v_new.neg();
        let f_a = c_a.add(z_a.mul(v_a));
        let f_b = c_b.add(z_b.mul(v_new));

        self.velocity = v_new;
        self.position = x_new;
        self.prev_net_force = f_a.sub(f_b).sub(self.damping.mul(v_new)).sub(f_fric);

        let a = ports.translational_mechanical_mut(port_a)?;
        a.force = f_a;
        a.position = x_new.neg();
        a.velocity = v_a;
        a.equivalent_mass = self.mass;

        let b = ports.translational_mechanical_mut(port_b)?;
        b.force = f_b;
        b.position = x_new;
        b.velocity = v_new;
        b.equivalent_mass = self.mass;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::mass_with_coulomb_friction` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let mass = extract_number(parameters, "p_mass")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let static_friction = extract_number(parameters, "p_static_friction")?;
    let kinetic_friction = extract_number(parameters, "p_kinetic_friction")?;
    let min_pos = extract_number(parameters, "p_minimum_position")?;
    let max_pos = extract_number(parameters, "p_maximum_position")?;
    Ok(SimulationComponent::from_q(MassWithCoulombFriction {
        mass,
        damping,
        static_friction,
        kinetic_friction,
        min_pos,
        max_pos,
        position: 0.0,
        velocity: 0.0,
        prev_net_force: 0.0,
        port_a: None,
        port_b: None,
    }))
}
