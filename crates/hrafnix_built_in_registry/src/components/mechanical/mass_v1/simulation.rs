//! TLM Q-type simulation implementation for `mechanical::mass` v1
//! (based on Hopsan's `MechanicTranslationalMass`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::ensure_finite;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Ideal 1D translating mass with two mechanical attachment points (`a` left, `b` right),
/// matching Hopsan's `MechanicTranslationalMass` TLM formulation with bilinear integration.
#[derive(Debug)]
struct TranslatingMass {
    /// Mass in kilograms (`m > 0`).
    mass: f64,
    /// Configured initial position of port `b` in meters.
    initial_position: f64,
    /// Configured initial velocity of port `b` in `m/s`.
    initial_velocity: f64,
    /// Current position of port `b` in meters.
    position: f64,
    /// Current velocity of port `b` in `m/s`.
    velocity: f64,
    /// Previous net force `f_a - f_b` for trapezoidal velocity integration.
    prev_net_force: f64,
    /// Bound port `a` (left attachment).
    port_a: PortHandle,
    /// Bound port `b` (right attachment, optional).
    port_b: PortHandle,
}

impl QComponent for TranslatingMass {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        self.position = self.initial_position;
        self.velocity = self.initial_velocity;
        self.prev_net_force = 0.0;

        let a = ports.translational_mechanical_mut(port_a)?;
        a.position = self.position.neg();
        a.velocity = self.velocity.neg();
        a.equivalent_mass = self.mass;

        let b = ports.translational_mechanical_mut(port_b)?;
        b.position = self.position;
        b.velocity = self.velocity;
        b.equivalent_mass = self.mass;
        Ok(())
    }

    fn post_initialize(
        &mut self,
        _context: &SimulationContext,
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

        let f_a = z_a.mul_add(self.velocity.neg(), c_a);
        let f_b = z_b.mul_add(self.velocity, c_b);
        let net_force = f_a.sub(f_b);
        ensure_finite(&[("a.force", f_a), ("b.force", f_b), ("net_force", net_force)])?;

        self.prev_net_force = net_force;
        ports.translational_mechanical_mut(port_a)?.force = f_a;
        ports.translational_mechanical_mut(port_b)?.force = f_b;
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

        let z_total = z_a.add(z_b);

        // Trapezoidal (bilinear) integration of m * dv/dt = f_a - f_b = (c_a - c_b) - (z_a + z_b) * v:
        //   (m + 0.5 * dt * z_total) * v_new = m * v_old + 0.5 * dt * (f_net_old + c_a - c_b)
        let time_step = context.time_step();
        let half_dt = 0.5_f64.mul(time_step);
        let mul_half_step = |value: f64| {
            if half_dt.is_normal() {
                half_dt.mul(value)
            } else {
                // Halve the input instead when halving dt would lose precision.
                time_step.mul(value.mul(0.5))
            }
        };
        let v_old = self.velocity;
        let half_z_total = || z_a.mul(0.5).add(z_b.mul(0.5));
        let effective_mass = if z_total.is_finite() {
            self.mass.add(mul_half_step(z_total))
        } else {
            self.mass.add(time_step.mul(half_z_total()))
        };
        let force_sum = self.prev_net_force.add(c_a).sub(c_b);
        let quarter_force_sum = || {
            // Quarter-scale each force so even three maximum-magnitude terms cannot overflow.
            self.prev_net_force
                .mul(0.25)
                .add(c_a.mul(0.25))
                .sub(c_b.mul(0.25))
        };
        let impulse = if force_sum.is_finite() {
            mul_half_step(force_sum)
        } else {
            time_step.mul(quarter_force_sum()).mul(2.0)
        };
        let (mass, effective_mass, impulse) = if effective_mass < 1.0
            && impulse.is_finite()
            && (impulse.abs() < f64::MIN_POSITIVE || effective_mass.is_subnormal())
            && (force_sum != 0.0 || z_total != 0.0)
        {
            // Scale both terms before they round, leaving headroom for a normal impulse.
            let scale = 1.0_f64
                .div(f64::MIN_POSITIVE)
                .div(impulse.abs().max(1.0))
                .max(1.0);
            let mass = self.mass.mul(scale);
            let (step, input_scale) = if time_step <= 1.0 {
                (time_step.mul(scale).mul(0.5), 1.0)
            } else {
                (half_dt, scale)
            };
            let scaled_impulse = if force_sum.is_finite() {
                step.mul(force_sum.mul(input_scale))
            } else {
                step.mul(quarter_force_sum().mul(input_scale)).mul(4.0)
            };
            let scaled_effective_mass = if z_total.is_finite() {
                step.mul_add(z_total.mul(input_scale), mass)
            } else {
                step.mul(2.0).mul_add(half_z_total().mul(input_scale), mass)
            };
            (mass, scaled_effective_mass, scaled_impulse)
        } else if effective_mass.is_finite() && impulse.is_finite() {
            (self.mass, effective_mass, impulse)
        } else {
            // Divide both sides by 2 * max(dt, 1) without forming an overflowing intermediate.
            let time_scale = time_step.max(1.0);
            let scaled_step = time_step.div(time_scale);
            let mass = self.mass.div(time_scale).mul(0.5);
            let impedance = z_a.mul(0.25).add(z_b.mul(0.25));
            (
                mass,
                scaled_step.mul_add(impedance, mass),
                scaled_step.mul(quarter_force_sum()),
            )
        };
        let momentum = mass.mul(v_old);
        let numerator = momentum.add(impulse);
        let v_new = if numerator.is_finite() && (momentum.is_normal() || v_old == 0.0) {
            numerator.div(effective_mass)
        } else {
            // Divide before multiplying to recover from momentum overflow or underflow,
            // unless doing so would lose precision in the mass ratio instead.
            let mass_ratio = mass.div(effective_mass);
            if numerator.is_finite() && !mass_ratio.is_normal() {
                numerator.div(effective_mass)
            } else {
                mass_ratio.mul_add(v_old, impulse.div(effective_mass))
            }
        };
        let x_new = time_step.mul_add(v_old.midpoint(v_new), self.position);

        let v_a = v_new.neg();
        let x_a = x_new.neg();
        let f_a = z_a.mul_add(v_a, c_a);
        let f_b = z_b.mul_add(v_new, c_b);
        let net_force = f_a.sub(f_b);
        ensure_finite(&[
            ("effective_mass", effective_mass),
            ("velocity", v_new),
            ("position", x_new),
            ("a.force", f_a),
            ("b.force", f_b),
            ("net_force", net_force),
        ])?;

        self.velocity = v_new;
        self.position = x_new;
        self.prev_net_force = net_force;

        let a = ports.translational_mechanical_mut(port_a)?;
        a.force = f_a;
        a.position = x_a;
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

/// Constructs a [`SimulationComponent`] for `mechanical::mass` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_mass`, `p_initial_position`, or `p_initial_velocity`
/// cannot be extracted in SI units.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let mass = extract_number(parameters, "p_mass")?;
    let position = extract_number(parameters, "p_initial_position")?;
    let velocity = extract_number(parameters, "p_initial_velocity")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;

    Ok(SimulationComponent::from_q(TranslatingMass {
        mass,
        initial_position: position,
        initial_velocity: velocity,
        position,
        velocity,
        prev_net_force: 0.0,
        port_a,
        port_b,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{
        NodeData, NodeId, SinglePortBinding, TranslationalMechanicalNodeData,
    };

    #[test]
    #[allow(clippy::float_arithmetic, clippy::unwrap_used)]
    fn preserves_velocity_when_combined_impedance_overflows() {
        let port_type = PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q);
        let mut bindings = ComponentPortBindings::new();
        let port_a = bindings.push_single_port(SinglePortBinding::new(
            port_key!("a").into(),
            NodeId::new(0),
            port_type,
            true,
        ));
        let port_b = bindings.push_single_port(SinglePortBinding::new(
            port_key!("b").into(),
            NodeId::new(1),
            port_type,
            true,
        ));
        let mut nodes = [
            NodeData::TranslationalMechanical(TranslationalMechanicalNodeData {
                char_impedance: 1e308,
                ..TranslationalMechanicalNodeData::default()
            }),
            NodeData::TranslationalMechanical(TranslationalMechanicalNodeData {
                char_impedance: 1e308,
                ..TranslationalMechanicalNodeData::default()
            }),
        ];
        let mut mass = TranslatingMass {
            mass: 5e-324,
            initial_position: 0.0,
            initial_velocity: 0.5e308,
            position: 0.0,
            velocity: 0.5e308,
            prev_net_force: 0.0,
            port_a,
            port_b,
        };
        let context = SimulationContext::new(5e-324, 5e-324, 0.0, 5e-324);
        let mut ports = PortData::new(&bindings, &mut nodes);

        mass.simulate_one_timestep(&context, &mut ports).unwrap();

        assert!(
            (mass.velocity - 0.5).abs() < 1e-12,
            "expected 0.5, got {}",
            mass.velocity
        );
    }
}
