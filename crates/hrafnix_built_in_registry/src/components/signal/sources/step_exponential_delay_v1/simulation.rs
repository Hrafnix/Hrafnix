//! Simulation implementation for `signal::step_exponential_delay` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Exponentially decaying step: `base_value + amplitude * exp(-(t - step_time) / tau)`.
#[derive(Debug)]
struct StepExponentialDelaySource {
    /// Baseline value before `step_time` and approached as `t -> infinity`.
    base_value: f64,
    /// Initial step amplitude added at `step_time`.
    amplitude: f64,
    /// Exponential time constant `tau` (`s`).
    time_constant: f64,
    /// Step start time (`s`).
    step_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl StepExponentialDelaySource {
    /// Evaluates the exponentially decaying step at `context.time()` using bounded onset tolerance.
    fn eval(&self, context: &SimulationContext) -> f64 {
        if !context.is_at_or_after(self.step_time) {
            return self.base_value;
        }
        let elapsed = if context.is_on_grid_match(self.step_time) {
            0.0
        } else {
            context.time().sub(self.step_time).max(0.0)
        };
        if self.time_constant <= 0.0 {
            return if elapsed <= 0.0 {
                self.base_value.add(self.amplitude)
            } else {
                self.base_value
            };
        }
        let normalized = if elapsed.is_finite() {
            elapsed.div(self.time_constant)
        } else {
            context
                .time()
                .div(self.time_constant)
                .sub(self.step_time.div(self.time_constant))
        };
        let decay = libm::exp(normalized.neg());
        self.base_value.add(self.amplitude.mul(decay))
    }
}

impl SignalComponent for StepExponentialDelaySource {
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

/// Constructs a [`SimulationComponent`] for `signal::step_exponential_delay` v1.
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
    let time_constant = extract_number(parameters, "p_time_constant")?;
    let step_time = extract_number(parameters, "p_step_time")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(
        StepExponentialDelaySource {
            base_value,
            amplitude,
            time_constant,
            step_time,
            output,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::float_cmp)]
    fn jumps_by_amplitude_and_decays_to_base_value() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let source = StepExponentialDelaySource {
            base_value: 2.0,
            amplitude: 5.0,
            time_constant: 1.0,
            step_time: 1.0,
            output,
        };
        let ctx = |t| SimulationContext::new(t, 0.01, 0.0, 100.0);
        assert_eq!(source.eval(&ctx(0.5)), 2.0);
        assert_eq!(source.eval(&ctx(1.0)), 7.0);
        let after_one_tau = source.eval(&ctx(2.0));
        assert!(
            after_one_tau
                .sub(2.0_f64.add(5.0_f64.mul(libm::exp(-1.0))))
                .abs()
                < 1e-12
        );
        assert!(source.eval(&ctx(100.0)).sub(2.0).abs() < 1e-12);

        // Rounded grid time at step 11 (dt = 0.03 -> 0.32999999999999996) preserves the onset peak.
        let grid_source = StepExponentialDelaySource {
            base_value: 2.0,
            amplitude: 5.0,
            time_constant: 0.1,
            step_time: 0.33,
            output,
        };
        let t11 = 11.0_f64.mul_add(0.03, 0.0);
        assert_eq!(
            grid_source.eval(&SimulationContext::new(t11, 0.03, 0.0, 1.0)),
            7.0
        );

        // Overflowing elapsed time divides endpoints before subtracting -> exp(-2).
        let wide_elapsed = StepExponentialDelaySource {
            base_value: 2.0,
            amplitude: 5.0,
            time_constant: 1e308,
            step_time: -1e308,
            output,
        };
        let expected = 2.0_f64.add(5.0_f64.mul(libm::exp(-2.0)));
        assert!(
            wide_elapsed
                .eval(&SimulationContext::new(1e308, 0.01, 0.0, 1e308))
                .sub(expected)
                .abs()
                < 1e-12
        );

        // Above-boundary rounded on-grid onset (dt = 0.1, step 3 -> 0.30000000000000004) preserves peak.
        let fast_decay = StepExponentialDelaySource {
            base_value: 2.0,
            amplitude: 5.0,
            time_constant: 1e-18,
            step_time: 0.3,
            output,
        };
        let t3 = 3.0_f64.mul_add(0.1, 0.0);
        assert_eq!(
            fast_decay.eval(&SimulationContext::new(t3, 0.1, 0.0, 1.0)),
            7.0
        );
    }
}
