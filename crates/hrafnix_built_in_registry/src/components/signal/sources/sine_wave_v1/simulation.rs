//! Simulation implementation for `signal::sine_wave` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext, elapsed_cycles_mod_one_signed,
};
use std::ops::{Add, Mul};

/// Outputs `offset` before `start_time`, and `offset + amplitude * sin(2 * pi * f * (t - start_time))`
/// for `t >= start_time`.
#[derive(Debug)]
struct SineWaveSource {
    /// Frequency in Hertz.
    frequency: f64,
    /// Sine wave amplitude.
    amplitude: f64,
    /// Constant DC offset.
    offset: f64,
    /// Start time in seconds.
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SineWaveSource {
    /// Evaluates the sine wave at `context.time()`, snapping a verified on-grid onset to phase 0.
    fn eval(&self, context: &SimulationContext) -> f64 {
        if !context.is_at_or_after(self.start_time) || context.is_on_grid_match(self.start_time) {
            self.offset
        } else {
            let frac =
                elapsed_cycles_mod_one_signed(context.time(), self.start_time, self.frequency);
            let phase = std::f64::consts::TAU.mul(frac);
            self.offset.add(self.amplitude.mul(libm::sin(phase)))
        }
    }
}

impl SignalComponent for SineWaveSource {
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

/// Constructs a [`SimulationComponent`] for `signal::sine_wave` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let frequency = extract_number(parameters, "p_frequency")?;
    let amplitude = extract_number(parameters, "p_amplitude")?;
    let offset = extract_number(parameters, "p_offset")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SineWaveSource {
        frequency,
        amplitude,
        offset,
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
    use std::ops::{Neg, Sub};

    #[test]
    #[allow(clippy::float_cmp)]
    fn large_frequency_does_not_overflow_at_start_time() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let sine = SineWaveSource {
            frequency: 1e308,
            amplitude: 2.0,
            offset: 3.5,
            start_time: 0.0,
            output,
        };
        let ctx = |t: f64| SimulationContext::new(t, 0.01, 0.0, 5.0);
        assert_eq!(sine.eval(&ctx(0.0)), 3.5);
        assert_eq!(sine.eval(&ctx(0.5)), 3.5);
        assert_eq!(sine.eval(&ctx(2.0)), 3.5);

        // Overflowing elapsed time with tiny frequency preserves quarter-cycle peak (offset + amplitude).
        let wide_elapsed = SineWaveSource {
            frequency: 1.25e-309,
            amplitude: 2.0,
            offset: 3.5,
            start_time: -1e308,
            output,
        };
        assert!(
            wide_elapsed
                .eval(&SimulationContext::new(1e308, 0.01, 0.0, 1e308))
                .sub(5.5)
                .abs()
                < 1e-12
        );

        // Large integer frequency where naive multiplication rounds away the 0.25 fractional cycle.
        let residual_sine = SineWaveSource {
            frequency: 4_503_599_627_370_497.0,
            amplitude: 2.0,
            offset: 3.5,
            start_time: 0.0,
            output,
        };
        assert!(residual_sine.eval(&ctx(1.25)).sub(5.5).abs() < 1e-12);

        // Nonzero start_time where naive `time - start_time` rounds to 1.0 -> exact phase 0.75 (offset - amplitude).
        let sub_residual_sine = SineWaveSource {
            frequency: libm::ldexp(1.0, 52),
            amplitude: 2.0,
            offset: 3.5,
            start_time: libm::ldexp(1.0, -54),
            output,
        };
        assert!(sub_residual_sine.eval(&ctx(1.0)).sub(1.5).abs() < 1e-12);

        // Tiny negative multiplication residual must not erase a tiny positive phase.
        let tiny_phase_sine = SineWaveSource {
            frequency: 1e-16,
            amplitude: 1e16,
            offset: 0.0,
            start_time: 0.0,
            output,
        };
        let expected = std::f64::consts::TAU.mul(0.1);
        assert!(tiny_phase_sine.eval(&ctx(0.1)).sub(expected).abs() < 1e-6);

        // Negative start_time with tiny frequency must not lose phase to early [0, 1) normalization.
        let neg_start_sine = SineWaveSource {
            frequency: 1e-16,
            amplitude: 1e16,
            offset: 0.0,
            start_time: -0.1,
            output,
        };
        assert!(neg_start_sine.eval(&ctx(0.0)).sub(expected).abs() < 1e-6);

        // Nearby nonzero endpoints must preserve compensated precision through subtraction.
        let compensated_sine = SineWaveSource {
            frequency: 0.51,
            amplitude: 1e16,
            offset: 0.0,
            start_time: 0.99,
            output,
        };
        let expected_comp = std::f64::consts::TAU
            .mul(0.990_000_000_000_000_1_f64.sub(0.99).mul(0.51))
            .mul(1e16);
        assert!(
            compensated_sine
                .eval(&ctx(0.990_000_000_000_000_1))
                .sub(expected_comp)
                .abs()
                < 1e-6
        );

        // Near-one phase (`1 - 2^-55`) must preserve its negative near-zero sine sample.
        let near_one_sine = SineWaveSource {
            frequency: libm::ldexp(1.0, 53),
            amplitude: 1.0,
            offset: 0.0,
            start_time: libm::ldexp(1.0, -108),
            output,
        };
        let expected_near_one = std::f64::consts::TAU.mul(libm::ldexp(1.0, -55)).neg();
        assert!(near_one_sine.eval(&ctx(1.0)).sub(expected_near_one).abs() < 1e-24);

        // Verified on-grid onset rounded upward (`3 * 0.1 = 0.30000000000000004 > 0.3`)
        // must snap to phase 0 (offset) even at high frequency.
        let high_freq_onset = SineWaveSource {
            frequency: 1e16,
            amplitude: 1.0,
            offset: 0.0,
            start_time: 0.3,
            output,
        };
        let tick3 = 3.0_f64.mul_add(0.1, 0.0);
        assert_eq!(
            high_freq_onset.eval(&SimulationContext::new(tick3, 0.1, 0.0, 1.0)),
            0.0
        );
    }
}
