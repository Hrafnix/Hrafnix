//! TLM Q-type simulation implementation for `hydraulic::pressure_compensating_valve` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Pressure-controlled hydraulic valve with first-order spool dynamics and turbulent flow.
#[derive(Debug)]
struct PressureCompensatingValve {
    /// Reference cracking/set pressure (`Pa`).
    ref_pressure: f64,
    /// Spool response time constant (`s`).
    time_constant: f64,
    /// Proportional regulation band / hysteresis pressure (`Pa`).
    hysteresis: f64,
    /// Nominal turbulent flow coefficient `Ks` at full opening (`m^3 / (s * sqrt(Pa))`).
    ks_max: f64,
    /// Normalized spool opening in `[0, 1]`.
    spool: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `position` signal output.
    pos_port: PortHandle,
    /// Bound `open` pilot port.
    open_port: PortHandle,
    /// Bound `close` pilot port.
    close_port: PortHandle,
}

impl QComponent for PressureCompensatingValve {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let pos = self.pos_port;
        self.spool = 0.0;
        ports.set_signal_scalar(pos, self.spool)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let pos_port = self.pos_port;

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let open_port = self.open_port;
        let close_port = self.close_port;
        let p_open = ports.hydraulic(open_port)?.wave_variable;
        let p_close = ports.hydraulic(close_port)?.wave_variable;
        ports.hydraulic_mut(open_port)?.flow = 0.0;
        ports.hydraulic_mut(open_port)?.pressure = p_open.max(0.0);
        ports.hydraulic_mut(close_port)?.flow = 0.0;
        ports.hydraulic_mut(close_port)?.pressure = p_close.max(0.0);

        let target = p_open
            .add(self.ref_pressure)
            .sub(p_close)
            .div(self.hysteresis.max(1e3))
            .clamp(0.0, 1.0);
        let tau = self.time_constant.max(context.time_step());
        let step_alpha = context.time_step().div(tau).clamp(0.0, 1.0);
        self.spool = self
            .spool
            .add(step_alpha.mul(target.sub(self.spool)))
            .clamp(0.0, 1.0);

        let ks = self.ks_max.mul(self.spool);
        let half = ks.mul(z1.add(z2)).mul(0.5);
        let quad = half.mul(half);
        let q2 = if c1 > c2 {
            ks.mul(libm::sqrt(c1.sub(c2).add(quad)).sub(half))
        } else {
            ks.mul(half.sub(libm::sqrt(c2.sub(c1).add(quad))))
        };
        let q1 = q2.neg();
        let p1 = c1.add(z1.mul(q1)).max(0.0);
        let p2 = c2.add(z2.mul(q2)).max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.pressure = p1;
        a.flow = q1;

        let b = ports.hydraulic_mut(port_b)?;
        b.pressure = p2;
        b.flow = q2;

        ports.set_signal_scalar(pos_port, self.spool)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::pressure_compensating_valve` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let ref_pressure = extract_number(parameters, "p_reference_pressure")?;
    let time_constant = extract_number(parameters, "p_time_constant")?;
    let hysteresis = extract_number(parameters, "p_hysteresis_pressure")?;
    let nominal_flow = extract_number(parameters, "p_nominal_flow")?;
    // Nominal flow defined at standard 1 MPa drop: Ks = Q_nom / sqrt(1e6).
    let ks_max = nominal_flow.div(1_000.0);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let pos_port = ports.port("position")?;
    let open_port = ports.port("open")?;
    let close_port = ports.port("close")?;
    Ok(SimulationComponent::from_q(PressureCompensatingValve {
        ref_pressure,
        time_constant,
        hysteresis,
        ks_max,
        spool: 0.0,
        port_a,
        port_b,
        pos_port,
        open_port,
        close_port,
    }))
}
