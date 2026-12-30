//! TLM Q-type simulation implementation for `hydraulic::laminar_orifice` v1
//! (based on Hopsan's `HydraulicLaminarOrifice`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Two-port hydraulic laminar orifice with cavitation handling (Hopsan `HydraulicLaminarOrifice`).
#[derive(Debug)]
struct HydraulicLaminarOrifice {
    /// Pressure-flow coefficient `Kc` (`m^3 / (s * Pa)`).
    kc: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl QComponent for HydraulicLaminarOrifice {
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

        let (mut c1, mut zc1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (mut c2, mut zc2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let kc = self.kc.abs();
        let mut q2 = kc.mul(c1.sub(c2)).div(1.0_f64.add(kc.mul(zc1.add(zc2))));
        let mut q1 = q2.neg();
        let mut p1 = c1.add(q1.mul(zc1));
        let mut p2 = c2.add(q2.mul(zc2));

        // Cavitation check (matches Hopsan's HydraulicLaminarOrifice).
        let mut cavitated = false;
        if p1 < 0.0 {
            c1 = 0.0;
            zc1 = 0.0;
            cavitated = true;
        }
        if p2 < 0.0 {
            c2 = 0.0;
            zc2 = 0.0;
            cavitated = true;
        }
        if cavitated {
            q2 = kc.mul(c1.sub(c2)).div(1.0_f64.add(kc.mul(zc1.add(zc2))));
            q1 = q2.neg();
            p1 = c1.add(q1.mul(zc1)).max(0.0);
            p2 = c2.add(q2.mul(zc2)).max(0.0);
        }

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::laminar_orifice` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_pressure_flow_coefficient` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let kc = extract_number(parameters, "p_pressure_flow_coefficient")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(HydraulicLaminarOrifice {
        kc,
        port_a,
        port_b,
    }))
}
