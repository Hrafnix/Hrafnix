//! Simulation implementation for `signal::quad_route` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Routes `in1`..`in4` based on `route` relative to `limit_12`, `limit_23`, and `limit_34`.
#[derive(Debug)]
struct QuadRoute {
    /// Threshold between `in1` and `in2`.
    limit_12: f64,
    /// Threshold between `in2` and `in3`.
    limit_23: f64,
    /// Threshold between `in3` and `in4`.
    limit_34: f64,
    /// Bound `in1` port handle.
    in1: PortHandle,
    /// Bound `in2` port handle.
    in2: PortHandle,
    /// Bound `in3` port handle.
    in3: PortHandle,
    /// Bound `in4` port handle.
    in4: PortHandle,
    /// Bound `route` port handle.
    route: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for QuadRoute {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let in1 = self.in1;
        let in2 = self.in2;
        let in3 = self.in3;
        let in4 = self.in4;
        let route = self.route;
        let output = self.output;
        let sel = ports.signal_scalar(route)?;
        let value = if sel < self.limit_12 {
            ports.signal_scalar(in1)?
        } else if sel < self.limit_23 {
            ports.signal_scalar(in2)?
        } else if sel < self.limit_34 {
            ports.signal_scalar(in3)?
        } else {
            ports.signal_scalar(in4)?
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
        let in3 = self.in3;
        let in4 = self.in4;
        let route = self.route;
        let output = self.output;
        let sel = ports.signal_scalar(route)?;
        let value = if sel < self.limit_12 {
            ports.signal_scalar(in1)?
        } else if sel < self.limit_23 {
            ports.signal_scalar(in2)?
        } else if sel < self.limit_34 {
            ports.signal_scalar(in3)?
        } else {
            ports.signal_scalar(in4)?
        };
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::quad_route` v1.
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
    let limit_34 = extract_number(parameters, "p_limit_34")?;
    let in1 = ports.port("in1")?;
    let in2 = ports.port("in2")?;
    let in3 = ports.port("in3")?;
    let in4 = ports.port("in4")?;
    let route = ports.port("route")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(QuadRoute {
        limit_12,
        limit_23,
        limit_34,
        in1,
        in2,
        in3,
        in4,
        route,
        output,
    }))
}
