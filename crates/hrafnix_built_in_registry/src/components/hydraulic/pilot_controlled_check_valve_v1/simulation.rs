//! TLM Q-type simulation implementation for `hydraulic::pilot_controlled_check_valve` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Pilot-controlled check valve opening freely from `a` to `b`, and in reverse when pilot opens it.
#[derive(Debug)]
struct PilotControlledCheckValve {
    /// Restrictor coefficient `Kc` (`m^3 / (s * Pa)`).
    kc: f64,
    /// Pilot area ratio.
    pilot_ratio: f64,
    /// Cracking pressure (`Pa`).
    cracking_pressure: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `pilot` port.
    pilot: PortHandle,
}

impl QComponent for PilotControlledCheckValve {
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
        let pilot = self.pilot;

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let c_pilot = ports.hydraulic(pilot)?.wave_variable;

        let pilot_open = self.pilot_ratio.mul(c_pilot).add(c1) > c2.add(self.cracking_pressure);
        let q2 = if c1 > c2.add(self.cracking_pressure) {
            self.kc
                .mul(c1.sub(c2).sub(self.cracking_pressure))
                .div(1.0_f64.add(self.kc.mul(z1.add(z2))))
        } else if pilot_open {
            self.kc
                .mul(c1.sub(c2))
                .div(1.0_f64.add(self.kc.mul(z1.add(z2))))
        } else {
            0.0
        };
        let q1 = q2.neg();
        let p1 = c1.add(z1.mul(q1)).max(0.0);
        let p2 = c2.add(z2.mul(q2)).max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;

        let p_node = ports.hydraulic_mut(pilot)?;
        p_node.flow = 0.0;
        p_node.pressure = c_pilot.max(0.0);
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::pilot_controlled_check_valve` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let kc = extract_number(parameters, "p_restrictor_coefficient")?;
    let pilot_ratio = extract_number(parameters, "p_pilot_ratio")?;
    let cracking_pressure = extract_number(parameters, "p_cracking_pressure")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let pilot = ports.port("pilot")?;
    Ok(SimulationComponent::from_q(PilotControlledCheckValve {
        kc,
        pilot_ratio,
        cracking_pressure,
        port_a,
        port_b,
        pilot,
    }))
}
