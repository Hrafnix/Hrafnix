//! TLM Q-type simulation implementation for `pneumatic::orifice` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, QComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Compressible ideal-gas pneumatic orifice with subsonic/choked flow regimes.
#[derive(Debug)]
struct PneumaticOrifice {
    /// Orifice cross-sectional area `A` (`m^2`).
    area: f64,
    /// Discharge coefficient `C_d`.
    cd: f64,
    /// Specific gas constant `R` (`J / (kg * K)`).
    gas_constant: f64,
    /// Specific heat capacity `c_p` (`J / (kg * K)`).
    cp: f64,
    /// Specific heat ratio `gamma = c_p / (c_p - R)`.
    gamma: f64,
    /// Critical pressure ratio `(2 / (gamma + 1))^(gamma / (gamma - 1))`.
    p_crit: f64,
    /// Linearisation pressure-ratio threshold near `p2 / p1 = 1`.
    lin_coeff: f64,
    /// Bound port `a`.
    port_a: PortHandle,
    /// Bound port `b`.
    port_b: PortHandle,
}

impl PneumaticOrifice {
    /// Computes compressible mass flow rate (`kg/s`, positive from `p_up` to `p_down`).
    fn mass_flow_mag(&self, p_up: f64, p_down: f64, t_up: f64) -> f64 {
        if p_up <= 1e-6 || p_up <= p_down {
            return 0.0;
        }
        let ratio = p_down.div(p_up).clamp(0.0, 1.0);
        let g = self.gamma;
        let gm1 = g.sub(1.0).max(1e-6);
        let gp1 = g.add(1.0);

        let psi = if ratio <= self.p_crit {
            libm::sqrt(g.mul(libm::pow(2.0_f64.div(gp1), gp1.div(gm1))))
        } else if ratio >= self.lin_coeff && self.lin_coeff < 1.0 {
            let psi_lin = libm::sqrt(
                2.0_f64
                    .mul(g)
                    .div(gm1)
                    .mul(
                        libm::pow(self.lin_coeff, 2.0_f64.div(g))
                            .sub(libm::pow(self.lin_coeff, gp1.div(g))),
                    )
                    .max(0.0),
            );
            psi_lin.mul(1.0_f64.sub(ratio).div(1.0_f64.sub(self.lin_coeff)))
        } else {
            libm::sqrt(
                2.0_f64
                    .mul(g)
                    .div(gm1)
                    .mul(libm::pow(ratio, 2.0_f64.div(g)).sub(libm::pow(ratio, gp1.div(g))))
                    .max(0.0),
            )
        };

        self.cd
            .mul(self.area)
            .mul(p_up)
            .div(libm::sqrt(self.gas_constant.mul(t_up.max(1.0))))
            .mul(psi)
    }
}

impl QComponent for PneumaticOrifice {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        _ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let port_a = self.port_a;
        let port_b = self.port_b;

        let (c1, zc1, crho1, zcrho1, t1) = {
            let a = ports.pneumatic(port_a)?;
            (
                a.wave_variable,
                a.char_impedance,
                a.density_wave_variable,
                a.density_char_impedance,
                a.temperature.max(1.0),
            )
        };
        let (c2, zc2, crho2, zcrho2, t2) = {
            let b = ports.pneumatic(port_b)?;
            (
                b.wave_variable,
                b.char_impedance,
                b.density_wave_variable,
                b.density_char_impedance,
                b.temperature.max(1.0),
            )
        };

        let (mdot2, t_up) = if c1 >= c2 {
            (self.mass_flow_mag(c1, c2, t1), t1)
        } else {
            (self.mass_flow_mag(c2, c1, t2).neg(), t2)
        };
        let qdot2_raw = mdot2.mul(self.cp).mul(t_up);
        // Damp energy flow with TLM impedance so pressure stays non-negative and stable.
        let z_sum = zc1.add(zc2);
        let max_qdot = if z_sum > 0.0 {
            c1.sub(c2).abs().div(z_sum)
        } else {
            qdot2_raw.abs()
        };
        let qdot2 = qdot2_raw.clamp(max_qdot.neg(), max_qdot);
        let mdot2_clamped = if qdot2_raw.abs() > 1e-18 {
            mdot2.mul(qdot2.div(qdot2_raw))
        } else {
            0.0
        };

        let mdot1 = mdot2_clamped.neg();
        let qdot1 = qdot2.neg();
        let p1 = c1.add(qdot1.mul(zc1)).max(0.0);
        let p2 = c2.add(qdot2.mul(zc2)).max(0.0);
        let rho1 = crho1.add(mdot1.mul(zcrho1)).max(1e-6);
        let rho2 = crho2.add(mdot2_clamped.mul(zcrho2)).max(1e-6);

        let a = ports.pneumatic_mut(port_a)?;
        a.pressure = p1;
        a.mass_flow = mdot1;
        a.energy_flow = qdot1;
        a.density = rho1;
        a.temperature = p1.div(self.gas_constant.mul(rho1)).max(1.0);

        let b = ports.pneumatic_mut(port_b)?;
        b.pressure = p2;
        b.mass_flow = mdot2_clamped;
        b.energy_flow = qdot2;
        b.density = rho2;
        b.temperature = p2.div(self.gas_constant.mul(rho2)).max(1.0);
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `pneumatic::orifice` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let area = extract_number(parameters, "p_area")?;
    let cd = extract_number(parameters, "p_discharge_coefficient")?;
    let gas_constant = extract_number(parameters, "p_gas_constant")?;
    let cp = extract_number(parameters, "p_specific_heat_capacity")?;
    let lin_coeff = extract_number(parameters, "p_linearization_coefficient")?;
    let cv = cp.sub(gas_constant).max(1.0);
    let gamma = cp.div(cv);
    let p_crit = libm::pow(2.0_f64.div(gamma.add(1.0)), gamma.div(gamma.sub(1.0)));
    let port_a = ports.port("a")?;
    let port_b = ports.port("b")?;

    Ok(SimulationComponent::from_q(PneumaticOrifice {
        area,
        cd,
        gas_constant,
        cp,
        gamma,
        p_crit,
        lin_coeff,
        port_a,
        port_b,
    }))
}
