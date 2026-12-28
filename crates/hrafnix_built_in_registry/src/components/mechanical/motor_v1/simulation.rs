//! TLM C-type simulation implementation for `mechanical::motor` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// PID speed-controlled rotational mechanical motor emitting torque wave `c` onto `mechanical`.
#[derive(Debug)]
struct RotationalMotor {
    /// Proportional gain `Kp`.
    kp: f64,
    /// Integral gain `Ki`.
    ki: f64,
    /// Derivative gain `Kd`.
    kd: f64,
    /// Accumulated integral torque term.
    integral: f64,
    /// Previous speed error (`rad/s`).
    prev_err: f64,
    /// Bound `omega_ref` signal input.
    omega_ref: Option<PortHandle>,
    /// Bound `mechanical` rotational port.
    mechanical: Option<PortHandle>,
}

impl CComponent for RotationalMotor {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let omega_ref = ports.port("omega_ref")?;
        let mechanical = ports.port("mechanical")?;
        self.omega_ref = Some(omega_ref);
        self.mechanical = Some(mechanical);

        let w_ref = ports.signal_scalar(omega_ref)?;
        let w = ports.rotational_mechanical(mechanical)?.angular_velocity;
        self.prev_err = w_ref.sub(w);
        self.integral = 0.0;
        let tau = self.kp.mul(self.prev_err);
        let node = ports.rotational_mechanical_mut(mechanical)?;
        node.wave_variable = tau;
        node.char_impedance = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let omega_ref = match self.omega_ref {
            Some(handle) => handle,
            None => ports.port("omega_ref")?,
        };
        let mechanical = match self.mechanical {
            Some(handle) => handle,
            None => ports.port("mechanical")?,
        };

        let w_ref = ports.signal_scalar(omega_ref)?;
        let w = ports.rotational_mechanical(mechanical)?.angular_velocity;
        let err = w_ref.sub(w);
        let dt = context.time_step();
        self.integral = self
            .integral
            .add(0.5_f64.mul(dt).mul(self.ki).mul(err.add(self.prev_err)));
        let deriv = if dt > 0.0 {
            err.sub(self.prev_err).div(dt)
        } else {
            0.0
        };
        let tau = self
            .kp
            .mul(err)
            .add(self.integral)
            .add(self.kd.mul(deriv));
        self.prev_err = err;

        let node = ports.rotational_mechanical_mut(mechanical)?;
        node.wave_variable = tau;
        node.char_impedance = 0.0;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `mechanical::motor` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let kp = extract_number(parameters, "p_proportional_gain")?;
    let ki = extract_number(parameters, "p_integral_gain")?;
    let kd = extract_number(parameters, "p_derivative_gain")?;
    Ok(SimulationComponent::from_c(RotationalMotor {
        kp,
        ki,
        kd,
        integral: 0.0,
        prev_err: 0.0,
        omega_ref: None,
        mechanical: None,
    }))
}
