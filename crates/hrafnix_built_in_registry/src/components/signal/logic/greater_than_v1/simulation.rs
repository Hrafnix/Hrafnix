//! Simulation implementation for `signal::greater_than` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `logical_high` when `in1 > in2`, else `logical_low`.
#[derive(Debug)]
struct GreaterThan {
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

impl SignalComponent for GreaterThan {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let value = if ports.signal_scalar(in1)? > ports.signal_scalar(in2)? {
            self.logical_high
        } else {
            self.logical_low
        };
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
        let value = if ports.signal_scalar(in1)? > ports.signal_scalar(in2)? {
            self.logical_high
        } else {
            self.logical_low
        };
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::greater_than` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let logical_high = extract_number(parameters, "p_logical_high")?;
    let logical_low = extract_number(parameters, "p_logical_low")?;
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(GreaterThan {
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
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn outputs_configured_logical_levels() {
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
        let mut comp = GreaterThan {
            logical_high: 5.0,
            logical_low: -1.0,
            in1,
            in2,
            output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut nodes = [
            NodeData::SignalScalar(2.0),
            NodeData::SignalScalar(2.0),
            NodeData::SignalScalar(0.0),
        ];

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            comp.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), -1.0);
        }
        nodes[0] = NodeData::SignalScalar(2.1);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            comp.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 5.0);
        }
    }
}
