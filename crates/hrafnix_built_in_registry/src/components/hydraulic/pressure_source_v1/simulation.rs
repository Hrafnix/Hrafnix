//! TLM C-type simulation implementation for `hydraulic::pressure_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};

/// Constant hydraulic pressure source (`c = p_source`, `Zc = 0`).
#[derive(Debug)]
struct HydraulicPressureSource {
    /// Source pressure (`Pa`).
    pressure: f64,
    /// Bound `hydraulic` port handle.
    port: PortHandle,
}

impl CComponent for HydraulicPressureSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.hydraulic_mut(handle)?;
        node.pressure = self.pressure;
        node.wave_variable = self.pressure;
        node.char_impedance = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.hydraulic_mut(handle)?;
        node.wave_variable = self.pressure;
        node.char_impedance = 0.0;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::pressure_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_pressure` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let pressure = extract_number(parameters, "p_pressure")?;
    let port = ports.port("hydraulic")?;
    Ok(SimulationComponent::from_c(HydraulicPressureSource {
        pressure,
        port,
    }))
}
