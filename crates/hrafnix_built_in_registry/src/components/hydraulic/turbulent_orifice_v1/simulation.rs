//! TLM Q-type simulation implementation for `hydraulic::turbulent_orifice` v1
//! (based on Hopsan's `HydraulicTurbulentOrifice`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Two-port hydraulic turbulent orifice with TLM-coupled flow and cavitation handling
/// (Hopsan `HydraulicTurbulentOrifice`).
#[derive(Debug)]
struct HydraulicTurbulentOrifice {
    /// Combined flow coefficient `Ks = Cq * A * sqrt(2 / rho)` (`m^3 / (s * sqrt(Pa))`).
    ks: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl HydraulicTurbulentOrifice {
    /// Computes TLM-coupled turbulent flow from port `a` to port `b` (Hopsan `TurbulentFlowFunction`).
    fn turbulent_flow(&self, c1: f64, c2: f64, zc1: f64, zc2: f64) -> f64 {
        let half = self.ks.mul(zc1.add(zc2)).mul(0.5);
        let quad = half.mul(half);
        if c1 > c2 {
            self.ks.mul(libm::sqrt(c1.sub(c2).add(quad)).sub(half))
        } else {
            self.ks.mul(half.sub(libm::sqrt(c2.sub(c1).add(quad))))
        }
    }
}

impl QComponent for HydraulicTurbulentOrifice {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.simulate_one_timestep(context, ports)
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

        let mut q2 = self.turbulent_flow(c1, c2, zc1, zc2);
        let mut q1 = q2.neg();
        let mut p1 = c1.add(q1.mul(zc1));
        let mut p2 = c2.add(q2.mul(zc2));

        // Cavitation check (matches Hopsan's HydraulicTurbulentOrifice).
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
            q2 = self.turbulent_flow(c1, c2, zc1, zc2);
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

/// Constructs a [`SimulationComponent`] for `hydraulic::turbulent_orifice` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let area = extract_number(parameters, "p_area")?.abs();
    let cq = extract_number(parameters, "p_flow_coefficient")?;
    let rho = extract_number(parameters, "p_oil_density")?;
    let ks = cq.mul(area).mul(libm::sqrt(2.0_f64.div(rho)));
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(HydraulicTurbulentOrifice {
        ks,
        port_a,
        port_b,
    }))
}
