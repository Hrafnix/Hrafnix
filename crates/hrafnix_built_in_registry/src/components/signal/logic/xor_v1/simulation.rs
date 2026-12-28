//! Simulation implementation for `signal::xor` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, SignalComponent, SimulationComponent, SimulationContext,
};

/// Outputs `1.0` when exactly one input is at or above `threshold`, else `0.0`.
#[derive(Debug)]
struct LogicXor {
    /// Logical high threshold.
    threshold: f64,
    /// Bound `in1` port handle.
    in1: Option<PortHandle>,
    /// Bound `in2` port handle.
    in2: Option<PortHandle>,
    /// Bound `output` port handle.
    output: Option<PortHandle>,
}

impl LogicXor {
    /// Evaluates the logic gate output.
    fn eval(&self, a: f64, b: f64) -> f64 {
        if (a >= self.threshold) ^ (b >= self.threshold) { 1.0 } else { 0.0 }
    }
}

impl SignalComponent for LogicXor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = ports.port("in1")?;
        let in2 = ports.port("in2")?;
        let output = ports.port("output")?;
        self.in1 = Some(in1);
        self.in2 = Some(in2);
        self.output = Some(output);
        let value = self.eval(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = match self.in1 {
            Some(handle) => handle,
            None => ports.port("in1")?,
        };
        let in2 = match self.in2 {
            Some(handle) => handle,
            None => ports.port("in2")?,
        };
        let output = match self.output {
            Some(handle) => handle,
            None => ports.port("output")?,
        };
        let value = self.eval(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::xor` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_threshold` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let threshold = extract_number(parameters, "p_threshold")?;
    Ok(SimulationComponent::from_signal(LogicXor {
        threshold,
        in1: None,
        in2: None,
        output: None,
    }))
}
