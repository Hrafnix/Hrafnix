//! TLM C-type simulation implementation for `electric::voltage_source` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};

/// Constant DC voltage source (`c = p_voltage`, `Zc = 0`).
#[derive(Debug)]
struct ElectricVoltageSource {
    /// Source voltage (`V`).
    voltage: f64,
    /// Bound `electric` port handle.
    port: PortHandle,
}

impl CComponent for ElectricVoltageSource {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.electric_mut(handle)?;
        node.voltage = self.voltage;
        node.wave_variable = self.voltage;
        node.char_impedance = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let handle = self.port;
        let node = ports.electric_mut(handle)?;
        node.wave_variable = self.voltage;
        node.char_impedance = 0.0;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::voltage_source` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_voltage` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let voltage = extract_number(parameters, "p_voltage")?;
    let port = ports.port("electric")?;
    Ok(SimulationComponent::from_c(ElectricVoltageSource {
        voltage,
        port,
    }))
}
