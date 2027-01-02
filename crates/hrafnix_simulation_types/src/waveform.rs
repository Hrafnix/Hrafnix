//! Shared periodic waveform evaluation helpers for signal components.

use crate::SimulationContext;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Error-free sum of two finite `f64` values (`a + b == s + e` exactly).
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a.add(b);
    let bb = s.sub(a);
    let e = a.sub(s.sub(bb)).add(b.sub(bb));
    (s, e)
}

/// Computes `(a * b) mod 1` as a compensated pair `(hi, lo)` preserving the FMA residual.
///
/// Any finite `f64` product that overflows `f64::MAX` is an exact integer (exponent >= 919),
/// so its fractional cycle is `(0.0, 0.0)`.
fn product_mod_one_pair(a: f64, b: f64) -> (f64, f64) {
    if !a.is_finite() || !b.is_finite() {
        return (f64::NAN, f64::NAN);
    }
    let product = a.mul(b);
    if !product.is_finite() {
        return (0.0, 0.0);
    }
    let residual = a.mul_add(b, product.neg());
    (libm::fmod(product, 1.0), libm::fmod(residual, 1.0))
}

/// Computes `((time - start_time) * frequency) mod 1` as a compensated signed pair `(hi, lo)`
/// where `hi` is in `(-1, 1)` and `hi + lo` preserves low-order FMA residuals through subtraction
/// and mod-1 reduction.
fn elapsed_cycles_mod_one_pair(time: f64, start_time: f64, frequency: f64) -> (f64, f64) {
    if time <= start_time {
        return (0.0, 0.0);
    }
    let (hi1, lo1) = product_mod_one_pair(time, frequency);
    let (hi2, lo2) = product_mod_one_pair(start_time, frequency);
    let (diff_hi, diff_err) = two_sum(hi1, hi2.neg());
    let frac_hi = libm::fmod(diff_hi, 1.0);
    let (lo_diff, lo_err) = two_sum(lo1, lo2.neg());
    let frac_lo = libm::fmod(diff_err.add(lo_diff).add(lo_err), 1.0);
    let (sum_hi, sum_lo) = two_sum(frac_hi, frac_lo);
    let rem_hi = libm::fmod(sum_hi, 1.0);
    let (norm_hi, norm_lo) = two_sum(rem_hi, sum_lo);
    let final_hi = libm::fmod(norm_hi, 1.0);
    (final_hi, norm_lo)
}

/// Computes `((time - start_time) * frequency) mod 1` as a signed remainder in `(-1, 1)` without
/// subtraction rounding loss or intermediate overflow, clamping matched onsets (`time <= start_time`)
/// to `0.0`.
///
/// Returning a signed remainder preserves tiny negative wrap residuals (e.g. `-2^-55`, representing
/// a phase of `1 - 2^-55`) that would round to `1.0` and alias to `0.0` if shifted into `[0, 1)`.
#[must_use]
pub fn elapsed_cycles_mod_one_signed(time: f64, start_time: f64, frequency: f64) -> f64 {
    let (hi, lo) = elapsed_cycles_mod_one_pair(time, start_time, frequency);
    if hi == 0.0 { lo } else { hi }
}

/// Reconstructs `start_time + (num_hi + num_lo) / frequency` without cancellation loss
/// when `start_time` and `num / frequency` have opposite signs.
fn compensated_edge_time(start_time: f64, num_hi: f64, num_lo: f64, frequency: f64) -> f64 {
    let q = num_hi.div(frequency);
    let rem = q.neg().mul_add(frequency, num_hi).add(num_lo);
    let (sum_hi, sum_lo) = two_sum(start_time, q);
    sum_hi.add(sum_lo.add(rem.div(frequency)))
}

/// Evaluates whether a periodic waveform (`frequency > 0`, `0 < duty_cycle < 1`) is in its
/// high interval at `context.time()`, snapping only on verified on-grid edge timestamps.
#[must_use]
pub fn is_periodic_pulse_high(
    context: &SimulationContext,
    start_time: f64,
    frequency: f64,
    duty_cycle: f64,
) -> bool {
    if context.is_on_grid_match(start_time) {
        return true;
    }
    let (phase_hi, phase_lo) = elapsed_cycles_mod_one_pair(context.time(), start_time, frequency);
    let signed_phase = if phase_hi == 0.0 { phase_lo } else { phase_hi };
    let elapsed = context.time().sub(start_time);
    let cycles = elapsed.mul(frequency);
    let raw_phase_tol = context.time_tolerance(start_time).mul(frequency);
    let dist_to_rise = signed_phase.abs().min(1.0_f64.sub(signed_phase.abs()));
    if elapsed > 0.0
        && raw_phase_tol < 0.25
        && cycles.is_finite()
        && cycles < 9_007_199_254_740_992.0
        && dist_to_rise <= raw_phase_tol
    {
        let n_rise = cycles.round();
        if n_rise >= 1.0 {
            let t_rise = compensated_edge_time(start_time, n_rise, 0.0, frequency);
            if context.is_on_grid_match(t_rise) {
                return true;
            }
        }
    }

    // Shift negative signed phase into `[0, 1)` as a compensated pair `(norm_hi, norm_lo)`
    // so duty-boundary comparisons preserve low-order residuals (e.g. `0.5 - 1e-17 < 0.5`).
    let (norm_hi, norm_lo) = if phase_hi < 0.0 || (phase_hi == 0.0 && phase_lo < 0.0) {
        let (s_hi, s_lo) = two_sum(1.0, phase_hi);
        (s_hi, s_lo.add(phase_lo))
    } else {
        (phase_hi, phase_lo)
    };
    let (cmp_hi, cmp_lo) = two_sum(norm_hi, duty_cycle.neg());
    let phase_minus_duty = cmp_hi.add(cmp_lo.add(norm_lo));

    if phase_minus_duty < 0.0 {
        let min_interval = duty_cycle.min(1.0_f64.sub(duty_cycle));
        let is_positive_phase = norm_hi > 0.0 || (norm_hi == 0.0 && norm_lo > 0.0);
        if elapsed > 0.0
            && is_positive_phase
            && raw_phase_tol < min_interval.mul(0.25)
            && cycles.is_finite()
            && cycles < 9_007_199_254_740_992.0
            && phase_minus_duty.neg() <= raw_phase_tol
        {
            let n_fall = cycles.sub(duty_cycle).round().max(0.0);
            let t_rise = compensated_edge_time(start_time, n_fall, 0.0, frequency);
            let (fall_hi, fall_lo) = two_sum(n_fall, duty_cycle);
            let t_fall = compensated_edge_time(start_time, fall_hi, fall_lo, frequency);
            if t_fall > t_rise && context.is_on_grid_match(t_fall) {
                return false;
            }
        }
        true
    } else {
        false
    }
}
