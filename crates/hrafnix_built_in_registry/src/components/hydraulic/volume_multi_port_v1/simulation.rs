//! TLM C-type simulation implementation for `hydraulic::volume_multi_port` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, MultiPortHandle, PortData, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Multi-port compressible hydraulic volume with TLM numerical damping.
#[derive(Debug)]
struct HydraulicVolumeMultiPort {
    /// Fluid volume (`m^3`).
    volume: f64,
    /// Effective bulk modulus (`Pa`).
    bulk_modulus: f64,
    /// Numerical damping factor `alpha` in `[0, 1)`.
    alpha: f64,
    /// Bound `hydraulic` multiport handle.
    port: Option<MultiPortHandle>,
}

impl HydraulicVolumeMultiPort {
    /// Computes per-subport characteristic impedance `Zc = (n / 2) * (beta / V) * dt / (1 - alpha)`.
    fn char_impedance(&self, count: usize, time_step: f64) -> f64 {
        let n = f64::from(u32::try_from(count).unwrap_or(1));
        n.mul(0.5)
            .mul(self.bulk_modulus.div(self.volume))
            .mul(time_step)
            .div(1.0_f64.sub(self.alpha))
    }
}

impl CComponent for HydraulicVolumeMultiPort {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let Some(handle) = self.port else {
            return Ok(());
        };
        let count = ports.multi_port_len(handle)?;
        if count == 0 {
            return Ok(());
        }
        let zc = self.char_impedance(count, context.time_step());
        for i in 0..count {
            let node = ports.hydraulic_subport_mut(handle, i)?;
            node.wave_variable = node.pressure;
            node.char_impedance = zc;
        }
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let Some(handle) = self.port else {
            return Ok(());
        };
        let count = ports.multi_port_len(handle)?;
        if count == 0 {
            return Ok(());
        }
        let zc = self.char_impedance(count, context.time_step());
        let n = f64::from(u32::try_from(count).unwrap_or(1));

        let mut c_sum = 0.0_f64;
        for i in 0..count {
            let node = ports.hydraulic_subport_mut(handle, i)?;
            c_sum = c_sum.add(node.wave_variable.add(2.0_f64.mul(zc).mul(node.flow)));
        }
        let c_mean = c_sum.div(n);
        let one_minus_alpha = 1.0_f64.sub(self.alpha);

        for i in 0..count {
            let node = ports.hydraulic_subport_mut(handle, i)?;
            let prev_c = node.wave_variable;
            let raw_c = 2.0_f64
                .mul(c_mean)
                .sub(prev_c)
                .sub(2.0_f64.mul(zc).mul(node.flow));
            node.wave_variable = self
                .alpha
                .mul(prev_c)
                .add(one_minus_alpha.mul(raw_c))
                .max(0.0);
            node.char_impedance = zc;
        }
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::volume_multi_port` v1.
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
    let port = ports.multi_port("hydraulic").ok();
    Ok(SimulationComponent::from_c(HydraulicVolumeMultiPort {
        volume,
        bulk_modulus,
        alpha,
        port,
    }))
}
