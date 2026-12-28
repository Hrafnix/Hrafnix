//! TLM C-type simulation implementation for `pneumatic::volume` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Two-port compressible ideal-gas pneumatic volume with thermal heat exchange and TLM damping.
#[derive(Debug)]
struct PneumaticVolume {
    /// Chamber volume `V` (`m^3`).
    volume: f64,
    /// Specific gas constant `R` (`J / (kg * K)`).
    gas_constant: f64,
    /// Constant-volume heat capacity `c_v = c_p - R` (`J / (kg * K)`).
    cv: f64,
    /// Thermal conductance to ambient (`W / K`).
    heat_conductance: f64,
    /// Ambient temperature (`K`).
    outside_temperature: f64,
    /// TLM numerical damping factor `alpha` in `[0, 1)`.
    alpha: f64,
    /// Minimum pressure clamp (`Pa`).
    min_pressure: f64,
    /// Bound port `a`.
    port_a: Option<PortHandle>,
    /// Bound port `b`.
    port_b: Option<PortHandle>,
    /// Bound `mass` signal output port.
    mass_port: Option<PortHandle>,
}

impl PneumaticVolume {
    /// Computes `(Zc_p, Zc_rho)` for the current `time_step`.
    fn impedances(&self, time_step: f64) -> (f64, f64) {
        let one_minus_alpha = 1.0_f64.sub(self.alpha);
        let zc_rho = time_step.div(self.volume.mul(one_minus_alpha));
        let zc_p = self
            .gas_constant
            .mul(time_step)
            .div(self.cv.mul(self.volume).mul(one_minus_alpha));
        (zc_p, zc_rho)
    }
}

impl CComponent for PneumaticVolume {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = ports.port("a")?;
        let port_b = ports.port("b")?;
        let mass_port = ports.port("mass")?;
        self.port_a = Some(port_a);
        self.port_b = Some(port_b);
        self.mass_port = Some(mass_port);

        let (zc_p, zc_rho) = self.impedances(context.time_step());
        let (p_a, rho_a) = {
            let a = ports.pneumatic(port_a)?;
            (a.pressure.max(self.min_pressure), a.density.max(1e-6))
        };
        let (p_b, rho_b) = {
            let b = ports.pneumatic(port_b)?;
            (b.pressure.max(self.min_pressure), b.density.max(1e-6))
        };

        let a = ports.pneumatic_mut(port_a)?;
        a.wave_variable = p_b;
        a.char_impedance = zc_p;
        a.density_wave_variable = rho_b;
        a.density_char_impedance = zc_rho;

        let b = ports.pneumatic_mut(port_b)?;
        b.wave_variable = p_a;
        b.char_impedance = zc_p;
        b.density_wave_variable = rho_a;
        b.density_char_impedance = zc_rho;

        let mean_rho = 0.5_f64.mul(rho_a.add(rho_b));
        ports.set_signal_scalar(mass_port, mean_rho.mul(self.volume))?;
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
        let mass_port = match self.mass_port {
            Some(handle) => handle,
            None => ports.port("mass")?,
        };

        let (zc_p, zc_rho) = self.impedances(context.time_step());
        let (left_energy_flow, left_mass_flow, left_cp, left_crho, left_t) = {
            let a = ports.pneumatic(port_a)?;
            (
                a.energy_flow,
                a.mass_flow,
                a.wave_variable,
                a.density_wave_variable,
                a.temperature,
            )
        };
        let (right_energy_flow, right_mass_flow, right_cp, right_crho, right_t) = {
            let b = ports.pneumatic(port_b)?;
            (
                b.energy_flow,
                b.mass_flow,
                b.wave_variable,
                b.density_wave_variable,
                b.temperature,
            )
        };

        let mean_t = 0.5_f64.mul(left_t.add(right_t));
        let q_ambient = self.heat_conductance.mul(self.outside_temperature.sub(mean_t));
        let one_minus_alpha = 1.0_f64.sub(self.alpha);

        let left_cp_raw = right_cp
            .add(2.0_f64.mul(zc_p).mul(right_energy_flow.add(0.5_f64.mul(q_ambient))));
        let right_cp_raw = left_cp
            .add(2.0_f64.mul(zc_p).mul(left_energy_flow.add(0.5_f64.mul(q_ambient))));
        let new_left_cp = self
            .alpha
            .mul(left_cp)
            .add(one_minus_alpha.mul(left_cp_raw))
            .max(self.min_pressure);
        let new_right_cp = self
            .alpha
            .mul(right_cp)
            .add(one_minus_alpha.mul(right_cp_raw))
            .max(self.min_pressure);

        let left_crho_raw = right_crho.add(2.0_f64.mul(zc_rho).mul(right_mass_flow));
        let right_crho_raw = left_crho.add(2.0_f64.mul(zc_rho).mul(left_mass_flow));
        let new_left_crho = self
            .alpha
            .mul(left_crho)
            .add(one_minus_alpha.mul(left_crho_raw))
            .max(1e-6);
        let new_right_crho = self
            .alpha
            .mul(right_crho)
            .add(one_minus_alpha.mul(right_crho_raw))
            .max(1e-6);

        let new_left_t = new_left_cp.div(self.gas_constant.mul(new_left_crho)).max(1.0);
        let new_right_t = new_right_cp
            .div(self.gas_constant.mul(new_right_crho))
            .max(1.0);

        let a = ports.pneumatic_mut(port_a)?;
        a.wave_variable = new_left_cp;
        a.char_impedance = zc_p;
        a.density_wave_variable = new_left_crho;
        a.density_char_impedance = zc_rho;
        a.temperature = new_left_t;

        let b = ports.pneumatic_mut(port_b)?;
        b.wave_variable = new_right_cp;
        b.char_impedance = zc_p;
        b.density_wave_variable = new_right_crho;
        b.density_char_impedance = zc_rho;
        b.temperature = new_right_t;

        let gas_mass = 0.5_f64.mul(new_left_crho.add(new_right_crho)).mul(self.volume);
        ports.set_signal_scalar(mass_port, gas_mass)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `pneumatic::volume` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let volume = extract_number(parameters, "p_volume")?;
    let gas_constant = extract_number(parameters, "p_gas_constant")?;
    let cp = extract_number(parameters, "p_specific_heat_capacity")?;
    let heat_conductance = extract_number(parameters, "p_heat_conductance")?;
    let outside_temperature = extract_number(parameters, "p_outside_temperature")?;
    let alpha = extract_number(parameters, "p_numerical_damping")?;
    let min_pressure = extract_number(parameters, "p_minimum_pressure")?;
    let cv = cp.sub(gas_constant).max(1.0);
    Ok(SimulationComponent::from_c(PneumaticVolume {
        volume,
        gas_constant,
        cv,
        heat_conductance,
        outside_temperature,
        alpha,
        min_pressure,
        port_a: None,
        port_b: None,
        mass_port: None,
    }))
}
