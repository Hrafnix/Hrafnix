//! TLM C-type simulation implementation for `mechanical::spring_with_slack` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Compression-only translational spring with slack when separation exceeds `p_rest_length`.
#[derive(Debug)]
struct SpringWithSlack {
    /// Spring stiffness `k` (`N/m`).
    stiffness: f64,
    /// Unstretched rest length `L0` (`m`).
    rest_length: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
}

impl CComponent for SpringWithSlack {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);

        let zc = self.stiffness.mul(context.time_step());
        ports.translational_mechanical_mut(port_a)?.char_impedance = zc;
        ports.translational_mechanical_mut(port_b)?.char_impedance = zc;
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

        let (left_x, left_v, left_c_prev) = {
            let a = ports.translational_mechanical(port_a)?;
            (a.position, a.velocity, a.wave_variable)
        };
        let (right_x, right_v, right_c_prev) = {
            let b = ports.translational_mechanical(port_b)?;
            (b.position, b.velocity, b.wave_variable)
        };

        let compression = left_x.add(right_x).add(self.rest_length);
        let (c_a, c_b, zc) = if compression > 0.0 {
            let zc_active = self.stiffness.mul(context.time_step());
            let next_a = left_c_prev.max(0.0).add(2.0_f64.mul(zc_active).mul(right_v)).max(0.0);
            let next_b = right_c_prev.max(0.0).add(2.0_f64.mul(zc_active).mul(left_v)).max(0.0);
            (next_a, next_b, zc_active)
        } else {
            (0.0, 0.0, 0.0)
        };

        let a = ports.translational_mechanical_mut(port_a)?;
        a.wave_variable = c_a;
        a.char_impedance = zc;

        let b = ports.translational_mechanical_mut(port_b)?;
        b.wave_variable = c_b;
        b.char_impedance = zc;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::spring_with_slack` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let rest_length = extract_number(parameters, "p_rest_length")?;
    Ok(SimulationComponent::from_c(SpringWithSlack {
        stiffness,
        rest_length,
        port_a: None,
        port_b: None,
    }))
}
