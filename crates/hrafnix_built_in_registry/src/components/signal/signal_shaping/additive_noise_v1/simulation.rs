//! Simulation implementation for `signal::additive_noise` v1.

use crate::definitions::built_in_component_definition::{extract_integer, extract_number};
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, SignalComponent, SimulationComponent, SimulationContext,
};
use std::ops::{Add, Div, Mul};

/// Adds zero-mean deterministic Gaussian noise to a scalar input signal.
#[derive(Debug)]
struct AdditiveNoise {
    /// Noise standard deviation.
    std_dev: f64,
    /// PRNG state.
    state: u64,
    /// Bound `input` port handle.
    input: Option<PortHandle>,
    /// Bound `output` port handle.
    output: Option<PortHandle>,
}

impl AdditiveNoise {
    /// Generates a uniform float in `(0, 1]`.
    fn next_uniform(&mut self) -> f64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        let bits = x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
        let denom = f64::from(1_u32 << 26).mul(f64::from(1_u32 << 27));
        let hi = u32::try_from(bits >> 26).unwrap_or(0);
        let lo = u32::try_from(bits & ((1_u64 << 26).saturating_sub(1))).unwrap_or(0);
        let numer = f64::from(hi)
            .mul(f64::from(1_u32 << 26))
            .add(f64::from(lo))
            .add(1.0);
        numer.div(denom)
    }

    /// Generates one zero-mean Gaussian sample `N(0, std_dev^2)`.
    fn next_noise(&mut self) -> f64 {
        if self.std_dev == 0.0 {
            return 0.0;
        }
        let u1 = self.next_uniform();
        let u2 = self.next_uniform();
        let z = libm::sqrt((-2.0_f64).mul(libm::log(u1)))
            .mul(libm::cos(std::f64::consts::TAU.mul(u2)));
        self.std_dev.mul(z)
    }
}

impl SignalComponent for AdditiveNoise {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = ports.port("input")?;
        let output = ports.port("output")?;
        self.input = Some(input);
        self.output = Some(output);
        let value = ports.signal_scalar(input)?.add(self.next_noise());
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let input = match self.input {
            Some(handle) => handle,
            None => ports.port("input")?,
        };
        let output = match self.output {
            Some(handle) => handle,
            None => ports.port("output")?,
        };
        let value = ports.signal_scalar(input)?.add(self.next_noise());
        ports.set_signal_scalar(output, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::additive_noise` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let seed = extract_integer(parameters, "p_seed")?;
    let std_dev = extract_number(parameters, "p_standard_deviation")?;
    let state = seed.cast_unsigned() ^ 0x9E37_79B9_7F4A_7C15;
    let non_zero_state = if state == 0 { 0x9E37_79B9_7F4A_7C15 } else { state };
    Ok(SimulationComponent::from_signal(AdditiveNoise {
        std_dev,
        state: non_zero_state,
        input: None,
        output: None,
    }))
}
