//! Simulation implementation for `signal::pi_lead` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// PI controller with lead compensation and output saturation limits.
#[derive(Debug)]
struct PiLeadController {
    /// Proportional gain `Kp`.
    kp: f64,
    /// Integral gain `Ki`.
    ki: f64,
    /// Lead break frequency (`rad/s`).
    lead_freq: f64,
    /// Minimum output limit.
    u_min: f64,
    /// Maximum output limit.
    u_max: f64,
    /// Accumulated integral term.
    integral: f64,
    /// Previous error sample.
    prev_err: f64,
    /// Previous filtered derivative / lead term.
    prev_lead: f64,
    /// Bound `yref` input port.
    yref: PortHandle,
    /// Bound `y` input port.
    y: PortHandle,
    /// Bound `u` output port.
    u: PortHandle,
}

impl SignalComponent for PiLeadController {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let yref = self.yref;
        let y = self.y;
        let u = self.u;

        let err = ports.signal_scalar(yref)?.sub(ports.signal_scalar(y)?);
        self.integral = 0.0;
        self.prev_err = err;
        self.prev_lead = 0.0;
        let out = self.kp.mul(err).clamp(self.u_min, self.u_max);
        ports.set_signal_scalar(u, out)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let yref = self.yref;
        let y = self.y;
        let u_port = self.u;

        let err = ports.signal_scalar(yref)?.sub(ports.signal_scalar(y)?);
        let dt = context.time_step();
        let half_dt = 0.5_f64.mul(dt);

        // Filtered lead derivative term: (s / (s / w_lead + 1)) * err via bilinear transform.
        let lead = if self.lead_freq > 0.0 && dt > 0.0 {
            let k = 2.0_f64.div(dt);
            let denom = self.lead_freq.add(k);
            let numer = k
                .mul(err.sub(self.prev_err))
                .sub(self.lead_freq.sub(k).mul(self.prev_lead));
            numer.div(denom)
        } else {
            0.0
        };

        let candidate_integral = self
            .integral
            .add(half_dt.mul(self.ki).mul(err.add(self.prev_err)));
        let raw_u = self.kp.mul(err.add(lead)).add(candidate_integral);
        let clamped_u = if (raw_u > self.u_max && err > 0.0) || (raw_u < self.u_min && err < 0.0) {
            raw_u.clamp(self.u_min, self.u_max)
        } else {
            self.integral = candidate_integral.clamp(self.u_min, self.u_max);
            raw_u.clamp(self.u_min, self.u_max)
        };

        self.prev_err = err;
        self.prev_lead = lead;
        ports.set_signal_scalar(u_port, clamped_u)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::pi_lead` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let kp = extract_number(parameters, "p_proportional_gain")?;
    let ki = extract_number(parameters, "p_integral_gain")?;
    let lead_freq = extract_number(parameters, "p_lead_frequency")?;
    let u_min = extract_number(parameters, "p_minimum_output")?;
    let u_max = extract_number(parameters, "p_maximum_output")?;
    let yref = ports.port("yref")?;
    let y = ports.port("y")?;
    let u = ports.port("u")?;
    Ok(SimulationComponent::from_signal(PiLeadController {
        kp,
        ki,
        lead_freq,
        u_min,
        u_max,
        integral: 0.0,
        prev_err: 0.0,
        prev_lead: 0.0,
        yref,
        y,
        u,
    }))
}
