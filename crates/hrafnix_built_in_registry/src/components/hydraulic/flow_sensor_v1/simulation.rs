//! Simulation implementation for `hydraulic::flow_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads the volumetric flow (`m^3/s`) from a passive `PowerRead` hydraulic node onto a scalar
/// signal output.
#[derive(Debug)]
struct HydraulicFlowSensor {
    /// Bound `hydraulic` read port handle.
    hydraulic: PortHandle,
    /// Bound `output` scalar signal port handle.
    output: PortHandle,
}

impl SignalComponent for HydraulicFlowSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let output = self.output;
        let flow = ports.hydraulic(hydraulic)?.flow;
        ports.set_signal_scalar(output, flow)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let output = self.output;
        let flow = ports.hydraulic(hydraulic)?.flow;
        ports.set_signal_scalar(output, flow)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::flow_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let hydraulic = ports.port("hydraulic")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(HydraulicFlowSensor {
        hydraulic,
        output,
    }))
}
