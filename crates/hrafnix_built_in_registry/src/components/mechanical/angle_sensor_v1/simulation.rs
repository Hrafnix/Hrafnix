//! Simulation implementation for `mechanical::angle_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads angle (`rad`) from a passive `PowerRead` rotational mechanical node.
#[derive(Debug)]
struct AngleSensor {
    /// Bound `mechanical` read port handle.
    mechanical: PortHandle,
    /// Bound `output` scalar signal port handle.
    output: PortHandle,
}

impl SignalComponent for AngleSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let output = self.output;
        let value = ports.rotational_mechanical(mechanical)?.angle;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let mechanical = self.mechanical;
        let output = self.output;
        let value = ports.rotational_mechanical(mechanical)?.angle;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::angle_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let mechanical = ports.port("mechanical")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(AngleSensor {
        mechanical,
        output,
    }))
}
