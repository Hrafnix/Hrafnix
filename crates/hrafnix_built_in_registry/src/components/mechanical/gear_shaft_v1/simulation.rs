//! TLM C-type simulation implementation for `mechanical::gear_shaft` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Compliant geared rotational shaft (`tau_b = n * tau_a`, `w_a = n * w_b`).
#[derive(Debug)]
struct GearShaft {
    /// Gear ratio `n`.
    gear_ratio: f64,
    /// Torsional stiffness referred to port `a` (`N*m/rad`).
    stiffness: f64,
    /// Numerical damping factor `alpha` in `[0, 1)`.
    alpha: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
}

impl CComponent for GearShaft {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);

        let zc_a = self
            .stiffness
            .mul(context.time_step())
            .div(1.0_f64.sub(self.alpha));
        let zc_b = self.gear_ratio.mul(self.gear_ratio).mul(zc_a);
        ports.rotational_mechanical_mut(port_a)?.char_impedance = zc_a;
        ports.rotational_mechanical_mut(port_b)?.char_impedance = zc_b;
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

        let n = self.gear_ratio;
        let zc_a = self
            .stiffness
            .mul(context.time_step())
            .div(1.0_f64.sub(self.alpha));
        let zc_b = n.mul(n).mul(zc_a);

        let (left_w, left_c_prev) = {
            let a = ports.rotational_mechanical(port_a)?;
            (a.angular_velocity, a.wave_variable)
        };
        let (right_w, right_c_prev) = {
            let b = ports.rotational_mechanical(port_b)?;
            (b.angular_velocity, b.wave_variable)
        };

        let one_minus_alpha = 1.0_f64.sub(self.alpha);
        let left_c_raw = if n.abs() > 1e-12 {
            right_c_prev.div(n).add(2.0_f64.mul(zc_a).mul(n).mul(right_w))
        } else {
            0.0
        };
        let right_c_raw = n
            .mul(left_c_prev)
            .add(2.0_f64.mul(zc_a).mul(n).mul(left_w));

        let c_a = self.alpha.mul(left_c_prev).add(one_minus_alpha.mul(left_c_raw));
        let c_b = self
            .alpha
            .mul(right_c_prev)
            .add(one_minus_alpha.mul(right_c_raw));

        let a = ports.rotational_mechanical_mut(port_a)?;
        a.wave_variable = c_a;
        a.char_impedance = zc_a;

        let b = ports.rotational_mechanical_mut(port_b)?;
        b.wave_variable = c_b;
        b.char_impedance = zc_b;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::gear_shaft` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let gear_ratio = extract_number(parameters, "p_gear_ratio")?;
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let alpha = extract_number(parameters, "p_numerical_damping")?;
    Ok(SimulationComponent::from_c(GearShaft {
        gear_ratio,
        stiffness,
        alpha,
        port_a: None,
        port_b: None,
    }))
}
