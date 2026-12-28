//! Simulation implementation for `signal::sr_latch` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reset-dominant SR latch (`set >= 0.5`, `reset >= 0.5`).
#[derive(Debug)]
struct SrLatch {
    /// Latched boolean state.
    state: bool,
    /// Bound `set` port handle.
    set: PortHandle,
    /// Bound `reset` port handle.
    reset: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SrLatch {
    /// Updates latch state from `(set, reset)` and writes `output`.
    fn update_state(&mut self, set: f64, reset: f64) -> f64 {
        if reset >= 0.5 {
            self.state = false;
        } else if set >= 0.5 {
            self.state = true;
        }
        if self.state { 1.0 } else { 0.0 }
    }
}

impl SignalComponent for SrLatch {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let set = self.set;
        let reset = self.reset;
        let output = self.output;
        let value = self.update_state(ports.signal_scalar(set)?, ports.signal_scalar(reset)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let set = self.set;
        let reset = self.reset;
        let output = self.output;
        let value = self.update_state(ports.signal_scalar(set)?, ports.signal_scalar(reset)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sr_latch` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let set = ports.port("set")?;
    let reset = ports.port("reset")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SrLatch {
        state: false,
        set,
        reset,
        output,
    }))
}
