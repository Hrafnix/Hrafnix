//! Simulation implementation for `signal::triple_route` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, ensure_finite,
};

/// Routes `in1`, `in2`, or `in3` based on `route` relative to `limit_12` and `limit_23`.
#[derive(Debug)]
struct TripleRoute {
    /// Threshold between `in1` and `in2`.
    limit_12: f64,
    /// Threshold between `in2` and `in3`.
    limit_23: f64,
    /// Bound `in1` port handle.
    in1: PortHandle,
    /// Bound `in2` port handle.
    in2: PortHandle,
    /// Bound `in3` port handle.
    in3: PortHandle,
    /// Bound `route` port handle.
    route: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl TripleRoute {
    /// Selects `in1`..`in3` after verifying finite control and threshold values.
    fn eval(&self, ports: &PortData<'_>) -> Result<f64, MessageCollector> {
        let sel = ports.signal_scalar(self.route)?;
        ensure_finite(&[
            ("route", sel),
            ("p_limit_12", self.limit_12),
            ("p_limit_23", self.limit_23),
        ])?;
        if sel < self.limit_12 {
            Ok(ports.signal_scalar(self.in1)?)
        } else if sel < self.limit_23 {
            Ok(ports.signal_scalar(self.in2)?)
        } else {
            Ok(ports.signal_scalar(self.in3)?)
        }
    }
}

impl SignalComponent for TripleRoute {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let output = self.output;
        let value = self.eval(ports)?;
        ports.set_finite_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let output = self.output;
        let value = self.eval(ports)?;
        ports.set_finite_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::triple_route` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let limit_12 = extract_number(parameters, "p_limit_12")?;
    let limit_23 = extract_number(parameters, "p_limit_23")?;
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let in3 = ports.port("in3")?;
    let route = ports.port("route")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(TripleRoute {
        limit_12,
        limit_23,
        in1,
        in2,
        in3,
        route,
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
    fn rejects_non_finite_route_or_limits() {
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
        let in3 = bindings.push_single_port(SinglePortBinding::new(
            port_key!("in3").into(),
            NodeId::new(2),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let route = bindings.push_single_port(SinglePortBinding::new(
            port_key!("route").into(),
            NodeId::new(3),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(4),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut component = TripleRoute {
            limit_12: 0.3,
            limit_23: 0.7,
            in1,
            in2,
            in3,
            route,
            output,
        };
        let mut nodes = [
            NodeData::SignalScalar(1.0),
            NodeData::SignalScalar(2.0),
            NodeData::SignalScalar(3.0),
            NodeData::SignalScalar(f64::NAN),
            NodeData::SignalScalar(0.0),
        ];
        let ctx = SimulationContext::new(0.0, 0.01, 0.0, 1.0);
        let mut ports = PortData::new(&bindings, &mut nodes);
        let err = component.initialize(&ctx, &mut ports).unwrap_err();
        assert_eq!(
            err.first().unwrap().translate_data().message_key(),
            "simulation_non_finite"
        );
    }
}
