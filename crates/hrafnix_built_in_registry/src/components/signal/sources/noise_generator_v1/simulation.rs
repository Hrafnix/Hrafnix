//! Simulation implementation for `signal::noise_generator` v1.

use crate::definitions::built_in_component_definition::{extract_integer, extract_number};
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    ComponentPortBindings, PortData, PortHandle, SignalComponent, SimulationComponent,
    SimulationContext,
};
use std::ops::{Add, Div, Mul};

/// Fallback non-zero PRNG state used if `SplitMix64` mixing ever yields zero.
const FALLBACK_STATE: u64 = 0x9E37_79B9_7F4A_7C15;

/// Derives a well-mixed, non-zero xorshift64* state from any configured `p_seed` value.
const fn seed_to_state(seed: i64) -> u64 {
    let mut z = u64::from_ne_bytes(seed.to_ne_bytes()).wrapping_add(FALLBACK_STATE);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let mixed = z ^ (z >> 31);
    if mixed == 0 { FALLBACK_STATE } else { mixed }
}

/// Deterministic white Gaussian noise generator (Box-Muller over xorshift64*).
#[derive(Debug)]
struct NoiseGenerator {
    /// Distribution mean.
    mean: f64,
    /// Distribution standard deviation.
    std_dev: f64,
    /// Initial PRNG state derived from `p_seed`, restored on each initialization.
    initial_state: u64,
    /// Current PRNG state.
    state: u64,
    /// Bound `output` port handle.
    output: PortHandle,
}

impl NoiseGenerator {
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

    /// Generates one Gaussian sample `N(mean, std_dev^2)`.
    fn next_gaussian(&mut self) -> f64 {
        let u1 = self.next_uniform();
        let u2 = self.next_uniform();
        let z =
            libm::sqrt((-2.0_f64).mul(libm::log(u1))).mul(libm::cos(std::f64::consts::TAU.mul(u2)));
        self.std_dev.mul_add(z, self.mean)
    }
}

impl SignalComponent for NoiseGenerator {
    fn initialize(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        self.state = self.initial_state;
        let out = self.output;
        let value = self.next_gaussian();
        ports.set_finite_signal_scalar(out, value)?;
        Ok(())
    }

    fn simulate_one_timestep(
        &mut self,
        _context: &SimulationContext,
        ports: &mut PortData<'_>,
    ) -> Result<(), MessageCollector> {
        let out = self.output;
        let value = self.next_gaussian();
        ports.set_finite_signal_scalar(out, value)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::noise_generator` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let seed = extract_integer(parameters, "p_seed")?;
    let mean = extract_number(parameters, "p_mean")?;
    let std_dev = extract_number(parameters, "p_standard_deviation")?;
    let output = ports.port("output")?;
    let initial_state = seed_to_state(seed);
    Ok(SimulationComponent::from_signal(NoiseGenerator {
        mean,
        std_dev,
        initial_state,
        state: initial_state,
        output,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::port_key;
    use hrafnix_simulation_types::{NodeData, NodeId, SinglePortBinding};

    #[test]
    #[allow(clippy::unwrap_used, clippy::float_cmp)]
    fn reinitialize_resets_prng_seed_and_distinct_seeds_diverge() {
        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            port_key!("output").into(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let seed_a = seed_to_state(0);
        let seed_b = seed_to_state(1);
        let mut noise_a = NoiseGenerator {
            mean: 0.0,
            std_dev: 1.0,
            initial_state: seed_a,
            state: seed_a,
            output,
        };
        let mut noise_b = NoiseGenerator {
            mean: 0.0,
            std_dev: 1.0,
            initial_state: seed_b,
            state: seed_b,
            output,
        };
        let mut nodes = [NodeData::SignalScalar(0.0)];
        let context = SimulationContext::new(0.0, 0.01, 0.0, 0.1);

        let mut sample_two = |noise: &mut NoiseGenerator| {
            let mut samples = Vec::new();
            let mut ports = PortData::new(&bindings, &mut nodes);
            noise.initialize(&context, &mut ports).unwrap();
            samples.push(ports.signal_scalar(output).unwrap());
            noise.simulate_one_timestep(&context, &mut ports).unwrap();
            samples.push(ports.signal_scalar(output).unwrap());
            samples
        };

        let first_run = sample_two(&mut noise_a);
        let second_run = sample_two(&mut noise_a);
        let other_seed_run = sample_two(&mut noise_b);
        assert_eq!(first_run, second_run);
        assert_ne!(first_run, other_seed_run);

        // Extreme mean and std_dev whose intermediate product overflows still yields a finite result via FMA.
        let extreme_seed = seed_to_state(33);
        let mut extreme = NoiseGenerator {
            mean: -1e308,
            std_dev: 1e308,
            initial_state: extreme_seed,
            state: extreme_seed,
            output,
        };
        let mut ports = PortData::new(&bindings, &mut nodes);
        extreme.initialize(&context, &mut ports).unwrap();
        assert!(ports.signal_scalar(output).unwrap().is_finite());
    }
}
