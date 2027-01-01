//! Simulation implementation for `signal::atan2` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `atan2(in1, in2)`.
#[derive(Debug)]
struct Atan2 {
    /// Bound `in1` port handle.
    in1: PortHandle,
    /// Bound `in2` port handle.
    in2: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for Atan2 {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let a = ports.signal_scalar(in1)?;
        let b = ports.signal_scalar(in2)?;
        ports.set_finite_signal_scalar(output, libm::atan2(a, b))?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let a = ports.signal_scalar(in1)?;
        let b = ports.signal_scalar(in2)?;
        ports.set_finite_signal_scalar(output, libm::atan2(a, b))?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::atan2` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Atan2 { in1, in2, output }))
}
