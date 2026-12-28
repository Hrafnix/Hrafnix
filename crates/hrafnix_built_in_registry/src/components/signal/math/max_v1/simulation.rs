//! Simulation implementation for `signal::max` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortHandle, PortData, PortHandle, SignalComponent,
    SimulationComponent, SimulationContext,
};

/// Outputs the maximum of all connected scalar inputs.
#[derive(Debug)]
struct Max {
    /// Optional bound `input` multiport handle (`None` when unconnected).
    input: Option<MultiPortHandle>,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl Max {
    /// Reduces all connected inputs, returning `0.0` when unconnected.
    fn compute(&self, ports: &PortData<'_>) -> Result<f64, MessageCollector> {
        let Some(multi) = self.input else {
            return Ok(0.0);
        };
        let count = ports.multi_port_len(multi)?;
        if count == 0 {
            return Ok(0.0);
        }
        let mut acc = ports.signal_scalar_subport(multi, 0)?;
        for i in 1..count {
            let val = ports.signal_scalar_subport(multi, i)?;
            acc = acc.max(val);
        }
        Ok(acc)
    }
}

impl SignalComponent for Max {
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

/// Constructs a [`SimulationComponent`] for `signal::max` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.multi_port("input").ok();
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Max { input, output }))
}
