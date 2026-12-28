//! TLM Q-type simulation implementation for `hydraulic::shuttle_valve` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Hydraulic shuttle valve connecting the higher-pressure inlet (`a` or `b`) to `out`.
#[derive(Debug)]
struct ShuttleValve {
    /// Bound inlet `a`.
    inlet_a: PortHandle,
    /// Bound inlet `b`.
    inlet_b: PortHandle,
    /// Bound outlet `out`.
    outlet: PortHandle,
}

impl QComponent for ShuttleValve {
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
        let port_a = self.inlet_a;
        let port_b = self.inlet_b;
        let port_out = self.outlet;

        let (c_a, z_a) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c_b, z_b) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let (c_out, z_out) = {
            let o = ports.hydraulic(port_out)?;
            (o.wave_variable, o.char_impedance)
        };

        let kc = 1.0e-7_f64;
        let (q_a, q_b, q_out) = if c_a >= c_b {
            let q = kc
                .mul(c_a.sub(c_out))
                .div(1.0_f64.add(kc.mul(z_a.add(z_out))))
                .max(0.0);
            (q.neg(), 0.0, q)
        } else {
            let q = kc
                .mul(c_b.sub(c_out))
                .div(1.0_f64.add(kc.mul(z_b.add(z_out))))
                .max(0.0);
            (0.0, q.neg(), q)
        };

        let a = ports.hydraulic_mut(port_a)?;
        a.flow = q_a;
        a.pressure = c_a.add(z_a.mul(q_a)).max(0.0);

        let b = ports.hydraulic_mut(port_b)?;
        b.flow = q_b;
        b.pressure = c_b.add(z_b.mul(q_b)).max(0.0);

        let o = ports.hydraulic_mut(port_out)?;
        o.flow = q_out;
        o.pressure = c_out.add(z_out.mul(q_out)).max(0.0);
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::shuttle_valve` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let inlet_a = ports.port("a")?;
    let inlet_b = ports.port("b")?;
    let outlet = ports.port("out")?;
    Ok(SimulationComponent::from_q(ShuttleValve {
        inlet_a,
        inlet_b,
        outlet,
    }))
}
