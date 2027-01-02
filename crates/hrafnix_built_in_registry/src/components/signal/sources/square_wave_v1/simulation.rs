//! Simulation implementation for `signal::square_wave` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, is_periodic_pulse_high,
};
use std::ops::{Add, Sub};

/// Symmetric square wave alternating between `base_value + amplitude` and `base_value - amplitude`.
#[derive(Debug)]
struct SquareWaveSource {
    /// Baseline offset value.
    base_value: f64,
    /// Wave amplitude.
    amplitude: f64,
    /// Wave frequency (`Hz`).
    frequency: f64,
    /// Start time (`s`).
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SquareWaveSource {
    /// Evaluates the square wave at `context.time()` using bounded boundary tolerance.
    fn eval(&self, context: &SimulationContext) -> f64 {
        if !context.is_at_or_after(self.start_time) {
            return self.base_value;
        }
        if self.frequency <= 0.0 {
            return self.base_value.add(self.amplitude);
        }
        if is_periodic_pulse_high(context, self.start_time, self.frequency, 0.5) {
            self.base_value.add(self.amplitude)
        } else {
            self.base_value.sub(self.amplitude)
        }
    }
}

impl SignalComponent for SquareWaveSource {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_finite_signal_scalar(out, self.eval(context))?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        ports.set_finite_signal_scalar(out, self.eval(context))?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::square_wave` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let base_value = extract_number(parameters, "p_base_value")?;
    let amplitude = extract_number(parameters, "p_amplitude")?;
    let frequency = extract_number(parameters, "p_frequency")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SquareWaveSource {
        base_value,
        amplitude,
        frequency,
        start_time,
        output,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::float_cmp)]
    fn snaps_integer_and_half_cycle_boundaries_with_nonzero_start() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let ctx_03 = SimulationContext::new(0.3, 0.01, 0.0, 1.0);

        // start_time = 0.1, frequency = 5 Hz, t = 0.3 -> cycle 1.0 -> high (+1.0).
        let cycle_start = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 5.0,
            start_time: 0.1,
            output,
        };
        assert_eq!(cycle_start.eval(&ctx_03), 1.0);

        // start_time = 0.2, frequency = 5 Hz, t = 0.3 -> half-cycle 0.5 -> low (-1.0).
        let half_cycle = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 5.0,
            start_time: 0.2,
            output,
        };
        assert_eq!(half_cycle.eval(&ctx_03), -1.0);

        // Overflowing cycle product is an exact integer cycle -> high (+1.0).
        let extreme = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 1e308,
            start_time: 0.0,
            output,
        };
        assert_eq!(
            extreme.eval(&SimulationContext::new(2.0, 0.01, 0.0, 5.0)),
            1.0
        );

        // Overflowing elapsed time with tiny frequency preserves 0.75 phase -> low (-1.0).
        let wide_elapsed = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 3.75e-309,
            start_time: -1e308,
            output,
        };
        assert_eq!(
            wide_elapsed.eval(&SimulationContext::new(1e308, 0.01, 0.0, 1e308)),
            -1.0
        );

        // Large integer frequency where naive multiplication rounds away the 0.75 fractional cycle -> low.
        let residual_square = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 4_503_599_627_370_497.0,
            start_time: 0.0,
            output,
        };
        assert_eq!(
            residual_square.eval(&SimulationContext::new(1.75, 0.25, 0.0, 2.0)),
            -1.0
        );

        // Nonzero start_time where naive `time - start_time` rounds to 1.0 -> exact phase 0.75 -> low.
        let sub_residual_square = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: libm::ldexp(1.0, 52),
            start_time: libm::ldexp(1.0, -54),
            output,
        };
        assert_eq!(
            sub_residual_square.eval(&SimulationContext::new(1.0, 0.25, 0.0, 2.0)),
            -1.0
        );

        // At initialization (t == start_time), do not snap a pre-falling-edge phase to low.
        let start = 1e12_f64;
        let pre_edge = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 1.0,
            start_time: start.sub(0.49975),
            output,
        };
        assert_eq!(
            pre_edge.eval(&SimulationContext::new(start, 0.01, start, start.add(1.0))),
            1.0
        );

        // At a later tick, do not truncate an off-grid half-cycle 244 us before its falling edge.
        let later_pre_edge = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 1.0,
            start_time: start.add(0.500_244_140_625),
            output,
        };
        let later_tick = 100.0_f64.mul_add(0.01, start);
        assert_eq!(
            later_pre_edge.eval(&SimulationContext::new(
                later_tick,
                0.01,
                start,
                start.add(2.0),
            )),
            1.0
        );

        // Near-one phase (`1 - 2^-55`) must stay low rather than rounding to 1.0 -> 0.0.
        let near_one_square = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: libm::ldexp(1.0, 53),
            start_time: libm::ldexp(1.0, -108),
            output,
        };
        assert_eq!(
            near_one_square.eval(&SimulationContext::new(1.0, 0.25, 0.0, 2.0)),
            -1.0
        );

        // Compensated phase `0.5 - 1.045e-17` must stay high before the falling edge ~0.209 s later.
        let compensated_duty = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 5e-17,
            start_time: -1e16,
            output,
        };
        assert_eq!(
            compensated_duty.eval(&SimulationContext::new(0.0, 0.01, 0.0, 1.0)),
            1.0
        );

        // Negative start_time must reconstruct on-grid rising and falling edges without cancellation.
        let t15 = 15.0_f64.mul_add(0.01, 0.0);
        let neg_start_rising = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 20.0,
            start_time: -1.0,
            output,
        };
        assert_eq!(
            neg_start_rising.eval(&SimulationContext::new(t15, 0.01, 0.0, 1.0)),
            1.0
        );

        let neg_start_falling = SquareWaveSource {
            base_value: 0.0,
            amplitude: 1.0,
            frequency: 10.0,
            start_time: -1.0,
            output,
        };
        assert_eq!(
            neg_start_falling.eval(&SimulationContext::new(t15, 0.01, 0.0, 1.0)),
            -1.0
        );
    }
}
