//! TLM C-type simulation implementation for `pneumatic::pt_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Div, Mul};

/// Specific gas constant for dry air (`J / (kg * K)`).
const R_AIR: f64 = 287.058;

/// Constant pressure and temperature pneumatic source (`Zc = 0`, `Zc_rho = 0`).
#[derive(Debug)]
struct PneumaticPtSource {
    /// Imposed gas pressure (`Pa`).
    pressure: f64,
    /// Imposed gas temperature (`K`).
    temperature: f64,
    /// Ideal-gas density (`kg/m^3`).
    density: f64,
    /// Bound `pneumatic` port handle.
    port: PortHandle,
}

impl CComponent for PneumaticPtSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.pneumatic_mut(handle)?;
        node.pressure = self.pressure;
        node.wave_variable = self.pressure;
        node.char_impedance = 0.0;
        node.temperature = self.temperature;
        node.density = self.density;
        node.density_wave_variable = self.density;
        node.density_char_impedance = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.pneumatic_mut(handle)?;
        node.wave_variable = self.pressure;
        node.char_impedance = 0.0;
        node.temperature = self.temperature;
        node.density_wave_variable = self.density;
        node.density_char_impedance = 0.0;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `pneumatic::pt_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let pressure = extract_number(parameters, "p_pressure")?;
    let temperature = extract_number(parameters, "p_temperature")?;
    let density = pressure.div(R_AIR.mul(temperature.max(1.0)));
    let port = ports.port("pneumatic")?;
    Ok(SimulationComponent::from_c(PneumaticPtSource {
        pressure,
        temperature,
        density,
        port,
    }))
}
