//! Simulation implementation for `signal::variable_time_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, allocate_delay_buffer, ensure_finite,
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
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        ensure_finite(&[
            ("p_maximum_delay", self.max_delay),
            ("time_step", context.time_step()),
        ])?;
        let initial = ports.signal_scalar(input)?;
        let sample_count_f = if self.max_delay <= 0.0 || context.time_step() <= 0.0 {
            1.0
        } else {
            libm::ceil(self.max_delay.div(context.time_step()))
                .max(0.0)
                .add(1.0)
        };
        self.buffer = allocate_delay_buffer(sample_count_f, initial)?;
        self.write_idx = 0;
        ports.set_finite_signal_scalar(output, initial)?;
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
            ports.set_finite_signal_scalar(output, current)?;
            return Ok(());
        }

        let next_idx = self.write_idx.saturating_add(1);
        self.write_idx = if next_idx >= len { 0 } else { next_idx };
        if let Some(slot) = self.buffer.get_mut(self.write_idx) {
            *slot = current;
        }

        let raw_delay = ports.signal_scalar(delay_port)?;
        ensure_finite(&[("delay", raw_delay)])?;
        let delay_s = raw_delay.clamp(0.0, self.max_delay);
        let raw_steps = delay_s.div(context.time_step());
        let nearest = raw_steps.round();
        let nearest_time = nearest.mul(context.time_step());
        let steps_f = if nearest >= 0.0
            && nearest_time.is_finite()
            && delay_s.sub(nearest_time).abs()
                <= delay_s.max(nearest_time).mul(f64::EPSILON.mul(2.0))
        {
            nearest
        } else {
            raw_steps
        };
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
        let delayed = if frac <= 0.0 || v_lo.to_bits() == v_hi.to_bits() {
            v_lo
        } else if frac >= 1.0 {
            v_hi
        } else {
            1.0_f64.sub(frac).mul(v_lo).add(frac.mul(v_hi))
        };
        ports.set_finite_signal_scalar(output, delayed)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used)]
    fn large_max_delay_returns_allocation_error() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let delay = bindings.push_single_port(SinglePortBinding::new(
            port_key!("delay").into(),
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
        let mut component = VariableTimeDelay {
            max_delay: 1e20,
            buffer: Vec::new(),
            write_idx: 0,
            input,
            delay,
            output,
        };
        let mut nodes = [
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.0),
        ];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 1.0);
        let mut ports = PortData::new(&bindings, &mut nodes);
        let errors = component.initialize(&context, &mut ports).unwrap_err();
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "simulation_delay_buffer_allocation_failed"
        );
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn interpolation_between_extreme_values_does_not_overflow() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let delay = bindings.push_single_port(SinglePortBinding::new(
            port_key!("delay").into(),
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
        let mut component = VariableTimeDelay {
            max_delay: 0.02,
            buffer: Vec::new(),
            write_idx: 0,
            input,
            delay,
            output,
        };
        let mut nodes = [
            NodeData::SignalScalar(-1e308),
            NodeData::SignalScalar(0.005),
            NodeData::SignalScalar(0.0),
        ];
        let init_ctx = SimulationContext::new(0.0, 0.01, 0.0, 0.1);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            component.initialize(&init_ctx, &mut ports).unwrap();
        }
        // Step with input = +1e308 and half-step delay -> average of +1e308 and -1e308 is 0.0.
        nodes[0] = NodeData::SignalScalar(1e308);
        let step1_ctx = SimulationContext::new(0.01, 0.01, 0.0, 0.1);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            component
                .simulate_one_timestep(&step1_ctx, &mut ports)
                .unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), 0.0);
        }
        // Step with zero delay (frac = 0.0) and opposite extreme values -> exact v_lo without NaN.
        nodes[0] = NodeData::SignalScalar(-1e308);
        nodes[1] = NodeData::SignalScalar(0.0);
        let step2_ctx = SimulationContext::new(0.02, 0.01, 0.0, 0.1);
        {
            let mut ports = PortData::new(&bindings, &mut nodes);
            component
                .simulate_one_timestep(&step2_ctx, &mut ports)
                .unwrap();
            assert_eq!(ports.signal_scalar(output).unwrap(), -1e308);
        }
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn decimal_grid_delay_snaps_without_leaking_and_rejects_non_finite_delay() {
        let mut bindings = ComponentPortBindings::new();
        let input = bindings.push_single_port(SinglePortBinding::new(
            port_key!("input").into(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let delay = bindings.push_single_port(SinglePortBinding::new(
            port_key!("delay").into(),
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
        let mut component = VariableTimeDelay {
            max_delay: 1.0,
            buffer: Vec::new(),
            write_idx: 0,
            input,
            delay,
            output,
        };
        // Step input: 0.0 for t < 0.3, 10.0 for t >= 0.3, with dt = 0.1 and delay = 0.3.
        let mut nodes = [
            NodeData::SignalScalar(0.0),
            NodeData::SignalScalar(0.3),
            NodeData::SignalScalar(0.0),
        ];
        {
            let ctx = SimulationContext::new(0.0, 0.1, 0.0, 1.0);
            let mut ports = PortData::new(&bindings, &mut nodes);
            component.initialize(&ctx, &mut ports).unwrap();
        }
        for step in 1_u32..=6 {
            let t = f64::from(step).mul_add(0.1, 0.0);
            nodes[0] = NodeData::SignalScalar(if step >= 3 { 10.0 } else { 0.0 });
            let ctx = SimulationContext::new(t, 0.1, 0.0, 1.0);
            let mut ports = PortData::new(&bindings, &mut nodes);
            component.simulate_one_timestep(&ctx, &mut ports).unwrap();
            let expected = if step >= 6 { 10.0 } else { 0.0 };
            assert_eq!(ports.signal_scalar(output).unwrap(), expected);
        }

        // Non-finite delay must fail even when the buffered input is constant (v_lo == v_hi).
        for bad_delay in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            nodes[0] = NodeData::SignalScalar(10.0);
            nodes[1] = NodeData::SignalScalar(bad_delay);
            let ctx = SimulationContext::new(0.7, 0.1, 0.0, 1.0);
            let mut ports = PortData::new(&bindings, &mut nodes);
            let errors = component
                .simulate_one_timestep(&ctx, &mut ports)
                .unwrap_err();
            assert_eq!(
                errors.first().unwrap().translate_data().message_key(),
                "simulation_non_finite"
            );
        }

        // Non-finite max_delay must fail in initialize.
        let mut bad_component = VariableTimeDelay {
            max_delay: f64::NAN,
            buffer: Vec::new(),
            write_idx: 0,
            input,
            delay,
            output,
        };
        let init_ctx = SimulationContext::new(0.0, 0.1, 0.0, 1.0);
        let mut ports = PortData::new(&bindings, &mut nodes);
        let errors = bad_component.initialize(&init_ctx, &mut ports).unwrap_err();
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "simulation_non_finite"
        );
    }
}
