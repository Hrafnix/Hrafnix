//! Simulation implementation for `hydraulic::power_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Mul;

/// Measures instantaneous hydraulic power `p * q` (`W`) on a passive hydraulic read port.
#[derive(Debug)]
struct HydraulicPowerSensor {
    /// Bound `hydraulic` read port.
    hydraulic: PortHandle,
    /// Bound `output` scalar port.
    output: PortHandle,
}

impl SignalComponent for HydraulicPowerSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let output = self.output;
        let power = {
            let node = ports.hydraulic(hydraulic)?;
            node.pressure.mul(node.flow)
        };
        ports.set_signal_scalar(output, power)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let hydraulic = self.hydraulic;
        let output = self.output;
        let power = {
            let node = ports.hydraulic(hydraulic)?;
            node.pressure.mul(node.flow)
        };
        ports.set_signal_scalar(output, power)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::power_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let hydraulic = ports.port("hydraulic")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(HydraulicPowerSensor {
        hydraulic,
        output,
    }))
}
