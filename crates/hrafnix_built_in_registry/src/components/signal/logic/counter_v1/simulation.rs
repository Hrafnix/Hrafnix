//! Simulation implementation for `signal::counter` v1.

use crate::definitions::built_in_component_definition::{extract_bool, extract_number};
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::Add;

/// Edge counter tracking rising and/or falling threshold crossings until reset.
#[derive(Debug)]
struct EdgeCounter {
    /// Whether to increment on rising edges (`low -> high`).
    count_rising: bool,
    /// Whether to increment on falling edges (`high -> low`).
    count_falling: bool,
    /// Logical threshold for `input` and `reset`.
    threshold: f64,
    /// Previous logical state of `input`.
    prev_high: bool,
    /// Accumulated edge count.
    count: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `reset` port handle.
    reset: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for EdgeCounter {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        self.prev_high = ports.signal_scalar(input)? >= self.threshold;
        self.count = 0.0;
        ports.set_signal_scalar(output, self.count)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let reset = self.reset;
        let output = self.output;
        let high = ports.signal_scalar(input)? >= self.threshold;
        let reset_active = ports.signal_scalar(reset)? >= self.threshold;
        if reset_active {
            self.count = 0.0;
        } else if (!self.prev_high && high && self.count_rising)
            || (self.prev_high && !high && self.count_falling)
        {
            self.count = self.count.add(1.0);
        }
        self.prev_high = high;
        ports.set_signal_scalar(output, self.count)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::counter` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let count_rising = extract_bool(parameters, "p_count_rising_edges")?;
    let count_falling = extract_bool(parameters, "p_count_falling_edges")?;
    let threshold = extract_number(parameters, "p_threshold")?;
    let input = ports.port("input")?;
    let reset = ports.port("reset")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(EdgeCounter {
        count_rising,
        count_falling,
        threshold,
        prev_high: false,
        count: 0.0,
        input,
        reset,
        output,
    }))
}
