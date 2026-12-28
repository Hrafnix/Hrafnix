//! TLM Q-type simulation implementation for `electric::variable_resistor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Two-port resistor whose conductance (`S`) is controlled by the `conductance` signal input.
#[derive(Debug)]
struct VariableResistor {
    /// Bound `a` electric port.
    port_a: PortHandle,
    /// Bound `b` electric port.
    port_b: PortHandle,
    /// Bound `conductance` signal input port.
    conductance: PortHandle,
}

impl QComponent for VariableResistor {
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
        let cond_port = self.conductance;

        let g = ports.signal_scalar(cond_port)?.max(0.0);
        let (c1, zc1) = {
            let a = ports.electric(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, zc2) = {
            let b = ports.electric(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let i2 = g.mul(c1.sub(c2)).div(1.0_f64.add(g.mul(zc1.add(zc2))));
        let i1 = i2.neg();
        let u1 = c1.add(i1.mul(zc1));
        let u2 = c2.add(i2.mul(zc2));

        let a = ports.electric_mut(port_a)?;
        a.voltage = u1;
        a.current = i1;

        let b = ports.electric_mut(port_b)?;
        b.voltage = u2;
        b.current = i2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::variable_resistor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let conductance = ports.port("conductance")?;
    Ok(SimulationComponent::from_q(VariableResistor {
        port_a,
        port_b,
        conductance,
    }))
}
