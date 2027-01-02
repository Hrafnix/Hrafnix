//! Simulation implementation for `signal::ramp` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Outputs `base_value` before `start_time`, ramps linearly by `amplitude` until `stop_time`,
/// and holds `base_value + amplitude` thereafter.
#[derive(Debug)]
struct RampSource {
    /// Initial output before `start_time`.
    base_value: f64,
    /// Total ramp change between `start_time` and `stop_time`.
    amplitude: f64,
    /// Ramp start time in seconds.
    start_time: f64,
    /// Ramp stop time in seconds.
    stop_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl RampSource {
    /// Evaluates the ramp signal at `context.time()` using bounded boundary tolerance.
    fn eval(&self, context: &SimulationContext) -> f64 {
        let span = self.stop_time.sub(self.start_time);
        if span.is_finite() {
            if span <= 0.0 {
                return if context.is_at_or_after(self.stop_time) {
                    self.base_value.add(self.amplitude)
                } else {
                    self.base_value
                };
            }
            let half_span = span.mul(0.5);
            let at_or_before_start = context.time() <= self.start_time
                || (context.is_on_grid_match(self.start_time)
                    && context.time().sub(self.start_time) <= half_span);
            let at_or_after_stop = context.time() >= self.stop_time
                || (context.is_on_grid_match(self.stop_time)
                    && self.stop_time.sub(context.time()) <= half_span);
            if at_or_before_start {
                self.base_value
            } else if at_or_after_stop {
                self.base_value.add(self.amplitude)
            } else {
                let elapsed = context.time().sub(self.start_time).max(0.0);
                self.base_value
                    .add(self.amplitude.mul(elapsed.div(span).min(1.0)))
            }
        } else {
            // `stop_time - start_time` overflowed `f64::MAX`; scale by 0.5 before subtracting.
            let start_half = self.start_time.mul(0.5);
            let stop_half = self.stop_time.mul(0.5);
            let scaled_span = stop_half.sub(start_half);
            if scaled_span <= 0.0 {
                return if context.is_at_or_after(self.stop_time) {
                    self.base_value.add(self.amplitude)
                } else {
                    self.base_value
                };
            }
            if !context.is_at_or_after(self.start_time) || context.is_on_grid_match(self.start_time)
            {
                self.base_value
            } else if context.is_at_or_after(self.stop_time) {
                self.base_value.add(self.amplitude)
            } else {
                let scaled_elapsed = context.time().mul(0.5).sub(start_half).max(0.0);
                self.base_value
                    .add(self.amplitude.mul(scaled_elapsed.div(scaled_span).min(1.0)))
            }
        }
    }
}

impl SignalComponent for RampSource {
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

/// Constructs a [`SimulationComponent`] for `signal::ramp` v1.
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
    let start_time = extract_number(parameters, "p_start_time")?;
    let stop_time = extract_number(parameters, "p_stop_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(RampSource {
        base_value,
        amplitude,
        start_time,
        stop_time,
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
    fn zero_duration_ramp_reaches_final_value_at_stop_time() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let ramp = RampSource {
            base_value: 2.0,
            amplitude: 5.0,
            start_time: 0.5,
            stop_time: 0.5,
            output,
        };
        let ctx = |t| SimulationContext::new(t, 0.01, 0.0, 1.0);
        assert_eq!(ramp.eval(&ctx(0.49)), 2.0);
        assert_eq!(ramp.eval(&ctx(0.5)), 7.0);
        assert_eq!(ramp.eval(&ctx(0.51)), 7.0);

        // Short positive ramp at large start time must initialize to base_value, not final value.
        let start = 1e12_f64;
        let short_ramp = RampSource {
            base_value: 2.0,
            amplitude: 5.0,
            start_time: start,
            stop_time: start.add(0.002),
            output,
        };
        assert_eq!(
            short_ramp.eval(&SimulationContext::new(start, 0.01, start, start.add(1.0))),
            2.0
        );

        // Extreme ordered endpoints whose span overflows f64::MAX must still interpolate.
        let wide_ramp = RampSource {
            base_value: 0.0,
            amplitude: 1.0,
            start_time: -1e308,
            stop_time: 1e308,
            output,
        };
        assert_eq!(
            wide_ramp.eval(&SimulationContext::new(0.0, 0.01, 0.0, 1.0)),
            0.5
        );

        // Short ramp straddling initial time must interpolate to midpoint rather than snapping to stop.
        let delta = 0.000_244_140_625;
        let straddling = RampSource {
            base_value: 0.0,
            amplitude: 1.0,
            start_time: start.sub(delta),
            stop_time: start.add(delta),
            output,
        };
        assert_eq!(
            straddling.eval(&SimulationContext::new(start, 0.01, start, start.add(1.0))),
            0.5
        );

        // Upward-rounded on-grid onset (`3 * 0.1 = 0.30000000000000004 > 0.3`) must snap to base_value.
        let tick3 = 3.0_f64.mul_add(0.1, 0.0);
        let onset_ramp = RampSource {
            base_value: 0.0,
            amplitude: 1e16,
            start_time: 0.3,
            stop_time: 0.4,
            output,
        };
        assert_eq!(
            onset_ramp.eval(&SimulationContext::new(tick3, 0.1, 0.0, 1.0)),
            0.0
        );

        let narrow_onset_ramp = RampSource {
            base_value: 0.0,
            amplitude: 1.0,
            start_time: 0.3,
            stop_time: 0.3_f64.next_up().next_up(),
            output,
        };
        assert_eq!(
            narrow_onset_ramp.eval(&SimulationContext::new(tick3, 0.1, 0.0, 1.0)),
            0.0
        );
    }
}
