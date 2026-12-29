//! Simulation implementation for `signal::second_order_transfer_function` v1.

use crate::definitions::built_in_component_definition::extract_number;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul, Sub};

/// Bilinear-transform second-order transfer function
/// `H(s) = (a_2 * s^2 + a_1 * s + a_0) / (b_2 * s^2 + b_1 * s + b_0)`.
#[derive(Debug)]
struct SecondOrderTf {
    /// Numerator `[a_0, a_1, a_2]`.
    num: [f64; 3],
    /// Denominator `[b_0, b_1, b_2]`.
    den: [f64; 3],
    /// Discrete input coefficients `[c_u0, c_u1, c_u2]`.
    coeff_u: [f64; 3],
    /// Discrete feedback coefficients `[c_y1, c_y2]`.
    coeff_y: [f64; 2],
    /// Previous two inputs `[u[k - 1], u[k - 2]]`.
    prev_u: [f64; 2],
    /// Previous two outputs `[y[k - 1], y[k - 2]]`.
    prev_y: [f64; 2],
    /// Bound `input` port handle.
    input: PortHandle,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl SignalComponent for SecondOrderTf {
    fn initialize(
        &mut self,
        context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = self.input;
        let output = self.output;

        let k = 2.0_f64.div(context.time_step());
        let k2 = k.mul(k);
        let d0 = self.den[0].add(self.den[1].mul(k)).add(self.den[2].mul(k2));
        let d1 = 2.0_f64
            .mul(self.den[0])
            .sub(2.0_f64.mul(self.den[2]).mul(k2));
        let d2 = self.den[0].sub(self.den[1].mul(k)).add(self.den[2].mul(k2));

        let n0 = self.num[0].add(self.num[1].mul(k)).add(self.num[2].mul(k2));
        let n1 = 2.0_f64
            .mul(self.num[0])
            .sub(2.0_f64.mul(self.num[2]).mul(k2));
        let n2 = self.num[0].sub(self.num[1].mul(k)).add(self.num[2].mul(k2));

        self.coeff_u = [n0.div(d0), n1.div(d0), n2.div(d0)];
        self.coeff_y = [d1.div(d0), d2.div(d0)];

        let u0 = ports.signal_scalar(input)?;
        let y0 = if self.den[0] == 0.0 {
            0.0
        } else {
            u0.mul(self.num[0].div(self.den[0]))
        };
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
            .sub(self.coeff_y[1].mul(self.prev_y[1]));
        self.prev_u = [u, self.prev_u[0]];
        self.prev_y = [y, self.prev_y[0]];
        ports.set_signal_scalar(output, y)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::second_order_transfer_function` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any coefficient cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let a2 = extract_number(parameters, "p_a_2")?;
    let a1 = extract_number(parameters, "p_a_1")?;
    let a0 = extract_number(parameters, "p_a_0")?;
    let b2 = extract_number(parameters, "p_b_2")?;
    let b1 = extract_number(parameters, "p_b_1")?;
    let b0 = extract_number(parameters, "p_b_0")?;
    let input = ports.port("input")?;
    let output = ports.port("output")?;
    Ok(SimulationComponent::from_signal(SecondOrderTf {
        num: [a0, a1, a2],
        den: [b0, b1, b2],
        coeff_u: [0.0; 3],
        coeff_y: [0.0; 2],
        prev_u: [0.0; 2],
        prev_y: [0.0; 2],
        input,
        output,
    }))
}
