//! TLM Q-type simulation implementation for `hydraulic::directional_valve_22` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Evaluates TLM-coupled turbulent orifice flow from port 1 to port 2.
fn turb_flow(ks: f64, c1: f64, c2: f64, z1: f64, z2: f64) -> f64 {
    if ks <= 0.0 {
        return 0.0;
    }
    let half = ks.mul(z1.add(z2)).mul(0.5);
    let quad = half.mul(half);
    if c1 > c2 {
        ks.mul(libm::sqrt(c1.sub(c2).add(quad)).sub(half))
    } else {
        ks.mul(half.sub(libm::sqrt(c2.sub(c1).add(quad))))
    }
}

/// Hydraulic spool valve with second-order spool dynamics and turbulent orifice flow paths.
#[derive(Debug)]
struct DirectionalValve22 {
    /// Turbulent flow coefficient per meter of spool opening `Cq * pi * d * sqrt(2 / rho)`.
    ks_per_meter: f64,
    /// Maximum spool stroke (`m`).
    max_opening: f64,
    /// Spool natural angular frequency `omega_n` (`rad/s`).
    omega_n: f64,
    /// Spool damping ratio `zeta`.
    zeta: f64,
    /// Current spool position (`m`).
    spool: f64,
    /// Current spool velocity (`m/s`).
    spool_vel: f64,
    /// Bound hydraulic port `a`.
    port_a: PortHandle,
    /// Bound hydraulic port `b`.
    port_b: PortHandle,
    /// Bound `input` control signal port.
    input_port: PortHandle,
    /// Bound `position` spool position output port.
    pos_port: PortHandle,
}

impl QComponent for DirectionalValve22 {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input_port = self.input_port;
        let pos_port = self.pos_port;
        self.spool = ports
            .signal_scalar(input_port)?
            .clamp(0.0, self.max_opening);
        self.spool_vel = 0.0;
        ports.set_signal_scalar(pos_port, self.spool)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let input_port = self.input_port;
        let pos_port = self.pos_port;

        let target = ports
            .signal_scalar(input_port)?
            .clamp(0.0, self.max_opening);
        let dt = context.time_step();
        let wn2 = self.omega_n.mul(self.omega_n);
        let damp = 2.0_f64.mul(self.zeta).mul(self.omega_n);
        // Semi-implicit Euler on 2nd-order spool dynamics: v' = wn^2*(u - x) - 2*zeta*wn*v.
        let denom = 1.0_f64.add(dt.mul(damp)).add(dt.mul(dt).mul(wn2));
        let v_new = self
            .spool_vel
            .add(dt.mul(wn2).mul(target.sub(self.spool)))
            .div(denom);
        let x_new = self.spool.add(dt.mul(v_new)).clamp(0.0, self.max_opening);
        self.spool = x_new;
        self.spool_vel = v_new;

        let (c0, z0) = {
            let n = ports.hydraulic(port_a)?;
            (n.wave_variable, n.char_impedance)
        };
        let (c1, z1) = {
            let n = ports.hydraulic(port_b)?;
            (n.wave_variable, n.char_impedance)
        };
        let ks = self.ks_per_meter.mul(self.spool.max(0.0));
        let q = turb_flow(ks, c0, c1, z0, z1);
        let n0 = ports.hydraulic_mut(port_a)?;
        n0.flow = q.neg();
        n0.pressure = c0.add(z0.mul(n0.flow)).max(0.0);
        let n1 = ports.hydraulic_mut(port_b)?;
        n1.flow = q;
        n1.pressure = c1.add(z1.mul(q)).max(0.0);

        ports.set_signal_scalar(pos_port, self.spool)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::directional_valve_22` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let cq = extract_number(parameters, "p_flow_coefficient")?;
    let rho = extract_number(parameters, "p_oil_density")?;
    let d = extract_number(parameters, "p_spool_diameter")?;
    let max_opening = extract_number(parameters, "p_maximum_opening")?;
    let omega_n = extract_number(parameters, "p_natural_frequency")?;
    let zeta = extract_number(parameters, "p_damping_ratio")?;

    let ks_per_meter = cq
        .mul(std::f64::consts::PI)
        .mul(d)
        .mul(libm::sqrt(2.0_f64.div(rho.max(1.0))));
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let input_port = ports.port("input")?;
    let pos_port = ports.port("position")?;
    Ok(SimulationComponent::from_q(DirectionalValve22 {
        ks_per_meter,
        max_opening,
        omega_n,
        zeta,
        spool: 0.0,
        spool_vel: 0.0,
        port_a,
        port_b,
        input_port,
        pos_port,
    }))
}
