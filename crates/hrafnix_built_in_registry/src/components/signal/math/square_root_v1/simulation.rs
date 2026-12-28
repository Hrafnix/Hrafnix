//! Simulation implementation for `signal::square_root` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `sqrt(x)` and a domain-error flag (`1.0` when `x < 0`).
#[derive(Debug)]
struct SquareRoot {
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
    /// Bound `error` port handle.
    error: PortHandle,
}

impl SquareRoot {
    /// Evaluates the domain-checked operation and writes `(output, error)`.
    fn step(
        ports: &mut PortData<'_>,
        input: PortHandle,
        output: PortHandle,
        error: PortHandle,
    ) -> Result<(), MessageCollector> {
        let x = ports.signal_scalar(input)?;
        if let Some(y) = (x >= 0.0).then(|| libm::sqrt(x)) {
            ports.set_signal_scalar(output, y)?;
            ports.set_signal_scalar(error, 0.0)?;
        } else {
            ports.set_signal_scalar(output, 0.0)?;
            ports.set_signal_scalar(error, 1.0)?;
        }
        Ok(())
    }
}

impl SignalComponent for SquareRoot {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let error = self.error;
        Self::step(ports, input, output, error)
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let error = self.error;
        Self::step(ports, input, output, error)
    }
}

/// Constructs a [`SimulationComponent`] for `signal::square_root` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    let error = ports.port("error")?;
    Ok(SimulationComponent::from_signal(SquareRoot {
        input,
        output,
        error,
    }))
}
