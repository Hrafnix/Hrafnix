//! Simulation implementation for `signal::hp1_filter` v1 (`s / (s + wc)` via bilinear transform).

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// First-order high-pass filter `H(s) = s / (s + wc)` with `[lower, upper]` clamping.
#[derive(Debug)]
struct Hp1Filter {
    /// Break angular frequency `wc` (`rad/s`).
    wc: f64,
    /// Lower output limit.
    lower: f64,
    /// Upper output limit.
    upper: f64,
    /// Discrete input coefficients `[b0, b1]`.
    coeff_u: [f64; 2],
    /// Discrete feedback coefficient `a1`.
    coeff_y1: f64,
    /// Previous input `u[k - 1]`.
    prev_u: f64,
    /// Previous output `y[k - 1]`.
    prev_y: f64,
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for Hp1Filter {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        let k = 2.0_f64.div(context.time_step());
        let a0 = self.wc.add(k);
        self.coeff_u = [k.div(a0), k.neg().div(a0)];
        self.coeff_y1 = self.wc.sub(k).div(a0);

        let u0 = ports.signal_scalar(input)?;
        let y0 = 0.0_f64.clamp(self.lower, self.upper);
        self.prev_u = u0;
        self.prev_y = y0;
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
            .add(self.coeff_u[1].mul(self.prev_u))
            .sub(self.coeff_y1.mul(self.prev_y))
            .clamp(self.lower, self.upper);
        self.prev_u = u;
        self.prev_y = y;
        ports.set_signal_scalar(output, y)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::hp1_filter` v1.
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
    let upper = extract_number(parameters, "p_upper_limit")?;
    let lower = extract_number(parameters, "p_lower_limit")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(Hp1Filter {
        wc,
        lower,
        upper,
        coeff_u: [0.0; 2],
        coeff_y1: 0.0,
        prev_u: 0.0,
        prev_y: 0.0,
        input,
        output,
    }))
}
