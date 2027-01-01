//! Simulation implementation for `signal::power` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `in1^in2`.
#[derive(Debug)]
struct Power {
    /// Bound `in1` port handle.
    in1: PortHandle,
    /// Bound `in2` port handle.
    in2: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for Power {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let output = self.output;
        let a = ports.signal_scalar(in1)?;
        let b = ports.signal_scalar(in2)?;
        ports.set_finite_signal_scalar(output, libm::pow(a, b))?;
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
        let a = ports.signal_scalar(in1)?;
        let b = ports.signal_scalar(in2)?;
        ports.set_finite_signal_scalar(output, libm::pow(a, b))?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::power` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Power { in1, in2, output }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used)]
    fn rejects_non_finite_power_outputs() {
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
        let mut comp = Power { in1, in2, output };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        for (base, exp, expected_val) in [(-1.0, 0.5, "NaN"), (0.0, -1.0, "inf")] {
            let mut nodes = [
                NodeData::SignalScalar(base),
                NodeData::SignalScalar(exp),
                NodeData::SignalScalar(0.0),
            ];
            let mut ports = PortData::new(&bindings, &mut nodes);
            let errors = comp
                .simulate_one_timestep(&context, &mut ports)
                .unwrap_err();
            assert_eq!(errors.len(), 1);
            let data = errors.first().unwrap().translate_data();
            assert_eq!(data.message_key(), "simulation_non_finite");
            assert_eq!(
                data.message_params()
                    .get("name")
                    .map(hrafnix_shareable_string::ShareableString::as_str),
                Some("output")
            );
            assert_eq!(
                data.message_params()
                    .get("value")
                    .map(hrafnix_shareable_string::ShareableString::as_str),
                Some(expected_val)
            );
        }
    }
}
