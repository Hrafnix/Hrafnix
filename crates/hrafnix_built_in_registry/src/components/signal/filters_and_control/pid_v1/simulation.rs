//! Simulation implementation for `signal::pid` v1 (PID controller with anti-windup).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Mul, Sub};

/// PID controller with output clamping and conditional-integration anti-windup.
#[derive(Debug)]
struct PidController {
    /// Proportional gain `Kp`.
    kp: f64,
    /// Integral gain `Ki`.
    ki: f64,
    /// Derivative gain `Kd`.
    kd: f64,
    /// Minimum output limit `u_min`.
    u_min: f64,
    /// Maximum output limit `u_max`.
    u_max: f64,
    /// Accumulated integral term `u_I`.
    integral: f64,
    /// Previous anti-windup limited error `I_err`.
    prev_ierr: f64,
    /// Bound `yref` input port.
    yref: PortHandle,
    /// Bound `y` input port.
    y: PortHandle,
    /// Bound `dy` input port.
    dy: PortHandle,
    /// Bound `u` output port.
    u: PortHandle,
    /// Bound `ierr` output port.
    ierr: PortHandle,
    /// Bound `ui` output port.
    ui: PortHandle,
}

impl SignalComponent for PidController {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let yref = self.yref;
        let y = self.y;
        let dy = self.dy;
        let u = self.u;
        let ierr = self.ierr;
        let ui = self.ui;

        let err = ports.signal_scalar(yref)?.sub(ports.signal_scalar(y)?);
        let deriv = ports.signal_scalar(dy)?;
        self.integral = 0.0;
        let raw_u = self.kp.mul(err).sub(self.kd.mul(deriv));
        let clamped_u = raw_u.clamp(self.u_min, self.u_max);
        let limited_err = if (raw_u > self.u_max && err > 0.0) || (raw_u < self.u_min && err < 0.0)
        {
            0.0
        } else {
            err
        };
        self.prev_ierr = limited_err;

        ports.set_signal_scalar(u, clamped_u)?;
        ports.set_signal_scalar(ierr, limited_err)?;
        ports.set_signal_scalar(ui, self.integral)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let yref = self.yref;
        let y = self.y;
        let dy = self.dy;
        let u_port = self.u;
        let ierr_port = self.ierr;
        let integral_out = self.ui;

        let err = ports.signal_scalar(yref)?.sub(ports.signal_scalar(y)?);
        let deriv = ports.signal_scalar(dy)?;

        let half_dt = 0.5_f64.mul(context.time_step());
        let candidate_integral = self
            .integral
            .add(half_dt.mul(self.ki).mul(err.add(self.prev_ierr)));
        let raw_u = self
            .kp
            .mul(err)
            .add(candidate_integral)
            .sub(self.kd.mul(deriv));

        let (clamped_u, limited_err) = if raw_u > self.u_max && err > 0.0 {
            (self.u_max, 0.0)
        } else if raw_u < self.u_min && err < 0.0 {
            (self.u_min, 0.0)
        } else {
            self.integral = candidate_integral.clamp(self.u_min, self.u_max);
            (raw_u.clamp(self.u_min, self.u_max), err)
        };
        self.prev_ierr = limited_err;

        ports.set_signal_scalar(u_port, clamped_u)?;
        ports.set_signal_scalar(ierr_port, limited_err)?;
        ports.set_signal_scalar(integral_out, self.integral)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::pid` v1.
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
    let kd = extract_number(parameters, "p_derivative_gain")?;
    let u_min = extract_number(parameters, "p_minimum_output")?;
    let u_max = extract_number(parameters, "p_maximum_output")?;
    let yref = ports.port("yref")?;
    let y = ports.port("y")?;
    let dy = ports.port("dy")?;
    let u = ports.port("u")?;
    let ierr = ports.port("ierr")?;
    let ui = ports.port("ui")?;
    Ok(SimulationComponent::from_signal(PidController {
        kp,
        ki,
        kd,
        u_min,
        u_max,
        integral: 0.0,
        prev_ierr: 0.0,
        yref,
        y,
        dy,
        u,
        ierr,
        ui,
    }))
}
