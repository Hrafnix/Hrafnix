//! TLM Q-type simulation implementation for `electric::pwm_dc_converter` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Averaged PWM DC-DC converter between electric ports `a` (input) and `b` (output).
#[derive(Debug)]
struct PwmDcConverter {
    /// Internal resistance at duty cycle 0 (`Ohm`).
    r0: f64,
    /// Internal resistance at duty cycle 1 (`Ohm`).
    r1: f64,
    /// Minimum output voltage (`V`).
    u_min: f64,
    /// Maximum output voltage (`V`).
    u_max: f64,
    /// Bound `a` electric port.
    port_a: PortHandle,
    /// Bound `b` electric port.
    port_b: PortHandle,
    /// Bound `duty_cycle` signal input.
    duty_cycle: PortHandle,
    /// Bound `voltage` signal output.
    voltage_out: PortHandle,
}

impl QComponent for PwmDcConverter {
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
        let duty_port = self.duty_cycle;
        let v_out_port = self.voltage_out;

        let d = ports.signal_scalar(duty_port)?.clamp(0.0, 1.0);
        let (c1, zc1) = {
            let a = ports.electric(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, zc2) = {
            let b = ports.electric(port_b)?;
            (b.wave_variable, b.char_impedance)
        };

        let r_eff = self.r0.add(d.mul(self.r1.sub(self.r0))).max(1e-9);
        let u_target = d.mul(c1).clamp(self.u_min, self.u_max);
        let i2 = u_target.sub(c2).div(r_eff.add(zc2));
        let i1 = d.mul(i2).neg();
        let u1 = c1.add(i1.mul(zc1));
        let u2 = c2.add(i2.mul(zc2)).clamp(self.u_min, self.u_max);

        let a = ports.electric_mut(port_a)?;
        a.voltage = u1;
        a.current = i1;

        let b = ports.electric_mut(port_b)?;
        b.voltage = u2;
        b.current = i2;

        ports.set_signal_scalar(v_out_port, u2)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::pwm_dc_converter` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let r0 = extract_number(parameters, "p_resistance_0")?;
    let r1 = extract_number(parameters, "p_resistance_1")?;
    let u_min = extract_number(parameters, "p_minimum_voltage")?;
    let u_max = extract_number(parameters, "p_maximum_voltage")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let duty_cycle = ports.port("duty_cycle")?;
    let voltage_out = ports.port("voltage")?;
    Ok(SimulationComponent::from_q(PwmDcConverter {
        r0,
        r1,
        u_min,
        u_max,
        port_a,
        port_b,
        duty_cycle,
        voltage_out,
    }))
}
