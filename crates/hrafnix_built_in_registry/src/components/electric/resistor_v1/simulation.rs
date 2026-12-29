//! TLM Q-type simulation implementation for `electric::resistor` v1
//! (based on Hopsan's `ElectricResistor`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Two-port linear resistor parameterized by conductance `G = 1 / R` (Hopsan `ElectricResistor`).
#[derive(Debug)]
struct ElectricResistor {
    /// Electrical conductance (`S = A / V`).
    conductance: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl QComponent for ElectricResistor {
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

        let (c1, zc1) = {
            let a = ports.electric(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, zc2) = {
            let b = ports.electric(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let g = self.conductance;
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

/// Constructs a [`SimulationComponent`] for `electric::resistor` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_conductance` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let conductance = extract_number(parameters, "p_conductance")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(ElectricResistor {
        conductance,
        port_a,
        port_b,
    }))
}
