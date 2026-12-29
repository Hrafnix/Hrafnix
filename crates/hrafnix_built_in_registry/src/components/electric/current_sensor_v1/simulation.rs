//! Simulation implementation for `electric::current_sensor` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reads current (`A`) from a passive `PowerRead` electric node onto a scalar signal output.
#[derive(Debug)]
struct ElectricCurrentSensor {
    /// Bound `electric` read port handle.
    electric: PortHandle,
    /// Bound `output` scalar signal port handle.
    output: PortHandle,
}

impl SignalComponent for ElectricCurrentSensor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let electric = self.electric;
        let output = self.output;
        let current = ports.electric(electric)?.current;
        ports.set_signal_scalar(output, current)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let electric = self.electric;
        let output = self.output;
        let current = ports.electric(electric)?.current;
        ports.set_signal_scalar(output, current)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `electric::current_sensor` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let electric = ports.port("electric")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(ElectricCurrentSensor {
        electric,
        output,
    }))
}
