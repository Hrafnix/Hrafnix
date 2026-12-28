//! TLM C-type simulation implementation for `hydraulic::hose` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    CComponent, ComponentPortBindings, PortData, PortHandle, SimulationComponent, SimulationContext,
};
use std::collections::VecDeque;
use std::ops::{Add, Div, Mul, Sub};

/// Compressible hydraulic hose/line modeled as a damped TLM transmission line.
#[derive(Debug)]
struct HydraulicHose {
    /// Characteristic impedance `Zc = sqrt(rho * beta) / A` (`Pa*s/m^3`).
    zc: f64,
    /// One-way wave travel delay (`s`).
    travel_time: f64,
    /// Viscous attenuation factor per wave transit in `(0, 1]`.
    attenuation: f64,
    /// Delay queue for waves travelling from `a` to `b`.
    queue_ab: VecDeque<f64>,
    /// Delay queue for waves travelling from `b` to `a`.
    queue_ba: VecDeque<f64>,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl CComponent for HydraulicHose {
    #[allow(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let steps = if context.time_step() > 0.0 {
            self.travel_time.div(context.time_step()).round().max(1.0) as usize
        } else {
            1
        };

        let p_a = ports.hydraulic(port_a)?.pressure;
        let p_b = ports.hydraulic(port_b)?.pressure;
        self.queue_ab = VecDeque::from(vec![p_a; steps]);
        self.queue_ba = VecDeque::from(vec![p_b; steps]);

        let a = ports.hydraulic_mut(port_a)?;
        a.wave_variable = p_b;
        a.char_impedance = self.zc;

        let b = ports.hydraulic_mut(port_b)?;
        b.wave_variable = p_a;
        b.char_impedance = self.zc;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let (left_q, left_c) = {
            let a = ports.hydraulic(port_a)?;
            (a.flow, a.wave_variable)
        };
        let (right_q, right_c) = {
            let b = ports.hydraulic(port_b)?;
            (b.flow, b.wave_variable)
        };

        let outgoing_ab = left_c.add(2.0_f64.mul(self.zc).mul(left_q));
        let outgoing_ba = right_c.add(2.0_f64.mul(self.zc).mul(right_q));
        self.queue_ab.push_back(outgoing_ab);
        self.queue_ba.push_back(outgoing_ba);

        let arrived_at_a = self.queue_ba.pop_front().unwrap_or(outgoing_ba);
        let arrived_at_b = self.queue_ab.pop_front().unwrap_or(outgoing_ab);
        let one_minus_att = 1.0_f64.sub(self.attenuation);

        let next_a = self
            .attenuation
            .mul(arrived_at_a)
            .add(one_minus_att.mul(left_c))
            .max(0.0);
        let next_b = self
            .attenuation
            .mul(arrived_at_b)
            .add(one_minus_att.mul(right_c))
            .max(0.0);

        let a = ports.hydraulic_mut(port_a)?;
        a.wave_variable = next_a;
        a.char_impedance = self.zc;

        let b = ports.hydraulic_mut(port_b)?;
        b.wave_variable = next_b;
        b.char_impedance = self.zc;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `hydraulic::hose` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let rho = extract_number(parameters, "p_oil_density")?;
    let mu = extract_number(parameters, "p_dynamic_viscosity")?;
    let diameter = extract_number(parameters, "p_line_diameter")?;
    let length = extract_number(parameters, "p_line_length")?;
    let bulk = extract_number(parameters, "p_bulk_modulus")?;
    let wall_visc = extract_number(parameters, "p_wall_viscosity")?;

    let area = std::f64::consts::FRAC_PI_4
        .mul(diameter.mul(diameter))
        .max(1e-12);
    let wave_speed = libm::sqrt(bulk.div(rho.max(1.0)));
    let zc = rho.mul(wave_speed).div(area);
    let travel_time = length.div(wave_speed.max(1.0));
    let r_laminar = 128.0_f64
        .mul(mu)
        .mul(length)
        .div(std::f64::consts::PI.mul(libm::pow(diameter.max(1e-6), 4.0)));
    let damp = r_laminar
        .div(zc.max(1.0))
        .add(wall_visc.abs())
        .clamp(0.0, 0.95);
    let attenuation = 1.0_f64.sub(damp);
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;

    Ok(SimulationComponent::from_c(HydraulicHose {
        zc,
        travel_time,
        attenuation,
        queue_ab: VecDeque::new(),
        queue_ba: VecDeque::new(),
        port_a,
        port_b,
    }))
}
