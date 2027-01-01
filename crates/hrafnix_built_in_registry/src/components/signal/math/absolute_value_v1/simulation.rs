//! Simulation implementation for `signal::absolute_value` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs the absolute value of a scalar input signal.
#[derive(Debug)]
struct AbsoluteValue {
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl AbsoluteValue {
    /// Evaluates the scalar operation.
    const fn eval(x: f64) -> f64 {
        x.abs()
    }
}

impl SignalComponent for AbsoluteValue {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = Self::eval(ports.signal_scalar(input)?);
        ports.set_finite_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = Self::eval(ports.signal_scalar(input)?);
        ports.set_finite_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::absolute_value` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(AbsoluteValue {
        input,
        output,
    }))
}
