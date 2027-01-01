//! TLM Q-type simulation implementation for `hydraulic::pressure_controlled_pump` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Pressure-compensated (load-sensing) pump regulating outlet `b` to `reference + p_diff`.
#[derive(Debug)]
struct PressureControlledPump {
    /// Maximum pump flow (`m^3/s`).
    max_flow: f64,
    /// Target pressure margin above reference (`Pa`).
    pressure_diff: f64,
    /// Internal leakage coefficient (`m^3 / (s * Pa)`).
    leakage: f64,
    /// Swashplate response time constant (`s`).
    time_constant: f64,
    /// Current normalized displacement setting in `[0, 1]`.
    setting: f64,
    /// Bound inlet port `a`.
    port_a: PortHandle,
    /// Bound outlet port `b`.
    port_b: PortHandle,
    /// Bound `reference` pressure port.
    ref_port: PortHandle,
}

impl QComponent for PressureControlledPump {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.setting = 0.0;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let ref_port = self.ref_port;

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let p_ref = ports.hydraulic(ref_port)?.wave_variable;

        let p_target = p_ref.add(self.pressure_diff);
        let p_err = p_target.sub(c2);
        let target_setting = if self.pressure_diff > 0.0 {
            p_err.div(self.pressure_diff).clamp(0.0, 1.0)
        } else {
            f64::from(u8::from(p_err > 0.0))
        };
        let tau = self.time_constant.max(context.time_step());
        let alpha = context.time_step().div(tau).clamp(0.0, 1.0);
        self.setting = self
            .setting
            .add(alpha.mul(target_setting.sub(self.setting)))
            .clamp(0.0, 1.0);

        let q_ideal = self.max_flow.mul(self.setting);
        let q2 = q_ideal
            .add(self.leakage.mul(c1.sub(c2)))
            .div(1.0_f64.add(self.leakage.mul(z1.add(z2))));
        let q1 = q2.neg();
        let p1 = c1.add(z1.mul(q1)).max(0.0);
        let p2 = c2.add(z2.mul(q2)).max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;

        let r = ports.hydraulic_mut(ref_port)?;
        r.flow = 0.0;
        r.pressure = p_ref.max(0.0);
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::pressure_controlled_pump` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let _omega = extract_number(parameters, "p_angular_velocity")?;
    let max_flow = extract_number(parameters, "p_maximum_flow")?;
    let pressure_diff = extract_number(parameters, "p_pressure_differential")?;
    let leakage = extract_number(parameters, "p_leakage_coefficient")?;
    let time_constant = extract_number(parameters, "p_time_constant")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let ref_port = ports.port("reference")?;
    Ok(SimulationComponent::from_q(PressureControlledPump {
        max_flow,
        pressure_diff,
        leakage,
        time_constant,
        setting: 0.0,
        port_a,
        port_b,
        ref_port,
    }))
}
