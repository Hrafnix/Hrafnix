//! TLM C-type simulation implementation for `electric::capacitance` v1
//! (based on Hopsan's `ElectricCapacitance2`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Two-port electric capacitor with TLM numerical damping (Hopsan `ElectricCapacitance2`).
#[derive(Debug)]
struct ElectricCapacitance {
    /// Capacitance (`F`).
    capacitance: f64,
    /// Numerical damping factor `alpha` in `[0, 1)`.
    alpha: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl ElectricCapacitance {
    /// Computes the TLM characteristic impedance `Zc = dt / ((1 - alpha) * C)`.
    fn char_impedance(&self, time_step: f64) -> f64 {
        time_step.div(1.0_f64.sub(self.alpha).mul(self.capacitance))
    }
}

impl CComponent for ElectricCapacitance {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let zc = self.char_impedance(context.time_step());
        let (left_u, left_i) = {
            let a = ports.electric(port_a)?;
            (a.voltage, a.current)
        };
        let (right_u, right_i) = {
            let b = ports.electric(port_b)?;
            (b.voltage, b.current)
        };

        let a = ports.electric_mut(port_a)?;
        a.wave_variable = right_u.add(zc.mul(right_i));
        a.char_impedance = zc;

        let b = ports.electric_mut(port_b)?;
        b.wave_variable = left_u.add(zc.mul(left_i));
        b.char_impedance = zc;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let zc = self.char_impedance(context.time_step());
        let (left_i, left_c_prev) = {
            let a = ports.electric(port_a)?;
            (a.current, a.wave_variable)
        };
        let (right_i, right_c_prev) = {
            let b = ports.electric(port_b)?;
            (b.current, b.wave_variable)
        };

        let left_c_raw = right_c_prev.add(2.0_f64.mul(zc).mul(right_i));
        let right_c_raw = left_c_prev.add(2.0_f64.mul(zc).mul(left_i));
        let one_minus_alpha = 1.0_f64.sub(self.alpha);
        let left_c = self
            .alpha
            .mul(left_c_prev)
            .add(one_minus_alpha.mul(left_c_raw));
        let right_c = self
            .alpha
            .mul(right_c_prev)
            .add(one_minus_alpha.mul(right_c_raw));

        let a = ports.electric_mut(port_a)?;
        a.wave_variable = left_c;
        a.char_impedance = zc;

        let b = ports.electric_mut(port_b)?;
        b.wave_variable = right_c;
        b.char_impedance = zc;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::capacitance` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let capacitance = extract_number(parameters, "p_capacitance")?;
    let alpha = extract_number(parameters, "p_numerical_damping")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_c(ElectricCapacitance {
        capacitance,
        alpha,
        port_a,
        port_b,
    }))
}
