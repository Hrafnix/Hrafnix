//! TLM Q-type simulation implementation for `hydraulic::lossless_t_connector` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Lossless three-port hydraulic T-junction (`p_a = p_b = p_c`, `q_a + q_b + q_c = 0`).
#[derive(Debug)]
struct HydraulicLosslessTConnector {
    /// Bound port `a`.
    a: PortHandle,
    /// Bound port `b`.
    b: PortHandle,
    /// Bound port `c`.
    c: PortHandle,
}

impl QComponent for HydraulicLosslessTConnector {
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
        let port_a = self.a;
        let port_b = self.b;
        let port_c = self.c;

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let (c3, z3) = {
            let c = ports.hydraulic(port_c)?;
            (c.wave_variable, c.char_impedance)
        };

        let g1 = 1.0_f64.div(z1.max(1e-9));
        let g2 = 1.0_f64.div(z2.max(1e-9));
        let g3 = 1.0_f64.div(z3.max(1e-9));
        let g_sum = g1.add(g2).add(g3);
        let p = c1
            .mul(g1)
            .add(c2.mul(g2))
            .add(c3.mul(g3))
            .div(g_sum)
            .max(0.0);

        let q1 = p.sub(c1).mul(g1);
        let q2 = p.sub(c2).mul(g2);
        let q3 = p.sub(c3).mul(g3);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p;
        b.flow = q2;

        let c = ports.hydraulic_mut(port_c)?;
        c.pressure = p;
        c.flow = q3;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::lossless_t_connector` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let a = ports.port("a")?;
    let b = ports.port("b")?;
    let c = ports.port("c")?;
    Ok(SimulationComponent::from_q(HydraulicLosslessTConnector {
        a,
        b,
        c,
    }))
}
