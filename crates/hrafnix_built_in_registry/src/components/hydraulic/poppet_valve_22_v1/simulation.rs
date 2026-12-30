//! TLM Q-type simulation implementation for `hydraulic::poppet_valve_22` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// 2/2 cartridge poppet valve with spring preload and hydraulic control port.
#[derive(Debug)]
struct PoppetValve22 {
    /// Flow gain per meter of poppet lift `Cq * pi * d * sqrt(2 / rho)`.
    ks_per_meter: f64,
    /// Poppet cross-sectional area (`m^2`).
    poppet_area: f64,
    /// Spring stiffness (`N/m`).
    stiffness: f64,
    /// Spring preload force (`N`).
    preload_force: f64,
    /// Maximum poppet lift (`m`).
    max_opening: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
    /// Bound `control` port.
    control: PortHandle,
    /// Bound `position` signal output.
    pos_port: PortHandle,
}

impl QComponent for PoppetValve22 {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let pos = self.pos_port;
        ports.set_signal_scalar(pos, 0.0)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;
        let control = self.control;
        let pos_port = self.pos_port;

        let (c1, z1) = {
            let a = ports.hydraulic(port_a)?;
            (a.wave_variable, a.char_impedance)
        };
        let (c2, z2) = {
            let b = ports.hydraulic(port_b)?;
            (b.wave_variable, b.char_impedance)
        };
        let c_ctrl = ports.hydraulic(control)?.wave_variable;

        let net_force = self
            .poppet_area
            .mul(c1.max(c2).sub(c_ctrl))
            .sub(self.preload_force);
        let lift = if self.stiffness > 0.0 {
            net_force.div(self.stiffness).clamp(0.0, self.max_opening)
        } else if net_force > 0.0 {
            self.max_opening
        } else {
            0.0
        };

        let ks = self.ks_per_meter.mul(lift);
        let half = ks.mul(z1.add(z2)).mul(0.5);
        let quad = half.mul(half);
        let q2 = if c1 > c2 {
            ks.mul(libm::sqrt(c1.sub(c2).add(quad)).sub(half))
        } else {
            ks.mul(half.sub(libm::sqrt(c2.sub(c1).add(quad))))
        };
        let q1 = q2.neg();

        let a = ports.hydraulic_mut(port_a)?;
        a.flow = q1;
        a.pressure = c1.add(z1.mul(q1)).max(0.0);

        let b = ports.hydraulic_mut(port_b)?;
        b.flow = q2;
        b.pressure = c2.add(z2.mul(q2)).max(0.0);

        let ctrl = ports.hydraulic_mut(control)?;
        ctrl.flow = 0.0;
        ctrl.pressure = c_ctrl.max(0.0);

        ports.set_signal_scalar(pos_port, lift)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::poppet_valve_22` v1.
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
    let d = extract_number(parameters, "p_poppet_diameter")?;
    let stiffness = extract_number(parameters, "p_stiffness")?;
    let preload_force = extract_number(parameters, "p_preload_force")?;
    let max_opening = extract_number(parameters, "p_maximum_opening")?;

    let ks_per_meter = cq
        .mul(std::f64::consts::PI)
        .mul(d)
        .mul(libm::sqrt(2.0_f64.div(rho.max(1.0))));
    let poppet_area = std::f64::consts::FRAC_PI_4.mul(d.mul(d));
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;
    let control = ports.port("control")?;
    let pos_port = ports.port("position")?;
    Ok(SimulationComponent::from_q(PoppetValve22 {
        ks_per_meter,
        poppet_area,
        stiffness,
        preload_force,
        max_opening,
        port_a,
        port_b,
        control,
        pos_port,
    }))
}
