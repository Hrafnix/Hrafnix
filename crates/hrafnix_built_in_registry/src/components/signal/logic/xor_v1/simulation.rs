//! Simulation implementation for `signal::xor` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `logical_high` when exactly one input is strictly above `threshold`, else `logical_low`.
#[derive(Debug)]
struct LogicXor {
    /// Logical high threshold.
    threshold: f64,
    /// Output value representing logical true.
    logical_high: f64,
    /// Output value representing logical false.
    logical_low: f64,
    /// Bound `in1` port handle.
    in1: PortHandle,
    /// Bound `in2` port handle.
    in2: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl LogicXor {
    /// Evaluates the logic gate output.
    fn eval(&self, a: f64, b: f64) -> f64 {
        if (a > self.threshold) ^ (b > self.threshold) {
            self.logical_high
        } else {
            self.logical_low
        }
    }
}

impl SignalComponent for LogicXor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let value = self.eval(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?);
        ports.set_signal_scalar(output, value)?;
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
        let value = self.eval(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::xor` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let threshold = extract_number(parameters, "p_threshold")?;
    let logical_high = extract_number(parameters, "p_logical_high")?;
    let logical_low = extract_number(parameters, "p_logical_low")?;
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(LogicXor {
        threshold,
        logical_high,
        logical_low,
        in1,
        in2,
        output,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::float_cmp)]
    fn threshold_equality_is_false() {
        let mut bindings = ComponentPortBindings::new();
        let in1 = bindings.push_single_port(SinglePortBinding::new(
            port_key!("in1").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let in2 = bindings.push_single_port(SinglePortBinding::new(
            port_key!("in2").into(),
            NodeId::new(1),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(2),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let gate = LogicXor {
            threshold: 0.5,
            logical_high: 5.0,
            logical_low: -1.0,
            in1,
            in2,
            output,
        };
        assert_eq!(gate.eval(0.5, 0.0), -1.0);
        assert_eq!(gate.eval(0.5, 1.0), 5.0);
        assert_eq!(gate.eval(0.51, 1.0), -1.0);
    }
}
