//! Simulation implementation for `signal::sign` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs the sign (`-1.0`, `0.0`, or `1.0`) of a scalar input signal.
#[derive(Debug)]
struct Sign {
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Sign {
    /// Evaluates the scalar operation, propagating `NaN`.
    fn eval(x: f64) -> f64 {
        if x.is_nan() {
            f64::NAN
        } else if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            0.0
        }
    }
}

impl SignalComponent for Sign {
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

/// Constructs a [`SimulationComponent`] for `signal::sign` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Sign { input, output }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::float_cmp)]
    fn eval_handles_positive_negative_zero_and_nan() {
        assert_eq!(Sign::eval(2.5), 1.0);
        assert_eq!(Sign::eval(-2.5), -1.0);
        assert_eq!(Sign::eval(0.0), 0.0);
        assert_eq!(Sign::eval(-0.0), 0.0);
        assert!(Sign::eval(f64::NAN).is_nan());
    }
}
