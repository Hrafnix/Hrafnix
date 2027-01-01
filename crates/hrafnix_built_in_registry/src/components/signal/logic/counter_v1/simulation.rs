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
        self.prev_high = ports.signal_scalar(input)? > self.threshold;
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
        let high = ports.signal_scalar(input)? > self.threshold;
        let reset_active =
            ports.is_connected(reset)? && ports.signal_scalar(reset)? > self.threshold;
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

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn unconnected_reset_does_not_block_counting_with_non_positive_threshold() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let reset = bindings.push_single_port(SinglePortBinding::new(
            port_key!("reset").into(),
            NodeId::new(1),
            PortType::Input(SignalKind::Scalar),
            false,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(2),
            PortType::Output(SignalKind::Scalar),
            true,
        ));

        let mut nodes = [
            NodeData::SignalScalar(-1.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];
        let mut counter = EdgeCounter {
            count_rising: true,
            count_falling: false,
            threshold: 0.0,
            prev_high: false,
            count: 0.0,
            input,
            reset,
            output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.initialize(&context, &mut ports).unwrap();
        }
        nodes[0] = NodeData::SignalScalar(1.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 1.0);
        }
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn falling_edges_connected_reset_and_reinitialize() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let reset = bindings.push_single_port(SinglePortBinding::new(
            port_key!("reset").into(),
            NodeId::new(1),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(2),
            PortType::Output(SignalKind::Scalar),
            true,
        ));

        let mut nodes = [
            NodeData::SignalScalar(1.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];
        let mut counter = EdgeCounter {
            count_rising: false,
            count_falling: true,
            threshold: 0.5,
            prev_high: false,
            count: 5.0,
            input,
            reset,
            output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        // Re-initialize clears stale count and captures initial high state.
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
        }
        // Falling edge increments count.
        nodes[0] = NodeData::SignalScalar(0.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 1.0);
        }
        // Connected reset clears count back to zero.
        nodes[1] = NodeData::SignalScalar(1.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
        }
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn threshold_equality_does_not_count_or_reset() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let reset = bindings.push_single_port(SinglePortBinding::new(
            port_key!("reset").into(),
            NodeId::new(1),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(2),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut nodes = [
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];
        let mut counter = EdgeCounter {
            count_rising: true,
            count_falling: false,
            threshold: 0.5,
            prev_high: false,
            count: 0.0,
            input,
            reset,
            output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.initialize(&context, &mut ports).unwrap();
        }
        // Input equal to threshold is still false (no rising edge).
        nodes[0] = NodeData::SignalScalar(0.5);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
        }
        // Strictly above threshold counts rising edge; reset == threshold does not clear it.
        nodes[0] = NodeData::SignalScalar(0.51);
        nodes[1] = NodeData::SignalScalar(0.5);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            counter.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 1.0);
        }
    }
}
