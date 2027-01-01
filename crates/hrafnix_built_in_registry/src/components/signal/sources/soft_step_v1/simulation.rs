//! Simulation implementation for `signal::soft_step` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Smooth sigmoidal step centered at `step_time` with transition `time_constant`.
#[derive(Debug)]
struct SoftStepSource {
    /// Baseline value before the step.
    base_value: f64,
    /// Total step amplitude.
    amplitude: f64,
    /// Center time of the smooth step (`s`).
    step_time: f64,
    /// Transition time constant (`s`).
    time_constant: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SoftStepSource {
    /// Evaluates the smooth step at `context.time()`, preserving on-grid midpoints.
    fn eval(&self, context: &SimulationContext) -> f64 {
        if self.time_constant <= 0.0 {
            return if context.is_at_or_after(self.step_time) {
                self.base_value.add(self.amplitude)
            } else {
                self.base_value
            };
        }
        if context.is_on_grid_match(self.step_time) {
            return self.base_value.add(self.amplitude.mul(0.5));
        }
        let time = context.time();
        let diff = time.sub(self.step_time);
        let normalized = if diff.is_finite() {
            diff.div(self.time_constant)
        } else {
            // `time - step_time` overflowed `f64::MAX`; divide each term before subtracting.
            time.div(self.time_constant)
                .sub(self.step_time.div(self.time_constant))
        };
        let x = normalized.mul(4.0);
        let frac = if x >= 0.0 {
            1.0_f64.div(1.0_f64.add(libm::exp(x.neg())))
        } else {
            let exp_x = libm::exp(x);
            exp_x.div(1.0_f64.add(exp_x))
        };
        self.base_value.add(self.amplitude.mul(frac))
    }
}

impl SignalComponent for SoftStepSource {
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

/// Constructs a [`SimulationComponent`] for `signal::soft_step` v1.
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
    let step_time = extract_number(parameters, "p_step_time")?;
    let time_constant = extract_number(parameters, "p_time_constant")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SoftStepSource {
        base_value,
        amplitude,
        step_time,
        time_constant,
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
    fn normalizes_before_doubling_and_handles_overflowing_elapsed_time() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let soft_step = SoftStepSource {
            base_value: 0.0,
            amplitude: 1.0,
            step_time: -1e308,
            time_constant: 1e308,
            output,
        };
        let at_zero = soft_step.eval(&SimulationContext::new(0.0, 0.01, 0.0, 1.0));
        let expected_zero = 0.5_f64.mul(1.0_f64.add(libm::tanh(2.0)));
        assert!(at_zero.sub(expected_zero).abs() < 1e-12);

        let at_extreme = soft_step.eval(&SimulationContext::new(1e308, 0.01, 0.0, 1e308));
        let expected_extreme = 0.5_f64.mul(1.0_f64.add(libm::tanh(4.0)));
        assert!(at_extreme.sub(expected_extreme).abs() < 1e-12);

        // On-grid centers rounded above (3 * 0.1) or below (11 * 0.03) preserve the exact midpoint.
        let fast_above = SoftStepSource {
            base_value: 0.0,
            amplitude: 1.0,
            step_time: 0.3,
            time_constant: 1e-18,
            output,
        };
        let t3 = 3.0_f64.mul_add(0.1, 0.0);
        assert_eq!(
            fast_above.eval(&SimulationContext::new(t3, 0.1, 0.0, 1.0)),
            0.5
        );

        let fast_below = SoftStepSource {
            base_value: 0.0,
            amplitude: 1.0,
            step_time: 0.33,
            time_constant: 1e-18,
            output,
        };
        let t11 = 11.0_f64.mul_add(0.03, 0.0);
        assert_eq!(
            fast_below.eval(&SimulationContext::new(t11, 0.03, 0.0, 1.0)),
            0.5
        );

        // Large-amplitude negative tail must not suffer `1 + tanh(-20) == 0` cancellation.
        let scaled_tail = SoftStepSource {
            base_value: 0.0,
            amplitude: 1e18,
            step_time: 10.0,
            time_constant: 1.0,
            output,
        };
        let tail_val = scaled_tail.eval(&SimulationContext::new(0.0, 0.01, 0.0, 20.0));
        let expected_tail = 1e18_f64
            .mul(libm::exp(-40.0))
            .div(1.0_f64.add(libm::exp(-40.0)));
        assert!(tail_val.sub(expected_tail).abs() < 1e-9);
    }
}
