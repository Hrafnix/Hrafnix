//! Simulation implementation for `signal::asin` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Outputs `asin(x)` and a domain-error flag (`1.0` when `|x| > 1`).
#[derive(Debug)]
struct Asin {
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
    /// Bound `error` port handle.
    error: PortHandle,
}

impl Asin {
    /// Evaluates the domain-checked operation and writes `(output, error)`.
    fn step(
        ports: &mut PortData<'_>,
        input: PortHandle,
        output: PortHandle,
        error: PortHandle,
    ) -> Result<(), MessageCollector> {
        let x = ports.signal_scalar(input)?;
        if let Some(y) = (-1.0..=1.0).contains(&x).then(|| libm::asin(x)) {
            ports.set_signal_scalar(output, y)?;
            ports.set_signal_scalar(error, 0.0)?;
        } else {
            ports.set_signal_scalar(output, 0.0)?;
            ports.set_signal_scalar(error, 1.0)?;
        }
        Ok(())
    }
}

impl SignalComponent for Asin {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let error = self.error;
        Self::step(ports, input, output, error)
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let error = self.error;
        Self::step(ports, input, output, error)
    }
}

/// Constructs a [`SimulationComponent`] for `signal::asin` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    let error = ports.port("error")?;
    Ok(SimulationComponent::from_signal(Asin {
        input,
        output,
        error,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp, clippy::float_arithmetic)]
    fn domain_boundaries_errors_and_recovery() {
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
        let error = bindings.push_single_port(SinglePortBinding::new(
            port_key!("error").into(),
            NodeId::new(2),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut comp = Asin {
            input,
            output,
            error,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut nodes = [
            NodeData::SignalScalar(-1.5),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            comp.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
            assert_eq!(ports.signal_scalar(error).unwrap(), 1.0);
        }
        for bad in [1.5, f64::NAN] {
            nodes[0] = NodeData::SignalScalar(bad);
            let mut ports = PortData::new(&bindings, &mut nodes);
            comp.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
            assert_eq!(ports.signal_scalar(error).unwrap(), 1.0);
        }
        nodes[0] = NodeData::SignalScalar(1.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            comp.simulate_one_timestep(&context, &mut ports).unwrap();
            assert!(
                (ports.signal_scalar(output).unwrap() - core::f64::consts::FRAC_PI_2).abs() < 1e-12
            );
            assert_eq!(ports.signal_scalar(error).unwrap(), 0.0);
        }
        nodes[0] = NodeData::SignalScalar(-1.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            comp.simulate_one_timestep(&context, &mut ports).unwrap();
            assert!(
                (ports.signal_scalar(output).unwrap() + core::f64::consts::FRAC_PI_2).abs() < 1e-12
            );
            assert_eq!(ports.signal_scalar(error).unwrap(), 0.0);
        }
    }
}
