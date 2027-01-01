//! TLM Q-type simulation implementation for `hydraulic::open_center_valve` v1.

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
struct OpenCenterValve {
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
    /// Bound hydraulic port `p`.
    port_p: PortHandle,
    /// Bound hydraulic port `t`.
    port_t: PortHandle,
    /// Bound hydraulic port `c1`.
    port_c1: PortHandle,
    /// Bound hydraulic port `a`.
    port_a: PortHandle,
    /// Bound hydraulic port `b`.
    port_b: PortHandle,
    /// Bound hydraulic port `c2`.
    port_c2: PortHandle,
    /// Bound `input` control signal port.
    input_port: PortHandle,
    /// Bound `position` spool position output port.
    pos_port: PortHandle,
}

impl QComponent for OpenCenterValve {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input_port = self.input_port;
        let pos_port = self.pos_port;
        self.spool = ports
            .signal_scalar(input_port)?
            .clamp(self.max_opening.neg(), self.max_opening);
        self.spool_vel = 0.0;
        ports.set_signal_scalar(pos_port, self.spool)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_p = self.port_p;
        let port_t = self.port_t;
        let port_c1 = self.port_c1;
        let port_a = self.port_a;
        let port_b = self.port_b;
        let port_c2 = self.port_c2;
        let input_port = self.input_port;
        let pos_port = self.pos_port;

        let target = ports
            .signal_scalar(input_port)?
            .clamp(self.max_opening.neg(), self.max_opening);
        let dt = context.time_step();
        let wn2 = self.omega_n.mul(self.omega_n);
        let damp = 2.0_f64.mul(self.zeta).mul(self.omega_n);
        // Semi-implicit Euler on 2nd-order spool dynamics: v' = wn^2*(u - x) - 2*zeta*wn*v.
        let denom = 1.0_f64.add(dt.mul(damp)).add(dt.mul(dt).mul(wn2));
        let v_new = self
            .spool_vel
            .add(dt.mul(wn2).mul(target.sub(self.spool)))
            .div(denom);
        let x_new = self
            .spool
            .add(dt.mul(v_new))
            .clamp(self.max_opening.neg(), self.max_opening);
        self.spool = x_new;
        self.spool_vel = v_new;

        let (cp, zp) = {
            let n = ports.hydraulic(port_p)?;
            (n.wave_variable, n.char_impedance)
        };
        let (ct, zt) = {
            let n = ports.hydraulic(port_t)?;
            (n.wave_variable, n.char_impedance)
        };
        let (ca, za) = {
            let n = ports.hydraulic(port_a)?;
            (n.wave_variable, n.char_impedance)
        };
        let (cb, zb) = {
            let n = ports.hydraulic(port_b)?;
            (n.wave_variable, n.char_impedance)
        };
        let pos_open = self.spool.max(0.0);
        let neg_open = self.spool.neg().max(0.0);
        let pa_supply = turb_flow(self.ks_per_meter.mul(pos_open), cp, ca, zp, za);
        let bt_return = turb_flow(self.ks_per_meter.mul(pos_open), cb, ct, zb, zt);
        let pb_branch = turb_flow(self.ks_per_meter.mul(neg_open), cp, cb, zp, zb);
        let at_drain = turb_flow(self.ks_per_meter.mul(neg_open), ca, ct, za, zt);
        let qp = pa_supply.add(pb_branch).neg();
        let qt = bt_return.add(at_drain);
        let qa = pa_supply.sub(at_drain);
        let qb = pb_branch.sub(bt_return);
        let np = ports.hydraulic_mut(port_p)?;
        np.flow = qp;
        np.pressure = cp.add(zp.mul(qp)).max(0.0);
        let nt = ports.hydraulic_mut(port_t)?;
        nt.flow = qt;
        nt.pressure = ct.add(zt.mul(qt)).max(0.0);
        let na = ports.hydraulic_mut(port_a)?;
        na.flow = qa;
        na.pressure = ca.add(za.mul(qa)).max(0.0);
        let nb = ports.hydraulic_mut(port_b)?;
        nb.flow = qb;
        nb.pressure = cb.add(zb.mul(qb)).max(0.0);
        let (cc1, zc1) = {
            let n = ports.hydraulic(port_c1)?;
            (n.wave_variable, n.char_impedance)
        };
        let (cc2, zc2) = {
            let n = ports.hydraulic(port_c2)?;
            (n.wave_variable, n.char_impedance)
        };
        let center_open = self.max_opening.sub(self.spool.abs()).max(0.0);
        let q_c = turb_flow(self.ks_per_meter.mul(center_open), cc1, cc2, zc1, zc2);
        let nc1 = ports.hydraulic_mut(port_c1)?;
        nc1.flow = q_c.neg();
        nc1.pressure = cc1.add(zc1.mul(nc1.flow)).max(0.0);
        let nc2 = ports.hydraulic_mut(port_c2)?;
        nc2.flow = q_c;
        nc2.pressure = cc2.add(zc2.mul(q_c)).max(0.0);

        ports.set_signal_scalar(pos_port, self.spool)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::open_center_valve` v1.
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
    let port_p = ports.port("p")?;
    let port_t = ports.port("t")?;
    let port_c1 = ports.port("c1")?;
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let port_c2 = ports.port("c2")?;
    let input_port = ports.port("input")?;
    let pos_port = ports.port("position")?;
    Ok(SimulationComponent::from_q(OpenCenterValve {
        ks_per_meter,
        max_opening,
        omega_n,
        zeta,
        spool: 0.0,
        spool_vel: 0.0,
        port_p,
        port_t,
        port_c1,
        port_a,
        port_b,
        port_c2,
        input_port,
        pos_port,
    }))
}
