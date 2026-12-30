//! TLM Q-type simulation implementation for `hydraulic::accumulator` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Gas-charged hydraulic accumulator obeying polytropic law `p_gas * V_gas^n = p_0 * V_0^n`.
#[derive(Debug)]
struct HydraulicAccumulator {
    /// Total nominal gas volume `V_0` (`m^3`).
    total_volume: f64,
    /// Polytropic exponent `n`.
    gamma: f64,
    /// Precharge gas pressure `p_0` (`Pa`).
    precharge: f64,
    /// Current gas volume (`m^3`).
    gas_volume: f64,
    /// Bound `hydraulic` port.
    hydraulic: PortHandle,
    /// Bound `gas_pressure` signal output.
    gas_pressure_port: PortHandle,
    /// Bound `gas_volume` signal output.
    gas_volume_port: PortHandle,
}

impl HydraulicAccumulator {
    /// Computes gas pressure from current `gas_volume`.
    fn gas_pressure(&self) -> f64 {
        let ratio = self.total_volume.div(self.gas_volume.max(1e-9));
        self.precharge.mul(libm::pow(ratio, self.gamma))
    }
}

impl QComponent for HydraulicAccumulator {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let gp = self.gas_pressure_port;
        let gv = self.gas_volume_port;

        let p0 = ports.hydraulic(hydraulic)?.pressure;
        self.gas_volume = if p0 > self.precharge && self.gamma > 0.0 {
            self.total_volume
                .mul(libm::pow(self.precharge.div(p0), 1.0_f64.div(self.gamma)))
                .clamp(self.total_volume.mul(0.05), self.total_volume)
        } else {
            self.total_volume
        };
        let p_gas = self.gas_pressure();
        ports.set_signal_scalar(gp, p_gas)?;
        ports.set_signal_scalar(gv, self.gas_volume)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let gp = self.gas_pressure_port;
        let gv = self.gas_volume_port;

        let (c, zc) = {
            let node = ports.hydraulic(hydraulic)?;
            (node.wave_variable, node.char_impedance)
        };

        let p_gas = self.gas_pressure();
        // Flow positive into connected node (out of accumulator): p = p_gas = c + Zc * q.
        let z_eff = zc.max(1e6);
        let q = p_gas.sub(c).div(z_eff);
        let next_v = self
            .gas_volume
            .add(q.mul(context.time_step()))
            .clamp(self.total_volume.mul(0.05), self.total_volume);
        let actual_q = if context.time_step() > 0.0 {
            next_v.sub(self.gas_volume).div(context.time_step())
        } else {
            0.0
        };
        self.gas_volume = next_v;
        let new_p_gas = self.gas_pressure();
        let p_port = c.add(zc.mul(actual_q)).max(0.0);

        let node = ports.hydraulic_mut(hydraulic)?;
        node.flow = actual_q;
        node.pressure = p_port;

        ports.set_signal_scalar(gp, new_p_gas)?;
        ports.set_signal_scalar(gv, self.gas_volume)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::accumulator` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let total_volume = extract_number(parameters, "p_volume")?;
    let gamma = extract_number(parameters, "p_polytropic_exponent")?;
    let precharge = extract_number(parameters, "p_precharge_pressure")?;
    let hydraulic = ports.port("hydraulic")?;
    let gas_pressure_port = ports.port("gas_pressure")?;
    let gas_volume_port = ports.port("gas_volume")?;
    Ok(SimulationComponent::from_q(HydraulicAccumulator {
        total_volume,
        gamma,
        precharge,
        gas_volume: total_volume,
        hydraulic,
        gas_pressure_port,
        gas_volume_port,
    }))
}
