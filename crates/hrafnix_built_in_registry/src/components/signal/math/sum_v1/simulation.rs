//! Simulation implementation for `signal::sum` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, PortHandle, SignalComponent,
    SimulationComponent, SimulationContext,
};
use std::ops::Add;

/// Sums all connected scalar signals on the `input` multiport.
#[derive(Debug)]
struct Sum {
    /// Optional bound `input` multiport handle (`None` when unconnected).
    input: Option<MultiPortHandle>,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Sum {
    /// Sums all connected subports, returning `0.0` when unconnected.
    fn compute(&self, ports: &PortData<'_>) -> Result<f64, MessageCollector> {
        let Some(multi) = self.input else {
            return Ok(0.0);
        };
        let count = ports.multi_port_len(multi)?;
        let mut total = 0.0_f64;
        for i in 0..count {
            total = total.add(ports.signal_scalar_subport(multi, i)?);
        }
        Ok(total)
    }
}

impl SignalComponent for Sum {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let output = self.output;
        let value = self.compute(ports)?;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let output = self.output;
        let value = self.compute(ports)?;
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sum` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.multi_port("input").ok();
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Sum { input, output }))
}
