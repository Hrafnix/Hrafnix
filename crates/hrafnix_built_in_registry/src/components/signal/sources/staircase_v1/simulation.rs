//! Simulation implementation for `signal::staircase` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Staircase signal increasing by `step_height` every `step_period` seconds starting at `start_time`.
#[derive(Debug)]
struct StaircaseSource {
    /// Initial baseline value.
    base_value: f64,
    /// Increment per step.
    step_height: f64,
    /// Time interval between steps (`s`).
    step_period: f64,
    /// First step start time (`s`).
    start_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl StaircaseSource {
    /// Evaluates the staircase signal at `context.time()` using bounded boundary tolerance.
    fn eval(&self, context: &SimulationContext) -> f64 {
        if !context.is_at_or_after(self.start_time)
            || self.step_period <= 0.0
            || self.step_height == 0.0
        {
            return self.base_value;
        }
        if context.is_on_grid_match(self.start_time) {
            return self.base_value.add(self.step_height);
        }
        let elapsed = context.time().sub(self.start_time).max(0.0);
        let ratio = if elapsed.is_finite() {
            elapsed.div(self.step_period)
        } else {
            context
                .time()
                .div(self.step_period)
                .sub(self.start_time.div(self.step_period))
        };
        if ratio.is_finite() {
            let base_k = libm::floor(ratio);
            let boundary_in_future = if base_k > 0.0 {
                let base_boundary = base_k.mul_add(self.step_period, self.start_time);
                base_boundary > context.time() && !context.is_on_grid_match(base_boundary)
            } else {
                false
            };
            let k = if boundary_in_future {
                base_k.sub(1.0)
            } else {
                let next_k = base_k.add(1.0);
                let next_boundary = next_k.mul_add(self.step_period, self.start_time);
                if context.is_at_or_after(next_boundary) {
                    next_k
                } else {
                    base_k
                }
            };
            let steps = k.add(1.0);
            steps.mul_add(self.step_height, self.base_value)
        } else {
            // `ratio` overflowed `f64::MAX`, so `floor(ratio) + 1 == ratio`; scale without intermediate overflow.
            let rate = self.step_height.div(self.step_period);
            if rate.is_finite() {
                if elapsed.is_finite() {
                    elapsed.mul_add(rate, self.base_value)
                } else {
                    let start_contrib = self.start_time.neg().mul_add(rate, self.base_value);
                    context.time().mul_add(rate, start_contrib)
                }
            } else if elapsed.is_finite() {
                let numerator = elapsed.mul(self.step_height);
                if numerator.is_finite() {
                    self.base_value.add(numerator.div(self.step_period))
                } else {
                    self.base_value.add(rate)
                }
            } else {
                let scaled_num = context
                    .time()
                    .mul(self.step_height)
                    .sub(self.start_time.mul(self.step_height));
                self.base_value.add(scaled_num.div(self.step_period))
            }
        }
    }
}

impl SignalComponent for StaircaseSource {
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

/// Constructs a [`SimulationComponent`] for `signal::staircase` v1.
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
    let step_height = extract_number(parameters, "p_step_height")?;
    let step_period = extract_number(parameters, "p_step_period")?;
    let start_time = extract_number(parameters, "p_start_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(StaircaseSource {
        base_value,
        step_height,
        step_period,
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
    fn on_grid_boundary_handles_floating_point_rounding() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let staircase = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.1,
            start_time: 0.0,
            output,
        };
        let grid_ctx = |step: u32| {
            let t = f64::from(step).mul_add(0.01, 0.0);
            SimulationContext::new(t, 0.01, 0.0, 1.0)
        };
        assert_eq!(staircase.eval(&grid_ctx(0)), 1.0);
        assert_eq!(staircase.eval(&grid_ctx(29)), 3.0);
        assert_eq!(staircase.eval(&grid_ctx(30)), 4.0);
        assert_eq!(staircase.eval(&grid_ctx(60)), 7.0);
        assert_eq!(staircase.eval(&grid_ctx(70)), 8.0);

        // Start boundary rounded below target (dt = 0.03, step 11 -> 0.32999999999999996).
        let delayed_start = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.1,
            start_time: 0.33,
            output,
        };
        let t11 = 11.0_f64.mul_add(0.03, 0.0);
        assert_eq!(
            delayed_start.eval(&SimulationContext::new(t11, 0.03, 0.0, 1.0)),
            1.0
        );

        // Large nonzero start time where elapsed subtraction has absolute-time rounding error.
        let large_start = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.1,
            start_time: 1000.0,
            output,
        };
        assert_eq!(
            large_start.eval(&SimulationContext::new(1000.3, 0.01, 1000.0, 1001.0)),
            4.0
        );

        // Overflowing elapsed time divides endpoints before subtracting -> 3 steps.
        let wide_elapsed = StaircaseSource {
            base_value: 0.0,
            step_height: 2.0,
            step_period: 1e308,
            start_time: -1e308,
            output,
        };
        assert_eq!(
            wide_elapsed.eval(&SimulationContext::new(1e308, 0.01, 0.0, 1e308)),
            6.0
        );

        // Tiny step period + tiny step height overflows step count, but scaled result is finite (~2.0).
        let tiny_period = StaircaseSource {
            base_value: 0.0,
            step_height: 1e-308,
            step_period: 1e-308,
            start_time: 0.0,
            output,
        };
        assert!(
            tiny_period
                .eval(&SimulationContext::new(2.0, 0.01, 0.0, 5.0))
                .sub(2.0)
                .abs()
                < 1e-12
        );

        // Zero step height returns base_value without NaN even when step count would overflow.
        let zero_height = StaircaseSource {
            base_value: 3.5,
            step_height: 0.0,
            step_period: 1e-308,
            start_time: 0.0,
            output,
        };
        assert_eq!(
            zero_height.eval(&SimulationContext::new(2.0, 0.01, 0.0, 5.0)),
            3.5
        );

        // Both ratio and rate overflow, yet `(elapsed * step_height) / step_period` is finite (~1e300).
        let rate_overflow = StaircaseSource {
            base_value: 0.0,
            step_height: 1e-10,
            step_period: 1e-320,
            start_time: 0.0,
            output,
        };
        let value = rate_overflow.eval(&SimulationContext::new(1e-10, 1e-12, 0.0, 1e-9));
        let expected_rate_overflow = 1e-10_f64.mul(1e-10).div(1e-320);
        assert!(value.is_finite());
        assert!(value.div(expected_rate_overflow).sub(1.0).abs() < 1e-12);

        // When timestamp uncertainty is large relative to period, do not shift across a future boundary.
        let start = 1e12_f64;
        let fine_period = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.001,
            start_time: start,
            output,
        };
        let now = start.add(0.00075);
        assert_eq!(
            fine_period.eval(&SimulationContext::new(now, 0.01, now, now.add(1.0))),
            1.0
        );

        // At initialization (t == start_time), do not cross a still-future staircase boundary.
        let pre_boundary = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.1,
            start_time: start.sub(0.09975),
            output,
        };
        assert_eq!(
            pre_boundary.eval(&SimulationContext::new(start, 0.01, start, start.add(1.0))),
            1.0
        );

        // Verified on-grid onset rounded upward (`3 * 0.1 = 0.30000000000000004 > 0.3`)
        // must produce the first step rather than skipping steps from the rounding residual.
        let fine_onset = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 1e-18,
            start_time: 0.3,
            output,
        };
        let tick3 = 3.0_f64.mul_add(0.1, 0.0);
        assert_eq!(
            fine_onset.eval(&SimulationContext::new(tick3, 0.1, 0.0, 1.0)),
            1.0
        );

        // Division rounding up to an integer must not fire 1 step early when time < k * step_period.
        let round_up_div = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.3,
            start_time: 0.0,
            output,
        };
        let just_before_19 = 5.7_f64.next_down();
        assert_eq!(
            round_up_div.eval(&SimulationContext::new(
                just_before_19,
                0.01,
                just_before_19,
                10.0,
            )),
            19.0
        );

        // Negative start_time must remain monotonic immediately past a step boundary.
        let neg_start = StaircaseSource {
            base_value: 0.0,
            step_height: 1.0,
            step_period: 0.01,
            start_time: -10.0,
            output,
        };
        let boundary = 1002.0_f64.mul_add(0.01, -10.0);
        assert_eq!(
            neg_start.eval(&SimulationContext::new(boundary, 0.001, 0.0, 1.0)),
            1003.0
        );
        assert_eq!(
            neg_start.eval(&SimulationContext::new(boundary.next_up(), 0.001, 0.0, 1.0)),
            1003.0
        );

        // Overflowing elapsed time with cancelling base_value must stay finite.
        let cancel_overflow = StaircaseSource {
            base_value: -1e308,
            step_height: 1.0,
            step_period: 1.0,
            start_time: -1e308,
            output,
        };
        assert_eq!(
            cancel_overflow.eval(&SimulationContext::new(1e308, 0.01, 0.0, 1e308)),
            1e308
        );
    }
}
