//! Simulation implementation for `signal::hp2_filter` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Second-order high-pass filter `s^2 / (s^2 + 2*zeta*wc*s + wc^2)`.
#[derive(Debug)]
struct Hp2Filter {
    /// Break angular frequency `wc` (`rad/s`).
    wc: f64,
    /// Damping ratio `zeta`.
    zeta: f64,
    /// Lower output limit.
    lower: f64,
    /// Upper output limit.
    upper: f64,
    /// Discrete input coefficients `[b0, b1, b2]`.
    coeff_u: [f64; 3],
    /// Discrete feedback coefficients `[a1, a2]`.
    coeff_y: [f64; 2],
    /// Previous two inputs `[u[k-1], u[k-2]]`.
    prev_u: [f64; 2],
    /// Previous two outputs `[y[k-1], y[k-2]]`.
    prev_y: [f64; 2],
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for Hp2Filter {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        let wc2 = self.wc.mul(self.wc);
        let num = [0.0, 0.0, 1.0];
        let den = [wc2, 2.0_f64.mul(self.zeta).mul(self.wc), 1.0];

        let k = 2.0_f64.div(context.time_step());
        let k2 = k.mul(k);
        let d0 = den[0].add(den[1].mul(k)).add(den[2].mul(k2));
        let d1 = 2.0_f64.mul(den[0]).sub(2.0_f64.mul(den[2]).mul(k2));
        let d2 = den[0].sub(den[1].mul(k)).add(den[2].mul(k2));

        let n0 = num[0].add(num[1].mul(k)).add(num[2].mul(k2));
        let n1 = 2.0_f64.mul(num[0]).sub(2.0_f64.mul(num[2]).mul(k2));
        let n2 = num[0].sub(num[1].mul(k)).add(num[2].mul(k2));

        self.coeff_u = [n0.div(d0), n1.div(d0), n2.div(d0)];
        self.coeff_y = [d1.div(d0), d2.div(d0)];

        let u0 = ports.signal_scalar(input)?;
        let y0 = 0.0_f64.clamp(self.lower, self.upper);
        self.prev_u = [u0, u0];
        self.prev_y = [y0, y0];
        ports.set_signal_scalar(output, y0)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;
        let u = ports.signal_scalar(input)?;
        let y = self.coeff_u[0]
            .mul(u)
            .add(self.coeff_u[1].mul(self.prev_u[0]))
            .add(self.coeff_u[2].mul(self.prev_u[1]))
            .sub(self.coeff_y[0].mul(self.prev_y[0]))
            .sub(self.coeff_y[1].mul(self.prev_y[1]))
            .clamp(self.lower, self.upper);
        self.prev_u = [u, self.prev_u[0]];
        self.prev_y = [y, self.prev_y[0]];
        ports.set_signal_scalar(output, y)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::hp2_filter` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let wc = extract_number(parameters, "p_break_frequency")?;
    let zeta = extract_number(parameters, "p_damping_ratio")?;
    let upper = extract_number(parameters, "p_upper_limit")?;
    let lower = extract_number(parameters, "p_lower_limit")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Hp2Filter {
        wc,
        zeta,
        lower,
        upper,
        coeff_u: [0.0; 3],
        coeff_y: [0.0; 2],
        prev_u: [0.0; 2],
        prev_y: [0.0; 2],
        input,
        output,
    }))
}
