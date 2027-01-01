//! Simulation implementation for `signal::jk_latch` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};

/// JK latch (`j > threshold`, `k > threshold`) with `output` and `inverted_output`.
#[derive(Debug)]
struct JkLatch {
    /// Logical high threshold.
    threshold: f64,
    /// Output value representing logical true.
    logical_high: f64,
    /// Output value representing logical false.
    logical_low: f64,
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
        match (j > self.threshold, k > self.threshold) {
            (true, true) => self.state = !self.state,
            (true, false) => self.state = true,
            (false, true) => self.state = false,
            (false, false) => {}
        }
        if self.state {
            (self.logical_high, self.logical_low)
        } else {
            (self.logical_low, self.logical_high)
        }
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
        self.state = false;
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
    let j = ports.port("j")?;
    let k = ports.port("k")?;
    let output = ports.port("output")?;
    let inverted_output = ports.port("inverted_output")?;
    Ok(SimulationComponent::from_signal(JkLatch {
        threshold,
        logical_high,
        logical_low,
        state: false,
        j,
        k,
        output,
        inverted_output,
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
        let j = bindings.push_single_port(SinglePortBinding::new(
            port_key!("j").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let k = bindings.push_single_port(SinglePortBinding::new(
            port_key!("k").into(),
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
        let inverted_output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("inverted_output").into(),
            NodeId::new(3),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut latch = JkLatch {
            threshold: 0.5,
            logical_high: 5.0,
            logical_low: -1.0,
            state: true,
            j,
            k,
            output,
            inverted_output,
        };
        let mut nodes = [
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(5.0),
            NodeData::SignalScalar(-1.0),
        ];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut ports = PortData::new(&bindings, &mut nodes);

        latch.initialize(&context, &mut ports).unwrap();
        assert_eq!(ports.signal_scalar(output).unwrap(), -1.0);
        assert_eq!(ports.signal_scalar(inverted_output).unwrap(), 5.0);
        assert!(!latch.state);
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn set_hold_reset_toggle_and_threshold_boundary() {
        let mut bindings = ComponentPortBindings::new();
        let j = bindings.push_single_port(SinglePortBinding::new(
            port_key!("j").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let k = bindings.push_single_port(SinglePortBinding::new(
            port_key!("k").into(),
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
        let inverted_output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("inverted_output").into(),
            NodeId::new(3),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut latch = JkLatch {
            threshold: 0.5,
            logical_high: 5.0,
            logical_low: -1.0,
            state: false,
            j,
            k,
            output,
            inverted_output,
        };
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        let mut nodes = [
            NodeData::SignalScalar(0.5),
            NodeData::SignalScalar(0.5),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];

        // 0.5 equality on both J and K is treated as low (hold at false).
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            latch.initialize(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), -1.0);
            assert_eq!(ports.signal_scalar(inverted_output).unwrap(), 5.0);
        }

        let sequence = [
            // Set-only: J > 0.5, K <= 0.5 -> high
            (1.0, 0.5, 5.0, -1.0),
            // Hold at boundary: J == 0.5, K == 0.5 -> stays high
            (0.5, 0.5, 5.0, -1.0),
            // Reset-only: J <= 0.5, K > 0.5 -> low
            (0.5, 1.0, -1.0, 5.0),
            // Hold: J == 0.0, K == 0.0 -> stays low
            (0.0, 0.0, -1.0, 5.0),
            // Toggle 1: J > 0.5, K > 0.5 -> high
            (1.0, 1.0, 5.0, -1.0),
            // Toggle 2: J > 0.5, K > 0.5 -> low
            (1.0, 1.0, -1.0, 5.0),
        ];
        for (j_val, k_val, exp_out, exp_inv) in sequence {
            nodes[0] = NodeData::SignalScalar(j_val);
            nodes[1] = NodeData::SignalScalar(k_val);
            let mut ports = PortData::new(&bindings, &mut nodes);
            latch.simulate_one_timestep(&context, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), exp_out);
            assert_eq!(ports.signal_scalar(inverted_output).unwrap(), exp_inv);
        }
    }
}
