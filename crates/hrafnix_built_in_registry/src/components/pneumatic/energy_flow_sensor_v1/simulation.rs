//! Simulation implementation for `pneumatic::energy_flow_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads energy flow (`J/s`) from a passive `PowerRead` pneumatic node.
#[derive(Debug)]
struct PneumaticEnergyFlowSensor {
    /// Bound `pneumatic` read port handle.
    pneumatic: PortHandle,
    /// Bound `output` scalar signal port handle.
    output: PortHandle,
}

impl SignalComponent for PneumaticEnergyFlowSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let pneumatic = self.pneumatic;
        let output = self.output;
        let value = ports.pneumatic(pneumatic)?.energy_flow;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let pneumatic = self.pneumatic;
        let output = self.output;
        let value = ports.pneumatic(pneumatic)?.energy_flow;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `pneumatic::energy_flow_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let pneumatic = ports.port("pneumatic")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(
        PneumaticEnergyFlowSensor { pneumatic, output },
    ))
}
