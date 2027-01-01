//! TLM Q-type simulation implementation for `mechanical::mass_multi_port` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, QComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Multi-port translating mass with viscous damping, optional restoring stiffness, and position limits.
#[derive(Debug)]
struct TranslatingMassMultiPort {
    /// Mass (`kg`).
    mass: f64,
    /// Viscous damping (`N*s/m`).
    damping: f64,
    /// Internal restoring stiffness (`N/m`).
    stiffness: f64,
    /// Minimum allowed position (`m`).
    min_pos: f64,
    /// Maximum allowed position (`m`).
    max_pos: f64,
    /// Current position (`m`).
    position: f64,
    /// Current velocity (`m/s`).
    velocity: f64,
    /// Previous net force (`N`).
    prev_net_force: f64,
    /// Bound `a` multiport handle.
    port_a: Option<MultiPortHandle>,
    /// Bound `b` multiport handle.
    port_b: Option<MultiPortHandle>,
}

impl QComponent for TranslatingMassMultiPort {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.position = self.position.clamp(self.min_pos, self.max_pos);

        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                let node = ports.translational_mechanical_subport_mut(a, i)?;
                node.position = self.position.neg();
                node.velocity = self.velocity.neg();
                node.equivalent_mass = self.mass;
            }
        }
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.translational_mechanical_subport_mut(b, i)?;
                node.position = self.position;
                node.velocity = self.velocity;
                node.equivalent_mass = self.mass;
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
                let node = ports.translational_mechanical_subport_mut(a, i)?;
                c_sum_a = c_sum_a.add(node.wave_variable);
                z_sum_a = z_sum_a.add(node.char_impedance);
            }
        }

        let mut c_sum_b = 0.0_f64;
        let mut z_sum_b = 0.0_f64;
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.translational_mechanical_subport_mut(b, i)?;
                c_sum_b = c_sum_b.add(node.wave_variable);
                z_sum_b = z_sum_b.add(node.char_impedance);
            }
        }

        let half_dt = 0.5_f64.mul(context.time_step());
        let total_damp = self.damping.add(z_sum_a).add(z_sum_b);
        let v_old = self.velocity;
        let pred_x = self.position.add(half_dt.mul(v_old));
        let denom = self
            .mass
            .add(half_dt.mul(total_damp))
            .add(half_dt.mul(half_dt).mul(self.stiffness));
        let rhs = self.mass.mul(v_old).add(
            half_dt.mul(
                self.prev_net_force
                    .add(c_sum_a)
                    .sub(c_sum_b)
                    .sub(self.stiffness.mul(pred_x)),
            ),
        );

        let mut v_new = rhs.div(denom);
        let mut x_new = self.position.add(half_dt.mul(v_new.add(v_old)));
        if x_new < self.min_pos {
            x_new = self.min_pos;
            v_new = 0.0;
        } else if x_new > self.max_pos {
            x_new = self.max_pos;
            v_new = 0.0;
        }

        let v_a = v_new.neg();
        let x_a = x_new.neg();
        let mut f_sum_a = 0.0_f64;
        if let Some(a) = self.port_a {
            let n = ports.multi_port_len(a)?;
            for i in 0..n {
                let node = ports.translational_mechanical_subport_mut(a, i)?;
                node.velocity = v_a;
                node.position = x_a;
                node.force = node.wave_variable.add(node.char_impedance.mul(v_a));
                node.equivalent_mass = self.mass;
                f_sum_a = f_sum_a.add(node.force);
            }
        }
        let mut f_sum_b = 0.0_f64;
        if let Some(b) = self.port_b {
            let n = ports.multi_port_len(b)?;
            for i in 0..n {
                let node = ports.translational_mechanical_subport_mut(b, i)?;
                node.velocity = v_new;
                node.position = x_new;
                node.force = node.wave_variable.add(node.char_impedance.mul(v_new));
                node.equivalent_mass = self.mass;
                f_sum_b = f_sum_b.add(node.force);
            }
        }

        self.velocity = v_new;
        self.position = x_new;
        self.prev_net_force = f_sum_a
            .sub(f_sum_b)
            .sub(self.damping.mul(v_new))
            .sub(self.stiffness.mul(x_new));
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::mass_multi_port` v1.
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
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let min_pos = extract_number(parameters, "p_minimum_position")?;
    let max_pos = extract_number(parameters, "p_maximum_position")?;
    let port_a = ports.multi_port("a").ok();
    let port_b = ports.multi_port("b").ok();
    Ok(SimulationComponent::from_q(TranslatingMassMultiPort {
        mass,
        damping,
        stiffness,
        min_pos,
        max_pos,
        position: 0.0,
        velocity: 0.0,
        prev_net_force: 0.0,
        port_a,
        port_b,
    }))
}
