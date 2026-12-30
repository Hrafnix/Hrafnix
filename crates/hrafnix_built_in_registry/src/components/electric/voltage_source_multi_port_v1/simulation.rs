//! TLM C-type simulation implementation for `electric::voltage_source_multi_port` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, MultiPortHandle, PortData, SimulationComponent,
    SimulationContext,
};

/// Multi-port constant DC voltage source (`c = p_voltage`, `Zc = 0` on every subport).
#[derive(Debug)]
struct VoltageSourceMultiPort {
    /// Source voltage (`V`).
    voltage: f64,
    /// Bound `electric` multiport handle.
    port: Option<MultiPortHandle>,
}

impl CComponent for VoltageSourceMultiPort {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        if let Some(handle) = self.port {
            let count = ports.multi_port_len(handle)?;
            for i in 0..count {
                let node = ports.electric_subport_mut(handle, i)?;
                node.voltage = self.voltage;
                node.wave_variable = self.voltage;
                node.char_impedance = 0.0;
            }
        }
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        if let Some(handle) = self.port {
            let count = ports.multi_port_len(handle)?;
            for i in 0..count {
                let node = ports.electric_subport_mut(handle, i)?;
                node.wave_variable = self.voltage;
                node.char_impedance = 0.0;
            }
        }
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::voltage_source_multi_port` v1.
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
    let port = ports.multi_port("electric").ok();
    Ok(SimulationComponent::from_c(VoltageSourceMultiPort {
        voltage,
        port,
    }))
}
