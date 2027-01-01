//! TLM C-type simulation implementation for `hydraulic::volume` v1
//! (based on Hopsan's `HydraulicVolume`).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Two-port compressible hydraulic volume with TLM numerical damping (Hopsan `HydraulicVolume`).
#[derive(Debug)]
struct HydraulicVolume {
    /// Fluid volume (`m^3`).
    volume: f64,
    /// Effective bulk modulus (`Pa`).
    bulk_modulus: f64,
    /// Numerical damping factor `alpha` in `[0, 1)`.
    alpha: f64,
    /// Bound port `a` (left end).
    port_a: PortHandle,
    /// Bound port `b` (right end).
    port_b: PortHandle,
}

impl HydraulicVolume {
    /// Computes the TLM characteristic impedance `Zc = (beta_e / V) * dt / (1 - alpha)`.
    fn char_impedance(&self, time_step: f64) -> f64 {
        self.bulk_modulus
            .div(self.volume)
            .mul(time_step)
            .div(1.0_f64.sub(self.alpha))
    }
}

impl CComponent for HydraulicVolume {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let zc = self.char_impedance(context.time_step());
        let (p_a, q_a) = {
            let a = ports.hydraulic(port_a)?;
            (a.pressure, a.flow)
        };
        let (p_b, q_b) = {
            let b = ports.hydraulic(port_b)?;
            (b.pressure, b.flow)
        };

        let a = ports.hydraulic_mut(port_a)?;
        a.wave_variable = p_b.add(zc.mul(q_b));
        a.char_impedance = zc;

        let b = ports.hydraulic_mut(port_b)?;
        b.wave_variable = p_a.add(zc.mul(q_a));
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
        let (left_q, left_c_prev) = {
            let a = ports.hydraulic(port_a)?;
            (a.flow, a.wave_variable)
        };
        let (right_q, right_c_prev) = {
            let b = ports.hydraulic(port_b)?;
            (b.flow, b.wave_variable)
        };

        let left_c_raw = right_c_prev.add(2.0_f64.mul(zc).mul(right_q));
        let right_c_raw = left_c_prev.add(2.0_f64.mul(zc).mul(left_q));
        let one_minus_alpha = 1.0_f64.sub(self.alpha);
        let left_c = self
            .alpha
            .mul(left_c_prev)
            .add(one_minus_alpha.mul(left_c_raw));
        let right_c = self
            .alpha
            .mul(right_c_prev)
            .add(one_minus_alpha.mul(right_c_raw));

        let a = ports.hydraulic_mut(port_a)?;
        a.wave_variable = left_c;
        a.char_impedance = zc;

        let b = ports.hydraulic_mut(port_b)?;
        b.wave_variable = right_c;
        b.char_impedance = zc;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::volume` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let volume = extract_number(parameters, "p_volume")?;
    let bulk_modulus = extract_number(parameters, "p_bulk_modulus")?;
    let alpha = extract_number(parameters, "p_numerical_damping")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    Ok(SimulationComponent::from_c(HydraulicVolume {
        volume,
        bulk_modulus,
        alpha,
        port_a,
        port_b,
    }))
}
