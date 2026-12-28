//! Simulation implementation for `signal::time_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Div;

/// Fixed-step ring-buffer time delay (`p_delay_time` seconds).
#[derive(Debug)]
struct TimeDelay {
    /// Configured delay time (`s`).
    delay_time: f64,
    /// Ring buffer of delayed samples.
    buffer: Vec<f64>,
    /// Index of the oldest sample in `buffer`.
    cursor: usize,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for TimeDelay {
    #[allow(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        let initial = ports.signal_scalar(input)?;
        let steps = if self.delay_time <= 0.0 || context.time_step() <= 0.0 {
            0
        } else {
            self.delay_time.div(context.time_step()).round().max(0.0) as usize
        };
        self.buffer = vec![initial; steps];
        self.cursor = 0;
        ports.set_signal_scalar(output, initial)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let current = ports.signal_scalar(input)?;
        let len = self.buffer.len();
        let delayed = if len == 0 {
            current
        } else if let Some(slot) = self.buffer.get_mut(self.cursor) {
            let old = *slot;
            *slot = current;
            let next = self.cursor.saturating_add(1);
            self.cursor = if next >= len { 0 } else { next };
            old
        } else {
            current
        };
        ports.set_signal_scalar(output, delayed)?;
        Ok(())
    }

    fn breaks_algebraic_loop(&self) -> bool {
        self.delay_time > 0.0
    }
}

/// Constructs a [`SimulationComponent`] for `signal::time_delay` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_delay_time` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let delay_time = extract_number(parameters, "p_delay_time")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(TimeDelay {
        delay_time,
        buffer: Vec::new(),
        cursor: 0,
        input,
        output,
    }))
}
