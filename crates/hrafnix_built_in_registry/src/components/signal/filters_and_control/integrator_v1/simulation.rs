//! Simulation implementation for `signal::integrator` v1 (trapezoidal / bilinear rule).

use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul};

/// Integrates a scalar input signal over time using the trapezoidal (Tustin) rule.
#[derive(Debug)]
struct SignalIntegrator {
    /// Current integrated value.
    value: f64,
    /// Previous input sample.
    prev_input: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for SignalIntegrator {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        self.prev_input = ports.signal_scalar(input)?;
        self.value = 0.0;
        ports.set_signal_scalar(output, self.value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let u = ports.signal_scalar(input)?;
        self.value = self
            .value
            .add(0.5_f64.mul(context.time_step()).mul(u.add(self.prev_input)));
        self.prev_input = u;
        ports.set_signal_scalar(output, self.value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::integrator` v1.
pub(crate) fn create_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SignalIntegrator {
        value: 0.0,
        prev_input: 0.0,
        input,
        output,
    }))
}
