//! Simulation implementation for `signal::sr_latch` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// Reset-dominant SR latch (`set > threshold`, `reset > threshold`).
#[derive(Debug)]
struct SrLatch {
    /// Logical high threshold.
    threshold: f64,
    /// Output value representing logical true.
    logical_high: f64,
    /// Output value representing logical false.
    logical_low: f64,
    /// Latched boolean state.
    state: bool,
    /// Bound `set` port handle.
    set: PortHandle,
    /// Bound `reset` port handle.
    reset: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SrLatch {
    /// Updates latch state from `(set, reset)` and writes `output`.
    fn update_state(&mut self, set: f64, reset: f64) -> f64 {
        if reset > self.threshold {
            self.state = false;
        } else if set > self.threshold {
            self.state = true;
        }
        if self.state {
            self.logical_high
        } else {
            self.logical_low
        }
    }
}

impl SignalComponent for SrLatch {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let set = self.set;
        let reset = self.reset;
        let output = self.output;
        self.state = false;
        let value = self.update_state(ports.signal_scalar(set)?, ports.signal_scalar(reset)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let set = self.set;
        let reset = self.reset;
        let output = self.output;
        let value = self.update_state(ports.signal_scalar(set)?, ports.signal_scalar(reset)?);
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sr_latch` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let threshold = extract_number(parameters, "p_threshold")?;
    let logical_high = extract_number(parameters, "p_logical_high")?;
    let logical_low = extract_number(parameters, "p_logical_low")?;
    let set = ports.port("set")?;
    let reset = ports.port("reset")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SrLatch {
        threshold,
        logical_high,
        logical_low,
        state: false,
        set,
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
    fn initialize_resets_previous_latch_state() {
        let mut bindings = ComponentPortBindings::new();
        let set = bindings.push_single_port(SinglePortBinding::new(
            port_key!("set").into(),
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
        let mut latch = SrLatch {
            threshold: 0.5,
            logical_high: 5.0,
            logical_low: -1.0,
            state: true,
            set,
            reset,
            output,
        };
        let mut nodes = [
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(5.0),
        ];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut ports = PortData::new(&bindings, &mut nodes);

        latch.initialize(&context, &mut ports).unwrap();
        assert_eq!(ports.signal_scalar(output).unwrap(), -1.0);
        assert!(!latch.state);
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn set_hold_reset_dominance_and_threshold_boundary() {
        let mut bindings = ComponentPortBindings::new();
        let set = bindings.push_single_port(SinglePortBinding::new(
            port_key!("set").into(),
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
        let mut latch = SrLatch {
            threshold: 0.5,
            logical_high: 5.0,
            logical_low: -1.0,
            state: false,
            set,
            reset,
            output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut nodes = [
            NodeData::SignalScalar(0.5),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];

        // set == 0.5 is treated as low.
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            latch.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), -1.0);
        }

        let sequence = [
            // Set-only -> high
            (1.0, 0.5, 5.0),
            // reset == 0.5 is low -> holds high
            (0.0, 0.5, 5.0),
            // Both high -> reset-dominant clears to low
            (1.0, 1.0, -1.0),
            // Set again -> high
            (1.0, 0.0, 5.0),
            // Reset-only -> low
            (0.0, 1.0, -1.0),
        ];
        for (set_val, reset_val, exp_out) in sequence {
            nodes[0] = NodeData::SignalScalar(set_val);
            nodes[1] = NodeData::SignalScalar(reset_val);
            let mut ports = PortData::new(&bindings, &mut nodes);
            latch.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), exp_out);
        }
    }
}
