//! TLM Q-type simulation implementation for `mechanical::mass_with_lever` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Translating mass coupled between ports `a` and `b` via lever arm ratio `r = l2 / l1`.
#[derive(Debug)]
struct MassWithLever {
    /// Mass (`kg`).
    mass: f64,
    /// Viscous damping (`N*s/m`).
    damping: f64,
    /// Lever ratio `l2 / l1`.
    ratio: f64,
    /// Position of port `a` (`m`).
    position: f64,
    /// Velocity of port `a` (`m/s`).
    velocity: f64,
    /// Previous net force referred to port `a` (`N`).
    prev_net_force: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl QComponent for MassWithLever {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        ports.translational_mechanical_mut(port_a)?.equivalent_mass = self.mass;
        ports.translational_mechanical_mut(port_b)?.equivalent_mass = self.mass;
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
            let b = ports.translational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let r = self.ratio;
        let r2 = r.mul(r);
        let drive = c_a.sub(r.mul(c_b));
        let total_damp = self.damping.add(z_a).add(r2.mul(z_b));
        let half_dt = 0.5_f64.mul(context.time_step());
        let v_old = self.velocity;
        let v_new = self
            .mass
            .mul(v_old)
            .add(half_dt.mul(self.prev_net_force.add(drive)))
            .div(self.mass.add(half_dt.mul(total_damp)));
        let x_new = self.position.add(half_dt.mul(v_new.add(v_old)));

        let v_a = v_new.neg();
        let v_b = r.mul(v_new);
        let f_a = c_a.add(z_a.mul(v_a));
        let f_b = c_b.add(z_b.mul(v_b));

        self.velocity = v_new;
        self.position = x_new;
        self.prev_net_force = f_a.sub(r.mul(f_b)).sub(self.damping.mul(v_new));

        let a = ports.translational_mechanical_mut(port_a)?;
        a.force = f_a;
        a.position = x_new.neg();
        a.velocity = v_a;
        a.equivalent_mass = self.mass;

        let b = ports.translational_mechanical_mut(port_b)?;
        b.force = f_b;
        b.position = r.mul(x_new);
        b.velocity = v_b;
        b.equivalent_mass = self.mass;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::mass_with_lever` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let mass = extract_number(parameters, "p_mass")?;
    let damping = extract_number(parameters, "p_viscous_friction")?;
    let l1 = extract_number(parameters, "p_lever_arm_1")?;
    let l2 = extract_number(parameters, "p_lever_arm_2")?;
    let ratio = if l1.abs() > 1e-12 { l2.div(l1) } else { 1.0 };
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(MassWithLever {
        mass,
        damping,
        ratio,
        position: 0.0,
        velocity: 0.0,
        prev_net_force: 0.0,
        port_a,
        port_b,
    }))
}
