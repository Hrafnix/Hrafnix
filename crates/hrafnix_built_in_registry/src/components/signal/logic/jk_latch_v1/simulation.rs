//! Simulation implementation for `signal::jk_latch` v1.

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// JK latch (`j >= 0.5`, `k >= 0.5`) with `output` and `inverted_output`.
#[derive(Debug)]
struct JkLatch {
    /// Latched boolean state.
    state: bool,
    /// Bound `j` port handle.
    j: PortHandle,
    /// Bound `k` port handle.
    k: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
    /// Bound `inverted_output` port handle.
    inverted_output: PortHandle,
}

impl JkLatch {
    /// Updates latch state from `(j, k)` and returns `(output, inverted_output)`.
    fn update_state(&mut self, j: f64, k: f64) -> (f64, f64) {
        match (j >= 0.5, k >= 0.5) {
            (true, true) => self.state = !self.state,
            (true, false) => self.state = true,
            (false, true) => self.state = false,
            (false, false) => {}
        }
        if self.state { (1.0, 0.0) } else { (0.0, 1.0) }
    }
}

impl SignalComponent for JkLatch {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let j = self.j;
        let k = self.k;
        let output = self.output;
        let inverted_output = self.inverted_output;
        let (out_val, inv_val) =
            self.update_state(ports.signal_scalar(j)?, ports.signal_scalar(k)?);
        ports.set_signal_scalar(output, out_val)?;
        ports.set_signal_scalar(inverted_output, inv_val)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let j = self.j;
        let k = self.k;
        let output = self.output;
        let inverted_output = self.inverted_output;
        let (out_val, inv_val) =
            self.update_state(ports.signal_scalar(j)?, ports.signal_scalar(k)?);
        ports.set_signal_scalar(output, out_val)?;
        ports.set_signal_scalar(inverted_output, inv_val)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::jk_latch` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let j = ports.port("j")?;
    let k = ports.port("k")?;
    let output = ports.port("output")?;
    let inverted_output = ports.port("inverted_output")?;
    Ok(SimulationComponent::from_signal(JkLatch {
        state: false,
        j,
        k,
        output,
        inverted_output,
    }))
}
