//! TLM Q-type simulation implementation for `mechanical::lossless_connector` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Rigid, massless translational mechanical connector linking ports `a` and `b`.
#[derive(Debug)]
struct LosslessConnector {
    /// Current position of port `b` (`m`).
    position: f64,
    /// Previous velocity of port `b` (`m/s`).
    velocity: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
}

impl QComponent for LosslessConnector {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);
        let b = ports.translational_mechanical(port_b)?;
        self.position = b.position;
        self.velocity = b.velocity;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = match self.port_a {
            Some(handle) => handle,
            None => ports.port("a")?,
        };
        let port_b = match self.port_b {
            Some(handle) => handle,
            None => ports.port("b")?,
        };

        let (c1, z1) = {
            let a = ports.translational_mechanical(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.translational_mechanical(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let z_sum = z1.add(z2);
        let v2 = if z_sum > 0.0 { c1.sub(c2).div(z_sum) } else { 0.0 };
        let v1 = v2.neg();
        let x2 = self
            .position
            .add(0.5_f64.mul(context.time_step()).mul(v2.add(self.velocity)));
        let f1 = c1.add(z1.mul(v1));
        let f2 = c2.add(z2.mul(v2));

        self.position = x2;
        self.velocity = v2;

        let a = ports.translational_mechanical_mut(port_a)?;
        a.velocity = v1;
        a.position = x2.neg();
        a.force = f1;

        let b = ports.translational_mechanical_mut(port_b)?;
        b.velocity = v2;
        b.position = x2;
        b.force = f2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::lossless_connector` v1.
#[allow(clippy::unnecessary_wraps)]
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    Ok(SimulationComponent::from_q(LosslessConnector {
        position: 0.0,
        velocity: 0.0,
        port_a: None,
        port_b: None,
    }))
}
