//! Simulation implementation for `signal::dual_route` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, ensure_finite,
};

/// Routes `in1` when `route < limit`, otherwise `in2`.
#[derive(Debug)]
struct DualRoute {
    /// Switching threshold.
    limit: f64,
    /// Bound `in1` port handle.
    in1: PortHandle,
    /// Bound `in2` port handle.
    in2: PortHandle,
    /// Bound `route` port handle.
    route: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl DualRoute {
    /// Selects `in1` or `in2` after verifying finite control and threshold values.
    fn eval(&self, ports: &PortData<'_>) -> Result<f64, MessageCollector> {
        let sel = ports.signal_scalar(self.route)?;
        ensure_finite(&[("route", sel), ("p_limit", self.limit)])?;
        if sel < self.limit {
            Ok(ports.signal_scalar(self.in1)?)
        } else {
            Ok(ports.signal_scalar(self.in2)?)
        }
    }
}

impl SignalComponent for DualRoute {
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

/// Constructs a [`SimulationComponent`] for `signal::dual_route` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_limit` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let limit = extract_number(parameters, "p_limit")?;
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let route = ports.port("route")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(DualRoute {
        limit,
        in1,
        in2,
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
    fn rejects_non_finite_route_or_limit() {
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
        let route = bindings.push_single_port(SinglePortBinding::new(
            port_key!("route").into(),
            NodeId::new(2),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(3),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut component = DualRoute {
            limit: 0.5,
            in1,
            in2,
            route,
            output,
        };
        let mut nodes = [
            NodeData::SignalScalar(1.0),
            NodeData::SignalScalar(2.0),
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
