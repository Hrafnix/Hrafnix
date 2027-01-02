//! Simulation implementation for `signal::hysteresis` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Schmitt-trigger hysteresis switching high at `upper_threshold` and low at `lower_threshold`.
#[derive(Debug)]
struct Hysteresis {
    /// Lower switch-off threshold.
    lower: f64,
    /// Upper switch-on threshold.
    upper: f64,
    /// Current latched state.
    high: bool,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Hysteresis {
    /// Updates hysteresis state from `x` and returns `1.0` or `0.0`.
    fn eval(&mut self, x: f64) -> f64 {
        if x >= self.upper {
            self.high = true;
        } else if x <= self.lower {
            self.high = false;
        }
        if self.high { 1.0 } else { 0.0 }
    }
}

impl SignalComponent for Hysteresis {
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

/// Constructs a [`SimulationComponent`] for `signal::hysteresis` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let lower = extract_number(parameters, "p_lower_threshold")?;
    let upper = extract_number(parameters, "p_upper_threshold")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Hysteresis {
        lower,
        upper,
        high: false,
        input,
        output,
    }))
}
