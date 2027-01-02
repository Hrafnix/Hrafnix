//! Simulation implementation for `signal::time_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, allocate_delay_buffer, ensure_finite,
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
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        ensure_finite(&[
            ("p_delay_time", self.delay_time),
            ("time_step", context.time_step()),
        ])?;
        if self.delay_time <= 0.0 {
            self.buffer.clear();
            self.cursor = 0;
            let initial = ports.signal_scalar(input)?;
            ports.set_finite_signal_scalar(output, initial)?;
            return Ok(());
        }

        // Positive delay advertises loop breaking, so always allocate at least one buffered step.
        let steps_f = if context.time_step() <= 0.0 {
            1.0
        } else {
            self.delay_time.div(context.time_step()).round().max(1.0)
        };
        self.buffer = allocate_delay_buffer(steps_f, 0.0)?;
        self.cursor = 0;
        ports.set_finite_signal_scalar(output, 0.0)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let output = self.output;
        let delayed = if self.buffer.is_empty() {
            ports.signal_scalar(self.input)?
        } else {
            self.buffer.get(self.cursor).copied().unwrap_or(0.0)
        };
        ports.set_finite_signal_scalar(output, delayed)?;
        Ok(())
    }

    fn breaks_algebraic_loop(&self) -> bool {
        self.delay_time > 0.0
    }

    fn update_state(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let len = self.buffer.len();
        if len == 0 {
            return Ok(());
        }
        let current = ports.signal_scalar(self.input)?;
        if let Some(slot) = self.buffer.get_mut(self.cursor) {
            *slot = current;
        }
        let next = self.cursor.saturating_add(1);
        self.cursor = if next >= len { 0 } else { next };
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    fn make_bindings() -> (ComponentPortBindings, PortHandle, PortHandle) {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(1),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        (bindings, input, output)
    }

    #[test]
    #[allow(clippy::unwrap_used)]
    fn large_delay_returns_allocation_error() {
        let (bindings, input, output) = make_bindings();
        let mut delay = TimeDelay {
            delay_time: 1e20,
            buffer: Vec::new(),
            cursor: 0,
            input,
            output,
        };
        let mut nodes = [NodeData::SignalScalar(0.0), NodeData::SignalScalar(0.0)];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 1.0);
        let mut ports = PortData::new(&bindings, &mut nodes);
        let errors = delay.initialize(&context, &mut ports).unwrap_err();
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "simulation_delay_buffer_allocation_failed"
        );

        let mut nan_delay = TimeDelay {
            delay_time: f64::NAN,
            buffer: Vec::new(),
            cursor: 0,
            input,
            output,
        };
        let nan_errors = nan_delay.initialize(&context, &mut ports).unwrap_err();
        assert_eq!(
            nan_errors.first().unwrap().translate_data().message_key(),
            "simulation_non_finite"
        );
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn one_step_delay_and_small_positive_delay_follow_loop_breaker_contract() {
        for delay_time in [0.01, 0.004] {
            let (bindings, input, output) = make_bindings();
            let mut delay = TimeDelay {
                delay_time,
                buffer: Vec::new(),
                cursor: 0,
                input,
                output,
            };
            assert!(delay.breaks_algebraic_loop());
            let mut nodes = [NodeData::SignalScalar(0.0), NodeData::SignalScalar(0.0)];
            let init_ctx = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

            {
                let mut ports = PortData::new(&bindings, &mut nodes);
                delay.initialize(&init_ctx, &mut ports).unwrap();
                assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
            }
            // Producer initializes input to 10.0, then engine calls update_state.
            nodes[0] = NodeData::SignalScalar(10.0);
            {
                let mut ports = PortData::new(&bindings, &mut nodes);
                delay.update_state(&init_ctx, &mut ports).unwrap();
            }

            // Step 1: loop breaker runs before producer; emits 10.0 without reading input.
            let step1_ctx = SimulationContext::new(0.01, 0.01, 0.0, 0.1);
            {
                let mut ports = PortData::new(&bindings, &mut nodes);
                delay.simulate_one_timestep(&step1_ctx, &mut ports).unwrap();
                assert_eq!(ports.signal_scalar(output).unwrap(), 10.0);
            }
            // Producer writes 20.0, then engine calls update_state.
            nodes[0] = NodeData::SignalScalar(20.0);
            {
                let mut ports = PortData::new(&bindings, &mut nodes);
                delay.update_state(&step1_ctx, &mut ports).unwrap();
            }

            // Step 2: emits 20.0.
            let step2_ctx = SimulationContext::new(0.02, 0.01, 0.0, 0.1);
            {
                let mut ports = PortData::new(&bindings, &mut nodes);
                delay.simulate_one_timestep(&step2_ctx, &mut ports).unwrap();
                assert_eq!(ports.signal_scalar(output).unwrap(), 20.0);
            }
        }
    }
}
