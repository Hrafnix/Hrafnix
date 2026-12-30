//! Simulation implementation for `electric::node_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads both voltage (`V`) and current (`A`) from a passive `PowerRead` electric node.
#[derive(Debug)]
struct ElectricNodeSensor {
    /// Bound `electric` read port handle.
    electric: PortHandle,
    /// Bound `voltage` output port handle.
    voltage: PortHandle,
    /// Bound `current` output port handle.
    current: PortHandle,
}

impl SignalComponent for ElectricNodeSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let electric = self.electric;
        let voltage = self.voltage;
        let current = self.current;
        let (u, i) = {
            let node = ports.electric(electric)?;
            (node.voltage, node.current)
        };
        ports.set_signal_scalar(voltage, u)?;
        ports.set_signal_scalar(current, i)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let electric = self.electric;
        let voltage = self.voltage;
        let current = self.current;
        let (u, i) = {
            let node = ports.electric(electric)?;
            (node.voltage, node.current)
        };
        ports.set_signal_scalar(voltage, u)?;
        ports.set_signal_scalar(current, i)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::node_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let electric = ports.port("electric")?;
    let voltage = ports.port("voltage")?;
    let current = ports.port("current")?;
    Ok(SimulationComponent::from_signal(ElectricNodeSensor {
        electric,
        voltage,
        current,
    }))
}
