//! TLM Q-type simulation implementation for `electric::inductance` v1
//! (closed-form bilinear solution matching Hopsan's `ElectricInductance`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Two-port electric inductor with bilinear (trapezoidal) TLM integration
/// (matches Hopsan's `ElectricInductance`).
#[derive(Debug)]
struct ElectricInductance {
    /// Inductance `L` (`H`).
    inductance: f64,
    /// Current `i2` from port `a` to port `b` at the previous step (`A`).
    current: f64,
    /// Voltage drop `u1 - u2` at the previous step (`V`).
    prev_voltage_drop: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl QComponent for ElectricInductance {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let u1 = ports.electric(port_a)?.voltage;
        let (u2, i2) = {
            let b = ports.electric(port_b)?;
            (b.voltage, b.current)
        };
        self.current = i2;
        self.prev_voltage_drop = u1.sub(u2);
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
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

        // Closed-form trapezoidal solution of L * di2/dt = u1 - u2 with u1 = c1 - Zc1*i2, u2 = c2 + Zc2*i2:
        //   (L + 0.5*dt*(Zc1 + Zc2)) * i2 = L * i2_prev + 0.5*dt * (prev_drop + c1 - c2)
        let half_dt = 0.5_f64.mul(context.time_step());
        let i2 = self
            .inductance
            .mul(self.current)
            .add(half_dt.mul(self.prev_voltage_drop.add(c1).sub(c2)))
            .div(self.inductance.add(half_dt.mul(zc1.add(zc2))));
        let i1 = i2.neg();
        let u1 = c1.add(i1.mul(zc1));
        let u2 = c2.add(i2.mul(zc2));

        self.current = i2;
        self.prev_voltage_drop = u1.sub(u2);

        let a = ports.electric_mut(port_a)?;
        a.voltage = u1;
        a.current = i1;

        let b = ports.electric_mut(port_b)?;
        b.voltage = u2;
        b.current = i2;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::inductance` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_inductance` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let inductance = extract_number(parameters, "p_inductance")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_q(ElectricInductance {
        inductance,
        current: 0.0,
        prev_voltage_drop: 0.0,
        port_a,
        port_b,
    }))
}
