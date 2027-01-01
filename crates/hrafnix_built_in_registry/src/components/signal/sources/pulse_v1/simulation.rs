//! Simulation implementation for `signal::pulse` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul, Sub};

/// Outputs `base_value + amplitude` for `start_time <= t < stop_time`, else `base_value`.
#[derive(Debug)]
struct PulseSource {
    /// Baseline output outside the pulse window.
    base_value: f64,
    /// Pulse amplitude added during the pulse window.
    amplitude: f64,
    /// Pulse start time (`s`).
    start_time: f64,
    /// Pulse stop time (`s`).
    stop_time: f64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl PulseSource {
    /// Evaluates the pulse signal at `context.time()` using bounded on-grid boundary matching.
    fn eval(&self, context: &SimulationContext) -> f64 {
        let width = self.stop_time.sub(self.start_time);
        if width <= 0.0 {
            return self.base_value;
        }
        let half_width = width.mul(0.5);
        let at_or_after_start = context.time() >= self.start_time
            || (context.is_on_grid_match(self.start_time)
                && self.start_time.sub(context.time()) <= half_width);
        let at_or_after_stop = context.time() >= self.stop_time
            || (context.is_on_grid_match(self.stop_time)
                && self.stop_time.sub(context.time()) <= half_width);
        if at_or_after_start && !at_or_after_stop {
            self.base_value.add(self.amplitude)
        } else {
            self.base_value
        }
    }
}

impl SignalComponent for PulseSource {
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

/// Constructs a [`SimulationComponent`] for `signal::pulse` v1.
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
    Ok(SimulationComponent::from_signal(PulseSource {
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
    fn stop_time_boundary_is_exclusive() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let pulse = PulseSource {
            base_value: 1.0,
            amplitude: 2.0,
            start_time: 0.1,
            stop_time: 0.2,
            output,
        };
        let ctx = |t| SimulationContext::new(t, 0.01, 0.0, 0.5);
        assert_eq!(pulse.eval(&ctx(0.09)), 1.0);
        assert_eq!(pulse.eval(&ctx(0.1)), 3.0);
        assert_eq!(pulse.eval(&ctx(0.19)), 3.0);
        assert_eq!(pulse.eval(&ctx(0.2)), 1.0);

        // Engine-generated grid time at step 11 with dt = 0.03 is 0.32999999999999996.
        let grid_pulse = PulseSource {
            base_value: 1.0,
            amplitude: 2.0,
            start_time: 0.09,
            stop_time: 0.33,
            output,
        };
        let grid_ctx = |step: u32| {
            let t = f64::from(step).mul_add(0.03, 0.0);
            SimulationContext::new(t, 0.03, 0.0, 0.6)
        };
        assert_eq!(grid_pulse.eval(&grid_ctx(2)), 1.0);
        assert_eq!(grid_pulse.eval(&grid_ctx(3)), 3.0);
        assert_eq!(grid_pulse.eval(&grid_ctx(10)), 3.0);
        assert_eq!(grid_pulse.eval(&grid_ctx(11)), 1.0);

        // Positive-width narrow pulse must stay high at its exact onset.
        let narrow = PulseSource {
            base_value: 1.0,
            amplitude: 2.0,
            start_time: 1.0,
            stop_time: 1.0_f64.add(1e-14),
            output,
        };
        assert_eq!(
            narrow.eval(&SimulationContext::new(1.0, 0.01, 0.0, 2.0)),
            3.0
        );

        // Future pulse starting just after initialization time must stay low at t = start_time.
        let start = 1e12_f64;
        let future_pulse = PulseSource {
            base_value: 1.0,
            amplitude: 2.0,
            start_time: start.add(0.000_244_140_625),
            stop_time: start.add(0.01),
            output,
        };
        assert_eq!(
            future_pulse.eval(&SimulationContext::new(start, 0.01, start, start.add(1.0))),
            1.0
        );
    }
}
