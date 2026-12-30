//! TLM Q-type simulation implementation for `hydraulic::centrifugal_pump` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Centrifugal hydraulic pump with Euler shutoff head `dp_0 = 0.5 * rho * (w * D / 2)^2`.
#[derive(Debug)]
struct CentrifugalPump {
    /// Shutoff pressure rise `dp_0` (`Pa`).
    shutoff_dp: f64,
    /// Linear internal hydraulic resistance (`Pa*s/m^3`).
    internal_resistance: f64,
    /// Bound inlet port `a`.
    port_a: PortHandle,
    /// Bound outlet port `b`.
    port_b: PortHandle,
}

impl QComponent for CentrifugalPump {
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

        let denom = self.internal_resistance.add(z1).add(z2).max(1e-6);
        let q2 = c1.add(self.shutoff_dp).sub(c2).div(denom);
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

/// Constructs a [`SimulationComponent`] for `hydraulic::centrifugal_pump` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let omega = extract_number(parameters, "p_angular_velocity")?;
    let diameter = extract_number(parameters, "p_impeller_diameter")?;
    let width = extract_number(parameters, "p_impeller_width")?;
    let rho = extract_number(parameters, "p_oil_density")?;

    let tip_speed = omega.mul(diameter).mul(0.5);
    let shutoff_dp = 0.5_f64.mul(rho).mul(tip_speed.mul(tip_speed));
    let area = std::f64::consts::PI.mul(diameter).mul(width).max(1e-9);
    let internal_resistance = rho.mul(tip_speed.abs().max(1.0)).div(area);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;

    Ok(SimulationComponent::from_q(CentrifugalPump {
        shutoff_dp,
        internal_resistance,
        port_a,
        port_b,
    }))
}
