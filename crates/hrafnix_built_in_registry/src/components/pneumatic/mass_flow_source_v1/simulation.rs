//! TLM Q-type simulation implementation for `pneumatic::mass_flow_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Mul};

/// Constant pneumatic mass-flow source at a configured temperature and specific heat capacity.
#[derive(Debug)]
struct PneumaticMassFlowSource {
    /// Imposed mass flow rate (`kg/s`).
    mass_flow: f64,
    /// Gas temperature (`K`).
    temperature: f64,
    /// Specific heat capacity `c_p` (`J / (kg * K)`).
    cp: f64,
    /// Bound `pneumatic` port handle.
    port: Option<PortHandle>,
}

impl QComponent for PneumaticMassFlowSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = ports.port("pneumatic")?;
        self.port = Some(handle);
        let qdot = self.mass_flow.mul(self.cp).mul(self.temperature);
        let node = ports.pneumatic_mut(handle)?;
        node.mass_flow = self.mass_flow;
        node.energy_flow = qdot;
        node.temperature = self.temperature;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = match self.port {
            Some(handle) => handle,
            None => ports.port("pneumatic")?,
        };
        let qdot = self.mass_flow.mul(self.cp).mul(self.temperature);
        let node = ports.pneumatic_mut(handle)?;
        node.mass_flow = self.mass_flow;
        node.energy_flow = qdot;
        node.pressure = node.wave_variable.add(node.char_impedance.mul(qdot)).max(0.0);
        node.density = node
            .density_wave_variable
            .add(node.density_char_impedance.mul(self.mass_flow))
            .max(1e-6);
        node.temperature = self.temperature;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `pneumatic::mass_flow_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let mass_flow = extract_number(parameters, "p_mass_flow_rate")?;
    let temperature = extract_number(parameters, "p_temperature")?;
    let cp = extract_number(parameters, "p_specific_heat_capacity")?;
    Ok(SimulationComponent::from_q(PneumaticMassFlowSource {
        mass_flow,
        temperature,
        cp,
        port: None,
    }))
}
