//! Simulation implementation for `signal::sign` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, SignalComponent, SimulationComponent, SimulationContext,
};

/// Outputs the sign (`-1.0`, `0.0`, or `1.0`) of a scalar input signal.
#[derive(Debug)]
struct Sign {
    /// Bound `input` port handle.
    input: Option<PortHandle>,
    /// Bound `output` port handle.
    output: Option<PortHandle>,
}

impl Sign {
    /// Evaluates the scalar operation.
    fn eval(x: f64) -> f64 {
        if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }
    }
}

impl SignalComponent for Sign {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = ports.port("input")?;
        let output = ports.port("output")?;
        self.input = Some(input);
        self.output = Some(output);
        let value = Self::eval(ports.signal_scalar(input)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = match self.input {
            Some(handle) => handle,
            None => ports.port("input")?,
        };
        let output = match self.output {
            Some(handle) => handle,
            None => ports.port("output")?,
        };
        let value = Self::eval(ports.signal_scalar(input)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sign` v1.
#[allow(clippy::unnecessary_wraps)]
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    Ok(SimulationComponent::from_signal(Sign {
        input: None,
        output: None,
    }))
}
