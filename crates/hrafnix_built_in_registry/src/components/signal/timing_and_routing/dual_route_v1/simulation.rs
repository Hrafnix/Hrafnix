//! Simulation implementation for `signal::dual_route` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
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

impl SignalComponent for DualRoute {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let route = self.route;
        let output = self.output;
        let value = if ports.signal_scalar(route)? < self.limit {
            ports.signal_scalar(in1)?
        } else {
            ports.signal_scalar(in2)?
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
        let route = self.route;
        let output = self.output;
        let value = if ports.signal_scalar(route)? < self.limit {
            ports.signal_scalar(in1)?
        } else {
            ports.signal_scalar(in2)?
        };
        ports.set_signal_scalar(output, value)?;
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
