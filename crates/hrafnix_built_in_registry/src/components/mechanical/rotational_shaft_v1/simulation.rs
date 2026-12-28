//! TLM C-type simulation implementation for `mechanical::rotational_shaft` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Compliant rotational shaft with stiffness `k` and TLM numerical damping `alpha`.
#[derive(Debug)]
struct RotationalShaft {
    /// Torsional stiffness `k` (`N*m/rad`).
    stiffness: f64,
    /// Numerical damping factor `alpha` in `[0, 1)`.
    alpha: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
    /// Whether initial wave variables have been seeded.
    seeded_initial_waves: bool,
}

impl RotationalShaft {
    /// Computes `Zc = k * dt / (1 - alpha)`.
    fn char_impedance(&self, time_step: f64) -> f64 {
        self.stiffness.mul(time_step).div(1.0_f64.sub(self.alpha))
    }
}

impl CComponent for RotationalShaft {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);
        self.seeded_initial_waves = false;

        let zc = self.char_impedance(context.time_step());
        ports.rotational_mechanical_mut(port_a)?.char_impedance = zc;
        ports.rotational_mechanical_mut(port_b)?.char_impedance = zc;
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

        let zc = self.char_impedance(context.time_step());
        let (left_angle, left_w, left_c_prev) = {
            let a = ports.rotational_mechanical(port_a)?;
            (a.angle, a.angular_velocity, a.wave_variable)
        };
        let (right_angle, right_w, right_c_prev) = {
            let b = ports.rotational_mechanical(port_b)?;
            (b.angle, b.angular_velocity, b.wave_variable)
        };

        let (last_c_a, last_c_b) = if self.seeded_initial_waves {
            (left_c_prev, right_c_prev)
        } else {
            self.seeded_initial_waves = true;
            let tau0 = self.stiffness.mul(left_angle.add(right_angle));
            (tau0.sub(zc.mul(left_w)), tau0.sub(zc.mul(right_w)))
        };

        let one_minus_alpha = 1.0_f64.sub(self.alpha);
        let left_c_raw = last_c_b.add(2.0_f64.mul(zc).mul(right_w));
        let right_c_raw = last_c_a.add(2.0_f64.mul(zc).mul(left_w));
        let c_a = self.alpha.mul(last_c_a).add(one_minus_alpha.mul(left_c_raw));
        let c_b = self.alpha.mul(last_c_b).add(one_minus_alpha.mul(right_c_raw));

        let a = ports.rotational_mechanical_mut(port_a)?;
        a.wave_variable = c_a;
        a.char_impedance = zc;

        let b = ports.rotational_mechanical_mut(port_b)?;
        b.wave_variable = c_b;
        b.char_impedance = zc;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::rotational_shaft` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let alpha = extract_number(parameters, "p_numerical_damping")?;
    Ok(SimulationComponent::from_c(RotationalShaft {
        stiffness,
        alpha,
        port_a: None,
        port_b: None,
        seeded_initial_waves: false,
    }))
}
