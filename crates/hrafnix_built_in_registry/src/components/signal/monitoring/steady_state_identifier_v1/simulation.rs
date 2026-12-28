//! Simulation implementation for `signal::steady_state_identifier` v1.

use crate::definitions::built_in_component_definition::{extract_number, extract_string};
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::{
    PortData, PortHandle, SignalComponent, SimulationComponent, SimulationContext,
};
use std::collections::VecDeque;
use std::ops::{Add, Div, Mul, Sub};

/// Steady-state detection method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstimationMethod {
    /// Sliding rectangular window range check (`max - min <= tolerance`).
    RectangularWindow,
    /// Variance ratio test (`var / noise_var <= tolerance`).
    VarianceRatio,
    /// Exponentially weighted moving average (R-test).
    Ewma,
}

/// Outputs `1.0` when the input signal has reached steady state, otherwise `0.0`.
#[derive(Debug)]
struct SteadyStateIdentifier {
    /// Selected detection method.
    method: EstimationMethod,
    /// Steady-state tolerance threshold.
    tolerance: f64,
    /// Sliding window duration (`s`).
    window_length: f64,
    /// Expected noise standard deviation.
    noise_std_dev: f64,
    /// EWMA mean filter factor `lambda_1`.
    lambda1: f64,
    /// EWMA variance filter factor `lambda_2`.
    lambda2: f64,
    /// EWMA difference filter factor `lambda_3`.
    lambda3: f64,
    /// Sliding sample window for window-based methods.
    window: VecDeque<f64>,
    /// Target window size in samples.
    window_samples: usize,
    /// EWMA filtered mean.
    ewma_mean: f64,
    /// EWMA filtered squared deviation.
    ewma_var1: f64,
    /// EWMA filtered squared step difference.
    ewma_var2: f64,
    /// Previous sample for step difference.
    prev_x: f64,
    /// Bound `input` port handle.
    input: Option<PortHandle>,
    /// Bound `output` port handle.
    output: Option<PortHandle>,
}

impl SteadyStateIdentifier {
    /// Evaluates whether the signal is currently at steady state.
    fn is_steady(&mut self, x: f64) -> bool {
        match self.method {
            EstimationMethod::RectangularWindow => {
                self.window.push_back(x);
                while self.window.len() > self.window_samples {
                    self.window.pop_front();
                }
                if self.window.len() < self.window_samples {
                    return false;
                }
                let mut min_v = x;
                let mut max_v = x;
                for &v in &self.window {
                    if v < min_v {
                        min_v = v;
                    }
                    if v > max_v {
                        max_v = v;
                    }
                }
                max_v.sub(min_v) <= self.tolerance
            }
            EstimationMethod::VarianceRatio => {
                self.window.push_back(x);
                while self.window.len() > self.window_samples {
                    self.window.pop_front();
                }
                if self.window.len() < self.window_samples {
                    return false;
                }
                let n = f64::from(u32::try_from(self.window.len()).unwrap_or(1));
                let mean = self.window.iter().copied().fold(0.0_f64, Add::add).div(n);
                let var = self
                    .window
                    .iter()
                    .map(|&v| {
                        let d = v.sub(mean);
                        d.mul(d)
                    })
                    .fold(0.0_f64, Add::add)
                    .div(n);
                let noise_var = self.noise_std_dev.mul(self.noise_std_dev).max(1e-18);
                var.div(noise_var) <= self.tolerance
            }
            EstimationMethod::Ewma => {
                let prev_mean = self.ewma_mean;
                self.ewma_mean = self
                    .lambda1
                    .mul(x)
                    .add(1.0_f64.sub(self.lambda1).mul(prev_mean));
                let dev = x.sub(prev_mean);
                self.ewma_var1 = self
                    .lambda2
                    .mul(dev.mul(dev))
                    .add(1.0_f64.sub(self.lambda2).mul(self.ewma_var1));
                let diff = x.sub(self.prev_x);
                self.ewma_var2 = self
                    .lambda3
                    .mul(diff.mul(diff))
                    .add(1.0_f64.sub(self.lambda3).mul(self.ewma_var2));
                self.prev_x = x;

                let denom = self.ewma_var2.max(1e-18);
                let ratio = 2.0_f64
                    .sub(self.lambda1)
                    .mul(self.ewma_var1)
                    .div(denom);
                ratio <= self.tolerance
            }
        }
    }
}

impl SignalComponent for SteadyStateIdentifier {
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
        let input = ports.port("input")?;
        let output = ports.port("output")?;
        self.input = Some(input);
        self.output = Some(output);

        let x0 = ports.signal_scalar(input)?;
        let steps = if context.time_step() > 0.0 {
            self.window_length
                .div(context.time_step())
                .round()
                .max(2.0) as usize
        } else {
            2
        };
        self.window_samples = steps;
        self.window.clear();
        self.window.push_back(x0);
        self.ewma_mean = x0;
        self.ewma_var1 = 0.0;
        self.ewma_var2 = 0.0;
        self.prev_x = x0;
        ports.set_signal_scalar(output, 0.0)?;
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
        let x = ports.signal_scalar(input)?;
        let out = if self.is_steady(x) { 1.0 } else { 0.0 };
        ports.set_signal_scalar(output, out)?;
        Ok(())
    }
}

/// Constructs a [`SimulationComponent`] for `signal::steady_state_identifier` v1.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any parameter cannot be extracted.
pub(crate) fn create_component(
    parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
) -> Result<SimulationComponent, MessageCollector> {
    let method_str = extract_string(parameters, "p_estimation_method")?;
    let method = match method_str.as_str() {
        "variance_ratio" => EstimationMethod::VarianceRatio,
        "ewma" => EstimationMethod::Ewma,
        _ => EstimationMethod::RectangularWindow,
    };
    let tolerance = extract_number(parameters, "p_tolerance")?;
    let window_length = extract_number(parameters, "p_window_length")?;
    let noise_std_dev = extract_number(parameters, "p_noise_std_dev")?;
    let lambda1 = extract_number(parameters, "p_filter_factor_1")?;
    let lambda2 = extract_number(parameters, "p_filter_factor_2")?;
    let lambda3 = extract_number(parameters, "p_filter_factor_3")?;
    Ok(SimulationComponent::from_signal(SteadyStateIdentifier {
        method,
        tolerance,
        window_length,
        noise_std_dev,
        lambda1,
        lambda2,
        lambda3,
        window: VecDeque::new(),
        window_samples: 2,
        ewma_mean: 0.0,
        ewma_var1: 0.0,
        ewma_var2: 0.0,
        prev_x: 0.0,
        input: None,
        output: None,
    }))
}
