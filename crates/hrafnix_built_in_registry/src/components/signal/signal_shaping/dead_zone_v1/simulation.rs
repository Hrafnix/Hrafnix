//! Simulation implementation for `signal::dead_zone` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Sub;

/// Outputs `0.0` within `[start, end]`, `input - start` below `start`, and `input - end` above `end`.
#[derive(Debug)]
struct DeadZone {
    /// Lower edge of the dead zone.
    start: f64,
    /// Upper edge of the dead zone.
    end: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl DeadZone {
    /// Evaluates the dead zone nonlinearity.
    fn eval(&self, x: f64) -> f64 {
        if x < self.start {
            x.sub(self.start)
        } else if x > self.end {
            x.sub(self.end)
        } else {
            0.0
        }
    }
}

impl SignalComponent for DeadZone {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(input)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(input)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::dead_zone` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let start = extract_number(parameters, "p_dead_zone_start")?;
    let end = extract_number(parameters, "p_dead_zone_end")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(DeadZone {
        start,
        end,
        input,
        output,
    }))
}
