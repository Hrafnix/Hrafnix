//! Simulation implementation for `signal::first_order_transfer_function` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Bilinear-transform first-order transfer function `H(s) = (a_1 * s + a_0) / (b_1 * s + b_0)`.
#[derive(Debug)]
struct FirstOrderTf {
    /// Numerator `[a_0, a_1]`.
    num: [f64; 2],
    /// Denominator `[b_0, b_1]`.
    den: [f64; 2],
    /// Discrete input coefficients `[c_u0, c_u1]`.
    coeff_u: [f64; 2],
    /// Discrete feedback coefficient `c_y1`.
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

impl SignalComponent for FirstOrderTf {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        let k = 2.0_f64.div(context.time_step());
        let d0 = self.den[0].add(self.den[1].mul(k));
        let d1 = self.den[0].sub(self.den[1].mul(k));
        let n0 = self.num[0].add(self.num[1].mul(k));
        let n1 = self.num[0].sub(self.num[1].mul(k));
        self.coeff_u = [n0.div(d0), n1.div(d0)];
        self.coeff_y1 = d1.div(d0);

        let u0 = ports.signal_scalar(input)?;
        let y0 = if self.den[0] == 0.0 {
            0.0
        } else {
            u0.mul(self.num[0].div(self.den[0]))
        };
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
            .sub(self.coeff_y1.mul(self.prev_y));
        self.prev_u = u;
        self.prev_y = y;
        ports.set_signal_scalar(output, y)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::first_order_transfer_function` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any coefficient cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let a1 = extract_number(parameters, "p_a_1")?;
    let a0 = extract_number(parameters, "p_a_0")?;
    let b1 = extract_number(parameters, "p_b_1")?;
    let b0 = extract_number(parameters, "p_b_0")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(FirstOrderTf {
        num: [a0, a1],
        den: [b0, b1],
        coeff_u: [0.0; 2],
        coeff_y1: 0.0,
        prev_u: 0.0,
        prev_y: 0.0,
        input,
        output,
    }))
}
