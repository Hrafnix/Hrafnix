//! Simulation implementation for `signal::not` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `logical_low` when `input > threshold`, else `logical_high`.
#[derive(Debug)]
struct LogicNot {
    /// Logical high threshold.
    threshold: f64,
    /// Output value representing logical true.
    logical_high: f64,
    /// Output value representing logical false.
    logical_low: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for LogicNot {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let value = if ports.signal_scalar(input)? > self.threshold {
            self.logical_low
        } else {
            self.logical_high
        };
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
        let value = if ports.signal_scalar(input)? > self.threshold {
            self.logical_low
        } else {
            self.logical_high
        };
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::not` v1.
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
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(LogicNot {
        threshold,
        logical_high,
        logical_low,
        input,
        output,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn threshold_equality_is_false_so_not_outputs_high() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(1),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut gate = LogicNot {
            threshold: 0.5,
            logical_high: 5.0,
            logical_low: -1.0,
            input,
            output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut nodes = [NodeData::SignalScalar(0.5), NodeData::SignalScalar(0.0)];

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            gate.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 5.0);
        }
        nodes[0] = NodeData::SignalScalar(0.51);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            gate.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), -1.0);
        }
    }
}
