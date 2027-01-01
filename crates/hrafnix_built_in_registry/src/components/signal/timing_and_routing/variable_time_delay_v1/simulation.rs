//! Simulation implementation for `signal::variable_time_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Variable time delay with linear interpolation over a ring buffer sized to `p_maximum_delay`.
#[derive(Debug)]
struct VariableTimeDelay {
    /// Maximum supported delay (`s`).
    max_delay: f64,
    /// Circular history buffer (newest sample written at `write_idx`).
    buffer: Vec<f64>,
    /// Index of the most recently written sample.
    write_idx: usize,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `delay` port handle.
    delay: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for VariableTimeDelay {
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
        let max_steps = if self.max_delay <= 0.0 || context.time_step() <= 0.0 {
            0
        } else {
            libm::ceil(self.max_delay.div(context.time_step())).max(0.0) as usize
        };
        self.buffer = vec![initial; max_steps.saturating_add(1)];
        self.write_idx = 0;
        ports.set_signal_scalar(output, initial)?;
        Ok(())
    }

    #[allow(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let delay_port = self.delay;
        let output = self.output;

        let current = ports.signal_scalar(input)?;
        let len = self.buffer.len();
        if len <= 1 || context.time_step() <= 0.0 {
            ports.set_signal_scalar(output, current)?;
            return Ok(());
        }

        let next_idx = self.write_idx.saturating_add(1);
        self.write_idx = if next_idx >= len { 0 } else { next_idx };
        if let Some(slot) = self.buffer.get_mut(self.write_idx) {
            *slot = current;
        }

        let delay_s = ports.signal_scalar(delay_port)?.clamp(0.0, self.max_delay);
        let steps_f = delay_s.div(context.time_step());
        let lo_steps = (libm::floor(steps_f).max(0.0) as usize).min(len.saturating_sub(1));
        let hi_steps = lo_steps.saturating_add(1).min(len.saturating_sub(1));
        let frac = steps_f.sub(libm::floor(steps_f));

        let idx_lo = (self.write_idx.saturating_add(len).saturating_sub(lo_steps))
            .checked_rem(len)
            .unwrap_or(0);
        let idx_hi = (self.write_idx.saturating_add(len).saturating_sub(hi_steps))
            .checked_rem(len)
            .unwrap_or(0);

        let v_lo = self.buffer.get(idx_lo).copied().unwrap_or(current);
        let v_hi = self.buffer.get(idx_hi).copied().unwrap_or(current);
        let delayed = v_lo.add(frac.mul(v_hi.sub(v_lo)));
        ports.set_signal_scalar(output, delayed)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::variable_time_delay` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_maximum_delay` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let max_delay = extract_number(parameters, "p_maximum_delay")?;
    let input = ports.port("input")?;
    let delay = ports.port("delay")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(VariableTimeDelay {
        max_delay,
        buffer: Vec::new(),
        write_idx: 0,
        input,
        delay,
        output,
    }))
}
