//! Simulation implementation for `signal::divide` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Div;

/// Divides the first scalar input by the second (`in1 / in2`), rejecting division by zero.
#[derive(Debug)]
struct Divide {
    /// Bound `in1` (numerator) port handle.
    in1: PortHandle,
    /// Bound `in2` (denominator) port handle.
    in2: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Divide {
    /// Evaluates `numerator / denominator`, returning a diagnostic error if `denominator == 0.0`.
    fn checked_div(numerator: f64, denominator: f64) -> Result<f64, MessageCollector> {
        if denominator == 0.0 {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_divide_by_zero",
                )
                .build(),
            );
            return Err(errors);
        }
        Ok(numerator.div(denominator))
    }
}

impl SignalComponent for Divide {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let value = Self::checked_div(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?)?;
        ports.set_finite_signal_scalar(output, value)?;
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
        let value = Self::checked_div(ports.signal_scalar(in1)?, ports.signal_scalar(in2)?)?;
        ports.set_finite_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::divide` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Divide {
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
    #[allow(clippy::unwrap_used)]
    fn initialize_rejects_division_by_zero() {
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
        let mut divide = Divide { in1, in2, output };
        let mut nodes = [
            NodeData::SignalScalar(4.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut ports = PortData::new(&bindings, &mut nodes);

        let errors = divide.initialize(&context, &mut ports).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "simulation_divide_by_zero"
        );
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn step_computes_quotient_and_rejects_negative_zero() {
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
        let mut divide = Divide { in1, in2, output };
        let mut nodes = [
            NodeData::SignalScalar(6.0),
            NodeData::SignalScalar(2.0),
            NodeData::SignalScalar(0.0),
        ];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            divide.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 3.0);
        }
        nodes[1] = NodeData::SignalScalar(-0.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            let errors = divide
                .simulate_one_timestep(&context, &mut ports)
                .unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(
                errors.first().unwrap().translate_data().message_key(),
                "simulation_divide_by_zero"
            );
        }
    }
}
