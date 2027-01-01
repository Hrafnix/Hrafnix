//! TLM C-type simulation implementation for `mechanical::linear_spring` v1
//! (based on Hopsan's `MechanicTranslationalSpring`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::ensure_finite;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul, Neg};

/// Ideal two-ended 1D translational linear spring (Hopsan `MechanicTranslationalSpring`).
#[derive(Debug)]
struct LinearSpring {
    /// Spring stiffness `k` in `N/m`.
    stiffness: f64,
    /// Unstretched rest length `L0` in meters.
    rest_length: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl CComponent for LinearSpring {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let zc = self.stiffness.mul(context.time_step());
        ensure_finite(&[("char_impedance", zc)])?;
        ports.translational_mechanical_mut(port_a)?.char_impedance = zc;
        ports.translational_mechanical_mut(port_b)?.char_impedance = zc;
        Ok(())
    }

    fn post_initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let zc = self.stiffness.mul(context.time_step());

        let (x_a, v_a) = {
            let a = ports.translational_mechanical(port_a)?;
            (a.position, a.velocity)
        };
        let (x_b, v_b) = {
            let b = ports.translational_mechanical(port_b)?;
            (b.position, b.velocity)
        };

        // Seed initial wave variables from the Q-component start positions and velocities written
        // during `initialize()`:
        //   f0 = k * (x_a + x_b + L0)   (inward-positive TLM convention: compression > 0, tension < 0)
        //   c_a(0) = f0 - Zc * v_a,   c_b(0) = f0 - Zc * v_b
        let displacement = x_a.add(x_b).add(self.rest_length);
        let f0 = if displacement.is_finite() {
            self.stiffness.mul(displacement)
        } else {
            // Quarter-scale the three terms to keep their sum finite before applying stiffness.
            let quarter_displacement = x_a
                .mul(0.25)
                .add(x_b.mul(0.25))
                .add(self.rest_length.mul(0.25));
            self.stiffness.mul(quarter_displacement).mul(4.0)
        };
        let c_a = zc.neg().mul_add(v_a, f0);
        let c_b = zc.neg().mul_add(v_b, f0);
        ensure_finite(&[("a.wave_variable", c_a), ("b.wave_variable", c_b)])?;

        let a_mut = ports.translational_mechanical_mut(port_a)?;
        a_mut.wave_variable = c_a;
        a_mut.char_impedance = zc;

        let b_mut = ports.translational_mechanical_mut(port_b)?;
        b_mut.wave_variable = c_b;
        b_mut.char_impedance = zc;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let zc = self.stiffness.mul(context.time_step());

        let (v_a, last_c_a) = {
            let a = ports.translational_mechanical(port_a)?;
            (a.velocity, a.wave_variable)
        };
        let (v_b, last_c_b) = {
            let b = ports.translational_mechanical(port_b)?;
            (b.velocity, b.wave_variable)
        };

        // Hopsan TLM spring wave equations (alpha = 0):
        //   c1[k] = c2[k-1] + 2 * Zc * v2[k-1]
        //   c2[k] = c1[k-1] + 2 * Zc * v1[k-1]
        let doubled_zc = zc.mul(2.0);
        let reflect = |velocity: f64, previous: f64| {
            if doubled_zc.is_finite() {
                doubled_zc.mul_add(velocity, previous)
            } else {
                // Move the factor of two to velocity if doubling the impedance overflows.
                zc.mul_add(velocity.mul(2.0), previous)
            }
        };
        let c_a = reflect(v_b, last_c_b);
        let c_b = reflect(v_a, last_c_a);
        ensure_finite(&[("a.wave_variable", c_a), ("b.wave_variable", c_b)])?;

        let a_mut = ports.translational_mechanical_mut(port_a)?;
        a_mut.wave_variable = c_a;
        a_mut.char_impedance = zc;

        let b_mut = ports.translational_mechanical_mut(port_b)?;
        b_mut.wave_variable = c_b;
        b_mut.char_impedance = zc;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::linear_spring` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_stiffness` or `p_rest_length` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let rest_length = extract_number(parameters, "p_rest_length")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_c(LinearSpring {
        stiffness,
        rest_length,
        port_a,
        port_b,
    }))
}
