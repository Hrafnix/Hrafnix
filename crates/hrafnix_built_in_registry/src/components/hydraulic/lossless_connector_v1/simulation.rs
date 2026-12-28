//! TLM Q-type simulation implementation for `hydraulic::lossless_connector` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Lossless two-port hydraulic junction (`p_a = p_b`, `q_a + q_b = 0`).
#[derive(Debug)]
struct HydraulicLosslessConnector {
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl QComponent for HydraulicLosslessConnector {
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

        let z_sum = z1.add(z2);
        let q2 = if z_sum > 0.0 {
            c1.sub(c2).div(z_sum)
        } else {
            0.0
        };
        let q1 = q2.neg();
        let p = c1.add(z1.mul(q1)).max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p;
        b.flow = q2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::lossless_connector` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(HydraulicLosslessConnector {
        port_a,
        port_b,
    }))
}
