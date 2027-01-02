//! Simulation implementation for `signal::sample_and_hold` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, ensure_finite,
};
use std::ops::{Add, Div, Mul, Sub};

/// Zero-order sample-and-hold block refreshing `output` every `sample_period` seconds.
#[derive(Debug)]
struct SampleAndHold {
    /// Sampling interval (`s`).
    sample_period: f64,
    /// Simulation time recorded at initialization (`s`).
    start_time: f64,
    /// 1-based period index of the next sample deadline.
    next_sample_index: f64,
    /// Last sampled value.
    held_value: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for SampleAndHold {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        ensure_finite(&[
            ("p_sample_period", self.sample_period),
            ("time", context.time()),
        ])?;
        self.start_time = context.time();
        self.next_sample_index = 1.0;
        self.held_value = ports.signal_scalar(input)?;
        ports.set_finite_signal_scalar(output, self.held_value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let time = context.time();
        ensure_finite(&[("p_sample_period", self.sample_period), ("time", time)])?;
        if self.sample_period <= 0.0 || time.add(self.sample_period) <= time {
            self.held_value = ports.signal_scalar(input)?;
        } else {
            let next_deadline = self
                .next_sample_index
                .mul_add(self.sample_period, self.start_time);
            let tolerance = context
                .time_tolerance(next_deadline)
                .max(context.time_tolerance(self.start_time))
                .min(self.sample_period.mul(0.5));
            if next_deadline.sub(time) <= tolerance {
                self.held_value = ports.signal_scalar(input)?;
                let elapsed = time.sub(self.start_time);
                let ratio = elapsed.add(tolerance).div(self.sample_period);
                if ratio.is_finite() {
                    let passed = libm::floor(ratio);
                    let candidate = passed.add(1.0);
                    if candidate > passed {
                        self.next_sample_index = candidate.max(self.next_sample_index.add(1.0));
                    }
                }
            }
        }
        ports.set_finite_signal_scalar(output, self.held_value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::sample_and_hold` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `p_sample_period` cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let sample_period = extract_number(parameters, "p_sample_period")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SampleAndHold {
        sample_period,
        start_time: 0.0,
        next_sample_index: 1.0,
        held_value: 0.0,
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
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn unrepresentable_period_samples_in_constant_time() {
        let (bindings, input, output) = make_bindings();
        let mut sah = SampleAndHold {
            sample_period: 1e-17,
            start_time: 0.0,
            next_sample_index: 1.0,
            held_value: 0.0,
            input,
            output,
        };
        let mut nodes = [NodeData::SignalScalar(1.0), NodeData::SignalScalar(0.0)];
        let init_ctx = SimulationContext::new(1.0, 0.01, 1.0, 2.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            sah.initialize(&init_ctx, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 1.0);
        }
        nodes[0] = NodeData::SignalScalar(42.0);
        let step_ctx = SimulationContext::new(1.01, 0.01, 1.0, 2.0);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            sah.simulate_one_timestep(&step_ctx, &mut ports).unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 42.0);
        }
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn on_grid_deadlines_do_not_drift() {
        let (bindings, input, output) = make_bindings();
        let mut sah = SampleAndHold {
            sample_period: 0.05,
            start_time: 0.0,
            next_sample_index: 1.0,
            held_value: 0.0,
            input,
            output,
        };
        let mut nodes = [NodeData::SignalScalar(0.0), NodeData::SignalScalar(0.0)];
        let init_ctx = SimulationContext::new(0.0, 0.01, 0.0, 0.3);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            sah.initialize(&init_ctx, &mut ports).unwrap();
        }
        for step in 1_u32..=30 {
            let time = f64::from(step).mul_add(0.01, 0.0);
            nodes[0] = NodeData::SignalScalar(f64::from(step));
            let ctx = SimulationContext::new(time, 0.01, 0.0, 0.3);
            let mut ports = PortData::new(&bindings, &mut nodes);
            sah.simulate_one_timestep(&ctx, &mut ports).unwrap();
            let expected = f64::from((step / 5).saturating_mul(5));
            assert_eq!(ports.signal_scalar(output).unwrap(), expected);
        }
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn large_start_time_tolerance_is_bounded_by_timestep() {
        let (bindings, input, output) = make_bindings();
        let mut sah = SampleAndHold {
            sample_period: 1.0,
            start_time: 0.0,
            next_sample_index: 1.0,
            held_value: 0.0,
            input,
            output,
        };
        let start = 1e12_f64;
        let mut nodes = [NodeData::SignalScalar(0.0), NodeData::SignalScalar(0.0)];
        let init_ctx = SimulationContext::new(start, 0.01, start, start.add(2.0));
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            sah.initialize(&init_ctx, &mut ports).unwrap();
        }
        for step in 1_u32..=100 {
            let time = f64::from(step).mul_add(0.01, start);
            nodes[0] = NodeData::SignalScalar(f64::from(step));
            let ctx = SimulationContext::new(time, 0.01, start, start.add(2.0));
            let mut ports = PortData::new(&bindings, &mut nodes);
            sah.simulate_one_timestep(&ctx, &mut ports).unwrap();
            let expected = if step < 100 { 0.0 } else { 100.0 };
            assert_eq!(ports.signal_scalar(output).unwrap(), expected);
        }

        let mut nan_sah = SampleAndHold {
            sample_period: f64::NAN,
            start_time: 0.0,
            next_sample_index: 1.0,
            held_value: 0.0,
            input,
            output,
        };
        let mut ports = PortData::new(&bindings, &mut nodes);
        let errors = nan_sah.initialize(&init_ctx, &mut ports).unwrap_err();
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "simulation_non_finite"
        );

        // Negative start_time must still hit on-grid deadlines near t = 0.
        let mut neg_sah = SampleAndHold {
            sample_period: 0.05,
            start_time: 0.0,
            next_sample_index: 1.0,
            held_value: 0.0,
            input,
            output,
        };
        let neg_start = -1.0_f64;
        let mut neg_nodes = [NodeData::SignalScalar(0.0), NodeData::SignalScalar(0.0)];
        {
            let ctx = SimulationContext::new(neg_start, 0.01, neg_start, 1.0);
            let mut ports = PortData::new(&bindings, &mut neg_nodes);
            neg_sah.initialize(&ctx, &mut ports).unwrap();
        }
        for step in 1_u32..=105 {
            let time = f64::from(step).mul_add(0.01, neg_start);
            neg_nodes[0] = NodeData::SignalScalar(f64::from(step));
            let ctx = SimulationContext::new(time, 0.01, neg_start, 1.0);
            let mut ports = PortData::new(&bindings, &mut neg_nodes);
            neg_sah.simulate_one_timestep(&ctx, &mut ports).unwrap();
            let expected = f64::from((step / 5).saturating_mul(5));
            assert_eq!(ports.signal_scalar(output).unwrap(), expected);
        }
    }
}
