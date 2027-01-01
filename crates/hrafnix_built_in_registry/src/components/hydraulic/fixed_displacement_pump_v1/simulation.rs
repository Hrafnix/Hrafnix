//! TLM Q-type simulation implementation for `hydraulic::fixed_displacement_pump` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Fixed-displacement hydraulic pump transferring flow from inlet `a` to outlet `b`.
#[derive(Debug)]
struct FixedDisplacementPump {
    /// Ideal flow `D * w / (2*pi)` (`m^3/s`).
    ideal_flow: f64,
    /// Internal leakage coefficient `C_leak` (`m^3 / (s * Pa)`).
    leakage: f64,
    /// Bound inlet port `a`.
    port_a: PortHandle,
    /// Bound outlet port `b`.
    port_b: PortHandle,
}

impl QComponent for FixedDisplacementPump {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let q2 = self
            .ideal_flow
            .add(self.leakage.mul(c1.sub(c2)))
            .div(1.0_f64.add(self.leakage.mul(z1.add(z2))));
        let q1 = q2.neg();
        let p1 = c1.add(z1.mul(q1)).max(0.0);
        let p2 = c2.add(z2.mul(q2)).max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::fixed_displacement_pump` v1.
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
    let omega = extract_number(parameters, "p_angular_velocity")?;
    let leakage = extract_number(parameters, "p_leakage_coefficient")?;
    let ideal_flow = displacement.mul(omega).div(std::f64::consts::TAU);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(FixedDisplacementPump {
        ideal_flow,
        leakage,
        port_a,
        port_b,
    }))
}
