//! Reusable numerical utilities for TLM and signal simulation components.
//!
//! Mirrors the core solvers in Hopsan's `ComponentUtilities`:
//! - [`Integrator`] (trapezoidal / Tustin integration with optional saturation limits)
//! - [`FirstOrderTransferFunction`] (bilinear transform first-order filter / transfer function)
//! - [`SecondOrderTransferFunction`] (bilinear transform second-order filter / transfer function)
//! - [`TurbulentFlowFunction`] (TLM-stable turbulent orifice flow solver)
//! - [`DelayLine`] (fixed-step discrete ring buffer delay)

use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Exponent-normalized finite floating-point value `mantissa * 2^exp`, where `mantissa == 0.0`
/// or `|mantissa| ∈ [0.5, 1.0)`. Preserves full 53-bit significand precision across arbitrary
/// binary exponents without underflowing or overflowing intermediate scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ScaledFloat {
    /// Normalized mantissa (`0.0`, or `0.5 <= |mantissa| < 1.0`), or non-finite sentinel.
    mantissa: f64,
    /// Binary exponent `exp`.
    exp: i32,
}

impl ScaledFloat {
    /// Exact zero.
    const ZERO: Self = Self {
        mantissa: 0.0,
        exp: 0,
    };

    /// Non-finite `NaN` sentinel.
    const NAN: Self = Self {
        mantissa: f64::NAN,
        exp: 0,
    };

    /// Normalizes `value * 2^base_exp`.
    #[inline]
    fn from_scaled(value: f64, base_exp: i32) -> Self {
        if value == 0.0 {
            Self::ZERO
        } else if !value.is_finite() {
            Self {
                mantissa: value,
                exp: 0,
            }
        } else {
            let (mantissa, exp) = libm::frexp(value);
            Self {
                mantissa,
                exp: base_exp.saturating_add(exp),
            }
        }
    }

    /// Returns whether this value is zero.
    #[inline]
    fn is_zero(self) -> bool {
        self.mantissa == 0.0
    }

    /// Returns whether this value is finite.
    #[inline]
    const fn is_finite(self) -> bool {
        self.mantissa.is_finite()
    }

    /// Negates this value.
    #[inline]
    fn neg(self) -> Self {
        Self {
            mantissa: self.mantissa.neg(),
            exp: self.exp,
        }
    }

    /// Multiplies this value by a power of two (`2^shift`) without rounding.
    #[inline]
    fn scale_pow2(self, shift: i32) -> Self {
        if self.is_zero() || !self.is_finite() {
            self
        } else {
            Self {
                mantissa: self.mantissa,
                exp: self.exp.saturating_add(shift),
            }
        }
    }

    /// Returns whether `|self| <= |other| * 2^shift`.
    #[inline]
    fn abs_le_scaled(self, other: Self, shift: i32) -> bool {
        if !self.is_finite() || !other.is_finite() {
            return false;
        }
        if self.is_zero() {
            return true;
        }
        if other.is_zero() {
            return false;
        }
        let target_exp = other.exp.saturating_add(shift);
        if self.exp == target_exp {
            self.mantissa.abs() <= other.mantissa.abs()
        } else {
            self.exp < target_exp
        }
    }

    /// Converts back to `f64` via `ldexp`.
    #[inline]
    fn to_f64(self) -> f64 {
        if self.is_zero() || !self.is_finite() {
            self.mantissa
        } else {
            libm::ldexp(self.mantissa, self.exp)
        }
    }
}

/// Evaluates `coeffs[j] * (2 / time_step)^j` keeping an independent exponent per coefficient so
/// small terms never underflow when another term has a much larger exponent.
fn scale_bilinear_polynomial<const N: usize>(coeffs: [f64; N], time_step: f64) -> [ScaledFloat; N] {
    if !time_step.is_finite() || time_step <= 0.0 || !coeffs.iter().all(|c| c.is_finite()) {
        return [ScaledFloat::NAN; N];
    }
    let (m_dt, e_dt) = libm::frexp(time_step);
    let mut scaled = [ScaledFloat::ZERO; N];

    for (power, (slot, coeff)) in scaled.iter_mut().zip(coeffs).enumerate() {
        if coeff == 0.0 {
            continue;
        }
        let (mut mantissa, mut exp) = libm::frexp(coeff);
        for _ in 0..power {
            let (norm_m, norm_e) = libm::frexp(mantissa.div(m_dt));
            mantissa = norm_m;
            exp = exp
                .saturating_sub(e_dt)
                .saturating_add(1)
                .saturating_add(norm_e);
        }
        *slot = ScaledFloat { mantissa, exp };
    }
    scaled
}

/// Error-free transformation computing `(sum, err)` such that `sum + err == a + b` exactly
/// whenever `sum` does not overflow.
#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a.add(b);
    let b_virt = sum.sub(a);
    let a_virt = sum.sub(b_virt);
    let b_err = b.sub(b_virt);
    let a_err = a.sub(a_virt);
    (sum, a_err.add(b_err))
}

/// Error-free transformation computing `(prod, err)` such that `prod + err == a * b` exactly
/// for normal-magnitude operands (`|a|, |b| ∈ [0.5, 1.0)`).
#[inline]
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let prod = a.mul(b);
    let err = a.mul_add(b, prod.neg());
    (prod, err)
}

/// Compresses a small slice of exact [`ScaledFloat`] terms using iterative error-free
/// transformations until all remaining components are non-overlapping and sorted ascending by
/// exponent, returning the compacted length.
fn compress_scaled_expansion<const CAP: usize>(
    buf: &mut [ScaledFloat; CAP],
    mut len: usize,
) -> usize {
    for _ in 0..CAP {
        let mut write: usize = 0;
        for read in 0..len {
            if let Some(&term) = buf.get(read)
                && !term.is_zero()
            {
                if let Some(slot) = buf.get_mut(write) {
                    *slot = term;
                }
                write = write.saturating_add(1);
            }
        }
        len = write;
        if len <= 1 {
            break;
        }
        if let Some(active) = buf.get_mut(..len) {
            active.sort_unstable_by_key(|term| term.exp);
        }

        let mut changed = false;
        let mut i: usize = 0;
        while i.saturating_add(1) < len {
            let Some(&lo) = buf.get(i) else {
                break;
            };
            let Some(&hi) = buf.get(i.saturating_add(1)) else {
                break;
            };
            let diff = hi.exp.saturating_sub(lo.exp);
            if diff <= 54 {
                let (sum, err) = two_sum(hi.mantissa, libm::ldexp(lo.mantissa, diff.neg()));
                let new_lo = ScaledFloat::from_scaled(err, hi.exp);
                let new_hi = ScaledFloat::from_scaled(sum, hi.exp);
                if new_lo != lo || new_hi != hi {
                    if let Some(slot) = buf.get_mut(i) {
                        *slot = new_lo;
                    }
                    if let Some(slot) = buf.get_mut(i.saturating_add(1)) {
                        *slot = new_hi;
                    }
                    changed = true;
                }
            }
            i = i.saturating_add(1);
        }
        if !changed {
            break;
        }
    }

    let mut write: usize = 0;
    for read in 0..len {
        if let Some(&term) = buf.get(read)
            && !term.is_zero()
        {
            if let Some(slot) = buf.get_mut(write) {
                *slot = term;
            }
            write = write.saturating_add(1);
        }
    }
    len = write;
    if let Some(active) = buf.get_mut(..len) {
        active.sort_unstable_by_key(|term| term.exp);
    }
    len
}

/// Exact non-overlapping expansion of up to 3 [`ScaledFloat`] denominator terms, sorted ascending
/// by exponent (`terms[len - 1]` is the leading term).
#[derive(Debug, Clone, Copy, PartialEq)]
struct ScaledDivisor {
    /// Non-overlapping terms sorted ascending by exponent.
    terms: [ScaledFloat; 3],
    /// Number of active non-zero terms (`0..=3`).
    len: usize,
}

impl ScaledDivisor {
    /// Wraps a single [`ScaledFloat`] as a divisor.
    #[inline]
    fn single(term: ScaledFloat) -> Self {
        if term.is_zero() {
            Self {
                terms: [ScaledFloat::ZERO; 3],
                len: 0,
            }
        } else {
            Self {
                terms: [term, ScaledFloat::ZERO, ScaledFloat::ZERO],
                len: 1,
            }
        }
    }

    /// Sums `terms` into an exact non-overlapping [`ScaledDivisor`] without discarding any
    /// component.
    fn from_terms<const N: usize>(terms: [ScaledFloat; N]) -> Self {
        const { assert!(N <= 3) };
        if !terms.iter().all(|term| term.is_finite()) {
            return Self::single(ScaledFloat::NAN);
        }
        let mut buf = [ScaledFloat::ZERO; 3];
        let mut len: usize = 0;
        for term in terms {
            if !term.is_zero()
                && let Some(slot) = buf.get_mut(len)
            {
                *slot = term;
                len = len.saturating_add(1);
            }
        }
        let len = compress_scaled_expansion(&mut buf, len);
        Self { terms: buf, len }
    }

    /// Returns the active non-zero terms sorted ascending by exponent.
    #[inline]
    fn active(&self) -> &[ScaledFloat] {
        self.terms.get(..self.len).unwrap_or(&[])
    }

    /// Returns the leading (highest-exponent) term, or zero if empty.
    #[inline]
    fn leading(&self) -> ScaledFloat {
        self.active().last().copied().unwrap_or(ScaledFloat::ZERO)
    }

    /// Returns whether all active terms are finite and the divisor is non-zero.
    #[inline]
    fn is_finite_nonzero(&self) -> bool {
        self.len > 0 && self.active().iter().all(|term| term.is_finite())
    }

    /// Converts to `f64` for non-finite / zero-divisor fallback paths.
    #[inline]
    fn to_f64(self) -> f64 {
        self.active()
            .iter()
            .map(|term| term.to_f64())
            .reduce(f64::add)
            .unwrap_or(0.0)
    }
}

/// Compares the exact mathematical quotient `sum(num) / sum(div)` against `sum(q_terms)` by
/// evaluating the exact sign of `sum(num) - sum(q_terms) * sum(div)` using error-free expansion
/// arithmetic across all numerator and denominator terms.
fn cmp_quotient(num: &[ScaledFloat], div: &[ScaledFloat], q_terms: &[ScaledFloat]) -> Ordering {
    let mut buf = [ScaledFloat::ZERO; 64];
    let mut len: usize = 0;
    for &term in num {
        if !term.is_zero()
            && let Some(slot) = buf.get_mut(len)
        {
            *slot = term;
            len = len.saturating_add(1);
        }
    }
    for &q in q_terms {
        if q.is_zero() {
            continue;
        }
        for &d in div {
            if d.is_zero() {
                continue;
            }
            let base_exp = q.exp.saturating_add(d.exp);
            let (p_hi, p_lo) = two_prod(q.mantissa.neg(), d.mantissa);
            if let Some(slot) = buf.get_mut(len) {
                *slot = ScaledFloat::from_scaled(p_hi, base_exp);
                len = len.saturating_add(1);
            }
            if p_lo != 0.0
                && let Some(slot) = buf.get_mut(len)
            {
                *slot = ScaledFloat::from_scaled(p_lo, base_exp);
                len = len.saturating_add(1);
            }
        }
    }
    let r_len = compress_scaled_expansion(&mut buf, len);
    let Some(r_top) = buf.get(r_len.saturating_sub(1)).copied() else {
        return Ordering::Equal;
    };
    if r_len == 0 || r_top.is_zero() {
        return Ordering::Equal;
    }
    let Some(d_top) = div.last().copied() else {
        return Ordering::Equal;
    };
    if r_top.mantissa.is_sign_positive() == d_top.mantissa.is_sign_positive() {
        Ordering::Greater
    } else {
        Ordering::Less
    }
}

/// Exact overflow midpoint `±(f64::MAX + 2^970) = ±(2^1024 - 2^970)` as a 2-term [`ScaledFloat`].
#[inline]
fn overflow_midpoint_terms(positive: bool) -> [ScaledFloat; 2] {
    let sign: f64 = if positive { 1.0 } else { -1.0 };
    [
        ScaledFloat {
            mantissa: sign.mul(0.5),
            exp: 1025,
        },
        ScaledFloat {
            mantissa: sign.neg().mul(0.5),
            exp: 971,
        },
    ]
}

/// Rounds `sum(num) / sum(div)` to nearest-even between adjacent finite `f64` values `lo < hi`.
fn round_between_adjacent(
    num: &[ScaledFloat],
    div: &[ScaledFloat],
    lo: f64,
    hi: f64,
    sign_hint: f64,
) -> f64 {
    let mid = [
        ScaledFloat::from_scaled(lo, -1),
        ScaledFloat::from_scaled(hi, -1),
    ];
    let chosen = match cmp_quotient(num, div, &mid) {
        Ordering::Less => lo,
        Ordering::Greater => hi,
        Ordering::Equal => {
            if lo.to_bits() & 1 == 0 {
                lo
            } else {
                hi
            }
        }
    };
    if chosen == 0.0 {
        0.0_f64.copysign(sign_hint)
    } else {
        chosen
    }
}

/// Refines an initial `f64` quotient `q0` (within a few ULPs of `sum(num) / sum(div)`) to the
/// exact IEEE 754 round-to-nearest-even `f64` result across normal, subnormal, and overflow
/// boundaries.
fn round_quotient_exact(num: &[ScaledFloat], div: &[ScaledFloat], q0: f64, sign_hint: f64) -> f64 {
    if !q0.is_finite() {
        return if q0.is_sign_positive() {
            if cmp_quotient(num, div, &overflow_midpoint_terms(true)) == Ordering::Less {
                f64::MAX
            } else {
                f64::INFINITY
            }
        } else if cmp_quotient(num, div, &overflow_midpoint_terms(false)) == Ordering::Greater {
            f64::MIN
        } else {
            f64::NEG_INFINITY
        };
    }

    match cmp_quotient(num, div, &[ScaledFloat::from_scaled(q0, 0)]) {
        Ordering::Equal => {
            if q0 == 0.0 {
                0.0_f64.copysign(sign_hint)
            } else {
                q0
            }
        }
        Ordering::Greater => {
            let mut lo = q0;
            for _ in 0..4 {
                if lo.to_bits() == f64::MAX.to_bits() {
                    return if cmp_quotient(num, div, &overflow_midpoint_terms(true))
                        == Ordering::Less
                    {
                        f64::MAX
                    } else {
                        f64::INFINITY
                    };
                }
                let hi = lo.next_up();
                match cmp_quotient(num, div, &[ScaledFloat::from_scaled(hi, 0)]) {
                    Ordering::Less => return round_between_adjacent(num, div, lo, hi, sign_hint),
                    Ordering::Equal => {
                        return if hi == 0.0 {
                            0.0_f64.copysign(sign_hint)
                        } else {
                            hi
                        };
                    }
                    Ordering::Greater => lo = hi,
                }
            }
            lo
        }
        Ordering::Less => {
            let mut hi = q0;
            for _ in 0..4 {
                if hi.to_bits() == f64::MIN.to_bits() {
                    return if cmp_quotient(num, div, &overflow_midpoint_terms(false))
                        == Ordering::Greater
                    {
                        f64::MIN
                    } else {
                        f64::NEG_INFINITY
                    };
                }
                let lo = hi.next_down();
                match cmp_quotient(num, div, &[ScaledFloat::from_scaled(lo, 0)]) {
                    Ordering::Greater => {
                        return round_between_adjacent(num, div, lo, hi, sign_hint);
                    }
                    Ordering::Equal => {
                        return if lo == 0.0 {
                            0.0_f64.copysign(sign_hint)
                        } else {
                            lo
                        };
                    }
                    Ordering::Less => hi = lo,
                }
            }
            hi
        }
    }
}

/// Accumulates `sum_i (coeff_i * value_i) / sum(divisor)` using exact FMA product decomposition,
/// exponent-aware compensated summation, and exact full-expansion remainder rounding so
/// intermediate overflow, underflow, product rounding, denominator rounding, and cross-exponent
/// cancellation do not corrupt the result.
fn dot_scaled_div<const N: usize>(terms: [(ScaledFloat, f64); N], divisor: ScaledDivisor) -> f64 {
    const { assert!(N * 2 <= 48) };
    if !divisor.is_finite_nonzero()
        || !terms
            .iter()
            .all(|&(coeff, value)| coeff.is_finite() && value.is_finite())
    {
        let sum = terms
            .into_iter()
            .map(|(coeff, value)| coeff.to_f64().mul(value))
            .reduce(f64::add)
            .unwrap_or(0.0);
        return sum.div(divisor.to_f64());
    }

    let mut buf = [ScaledFloat::ZERO; 48];
    let mut len: usize = 0;
    for (coeff, value) in terms {
        if coeff.is_zero() || value == 0.0 {
            continue;
        }
        let (mv, ev) = libm::frexp(value);
        let base_exp = coeff.exp.saturating_add(ev);
        let (p_hi, p_lo) = two_prod(coeff.mantissa, mv);
        if let Some(slot) = buf.get_mut(len) {
            *slot = ScaledFloat::from_scaled(p_hi, base_exp);
            len = len.saturating_add(1);
        }
        if p_lo != 0.0
            && let Some(slot) = buf.get_mut(len)
        {
            *slot = ScaledFloat::from_scaled(p_lo, base_exp);
            len = len.saturating_add(1);
        }
    }

    let len = compress_scaled_expansion(&mut buf, len);
    let d_hi = divisor.leading();
    if len == 0 {
        return 0.0_f64.div(d_hi.mantissa);
    }
    let Some(top) = buf.get(len.saturating_sub(1)).copied() else {
        return 0.0_f64.div(d_hi.mantissa);
    };
    let div_active = divisor.active();
    let d_lo = if div_active.len() >= 2 {
        div_active
            .get(div_active.len().saturating_sub(2))
            .copied()
            .unwrap_or(ScaledFloat::ZERO)
    } else {
        ScaledFloat::ZERO
    };

    let q_hi = top.mantissa.div(d_hi.mantissa);
    let rem = q_hi.neg().mul_add(d_hi.mantissa, top.mantissa);
    let shifted = if len >= 2
        && let Some(&prev) = buf.get(len.saturating_sub(2))
    {
        let diff = top.exp.saturating_sub(prev.exp);
        if diff <= 106 {
            libm::ldexp(prev.mantissa, diff.neg())
        } else {
            0.0
        }
    } else {
        0.0
    };
    let d_lo_shifted = if d_lo.is_zero() {
        0.0
    } else {
        let d_diff = d_hi.exp.saturating_sub(d_lo.exp);
        if d_diff <= 106 {
            libm::ldexp(d_lo.mantissa, d_diff.neg())
        } else {
            0.0
        }
    };
    let rem_hi = q_hi.neg().mul_add(d_lo_shifted, rem.add(shifted));
    let q_lo = rem_hi.div(d_hi.mantissa);
    let (quotient, err) = two_sum(q_hi, q_lo);

    let scale_exp = top.exp.saturating_sub(d_hi.exp);
    let (_, q_exp) = libm::frexp(quotient);
    let eff_exp = scale_exp.saturating_add(q_exp);
    let near_boundary = if eff_exp <= -1021 || eff_exp >= 1023 {
        true
    } else if err == 0.0 {
        false
    } else {
        let next_adjacent = if err > 0.0 {
            quotient.next_up()
        } else {
            quotient.next_down()
        };
        let half_ulp = next_adjacent.sub(quotient).mul(0.5);
        err.sub(half_ulp).abs() <= libm::ldexp(half_ulp.abs(), -40)
    };

    let q0 = libm::ldexp(quotient, scale_exp);
    if !near_boundary {
        return q0;
    }
    let num_active = buf.get(..len).unwrap_or(&[]);
    round_quotient_exact(num_active, div_active, q0, q_hi)
}

/// Computes `a - b` as an exact pair `(x, y)` such that `x + y == a - b` without rounding.
///
/// When `a - b` is finite this returns the non-overlapping `two_sum(a, -b)` pair; when `a - b`
/// overflows `f64`, it returns `(a, -b)` directly so both operands remain finite and exact.
fn exact_finite_diff(a: f64, b: f64) -> (f64, f64) {
    let diff = a.sub(b);
    if !a.is_finite() || !b.is_finite() {
        (diff, 0.0)
    } else if diff.is_finite() {
        two_sum(a, b.neg())
    } else {
        (a, b.neg())
    }
}

/// Bilinear (trapezoidal / Tustin) integrator with optional `[min, max]` output clamping.
#[derive(Debug, Clone, PartialEq)]
pub struct Integrator {
    /// Current integrated output value.
    value: f64,
    /// Previous input sample.
    prev_input: f64,
    /// Fixed simulation time step.
    time_step: f64,
    /// Optional lower saturation bound.
    min: Option<f64>,
    /// Optional upper saturation bound.
    max: Option<f64>,
}

impl Integrator {
    /// Creates an integrator for `time_step` with initial input `u0` and initial output `y0`.
    #[must_use]
    pub const fn new(time_step: f64, u0: f64, y0: f64) -> Self {
        Self {
            value: y0,
            prev_input: u0,
            time_step,
            min: None,
            max: None,
        }
    }

    /// Sets optional `[min, max]` anti-windup output limits.
    #[must_use]
    pub const fn with_limits(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    /// Advances the integrator by one step with input `u` and returns the new output.
    pub fn update(&mut self, u: f64) -> f64 {
        let (sum_hi, sum_lo) = two_sum(u, self.prev_input);
        let half_step = self.time_step.mul(0.5);
        let mut next = if sum_lo == 0.0
            && sum_hi.is_finite()
            && (half_step.is_normal() || self.time_step == 0.0)
        {
            half_step.mul_add(sum_hi, self.value)
        } else if u.is_finite()
            && self.prev_input.is_finite()
            && self.value.is_finite()
            && self.time_step.is_finite()
        {
            let half_dt = ScaledFloat::from_scaled(self.time_step, -1);
            let unit = ScaledFloat::from_scaled(1.0, 0);
            dot_scaled_div(
                [(half_dt, u), (half_dt, self.prev_input), (unit, self.value)],
                ScaledDivisor::single(unit),
            )
        } else {
            self.time_step
                .mul_add(u.midpoint(self.prev_input), self.value)
        };
        if let Some(min) = self.min
            && next < min
        {
            next = min;
        }
        if let Some(max) = self.max
            && next > max
        {
            next = max;
        }
        self.prev_input = u;
        self.value = next;
        next
    }

    /// Returns the current integrated value.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }
}

/// Bilinear-transform first-order transfer function:
/// `H(s) = (num[1] * s + num[0]) / (den[1] * s + den[0])`.
#[derive(Debug, Clone, PartialEq)]
pub struct FirstOrderTransferFunction {
    /// Current output `y[k]` (also serves as `y[k - 1]` at the start of `update`).
    value: f64,
    /// Previous input `u[k - 1]`.
    prev_u: f64,
    /// Exponent-normalized numerator polynomial `[b0, b1 * (2 / dt)]`.
    num: [ScaledFloat; 2],
    /// Exponent-normalized denominator polynomial `[a0, a1 * (2 / dt)]`.
    den: [ScaledFloat; 2],
    /// Leading denominator expansion dividing the accumulated recurrence sum.
    leading: ScaledDivisor,
    /// Recurrence mode (`Direct` or `StaticGain`).
    mode: FirstOrderMode,
    /// Optional lower saturation limit.
    min: Option<f64>,
    /// Optional upper saturation limit.
    max: Option<f64>,
}

/// Realization mode for [`FirstOrderTransferFunction`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FirstOrderMode {
    /// Pure static gain `num[0] / den[0]`.
    StaticGain,
    /// Direct recurrence `y[k] = (B(u) - (a - b) * y[k - 1]) / (a + b)`.
    Direct,
}

impl FirstOrderTransferFunction {
    /// Creates a first-order transfer function for `time_step`, `num = [b0, b1]`, `den = [a0, a1]`,
    /// and initial values `(u0, y0)`.
    #[must_use]
    pub fn new(time_step: f64, num: [f64; 2], den: [f64; 2], u0: f64, y0: f64) -> Self {
        let scaled_num = scale_bilinear_polynomial(num, time_step);
        let scaled_den = scale_bilinear_polynomial(den, time_step);
        let [a, b] = scaled_den;
        let (mode, leading) = if num[1] == 0.0 && den[1] == 0.0 {
            (FirstOrderMode::StaticGain, ScaledDivisor::single(a))
        } else {
            (FirstOrderMode::Direct, ScaledDivisor::from_terms([a, b]))
        };

        Self {
            value: y0,
            prev_u: u0,
            num: scaled_num,
            den: scaled_den,
            leading,
            mode,
            min: None,
            max: None,
        }
    }

    /// Creates a first-order low-pass filter `wc / (s + wc)` with break frequency `wc` (`rad/s`).
    #[must_use]
    pub fn low_pass(time_step: f64, wc: f64, u0: f64, y0: f64) -> Self {
        Self::new(time_step, [wc, 0.0], [wc, 1.0], u0, y0)
    }

    /// Sets optional `[min, max]` output saturation limits.
    #[must_use]
    pub const fn with_limits(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    /// Advances the filter by one step with input `u` and returns the new output.
    pub fn update(&mut self, u: f64) -> f64 {
        let [num0, num1] = self.num;
        let [den0, den1] = self.den;
        let mut next = match self.mode {
            FirstOrderMode::StaticGain => dot_scaled_div([(num0, u)], self.leading),
            FirstOrderMode::Direct => dot_scaled_div(
                [
                    (num0, u),
                    (num0, self.prev_u),
                    (num1, u),
                    (num1.neg(), self.prev_u),
                    (den0.neg(), self.value),
                    (den1, self.value),
                ],
                self.leading,
            ),
        };
        if let Some(min) = self.min
            && next < min
        {
            next = min;
        }
        if let Some(max) = self.max
            && next > max
        {
            next = max;
        }
        self.prev_u = u;
        self.value = next;
        next
    }

    /// Returns the current output value.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }
}

/// Bilinear-transform second-order transfer function:
/// `H(s) = (num[2]*s^2 + num[1]*s + num[0]) / (den[2]*s^2 + den[1]*s + den[0])`.
///
/// Uses output increments and input differences when the scaled quadratic denominator term
/// dominates, so both numerator and feedback near a double pole at `z = 1` retain small terms.
#[derive(Debug, Clone, PartialEq)]
pub struct SecondOrderTransferFunction {
    /// Current output `y[k]`.
    value: f64,
    /// Previous two inputs `[u[k - 1], u[k - 2]]`.
    prev_u: [f64; 2],
    /// Recurrence coefficients and state beyond the current output.
    form: SecondOrderForm,
    /// Optional lower saturation limit.
    min: Option<f64>,
    /// Optional upper saturation limit.
    max: Option<f64>,
}

/// Equivalent realizations of the bilinear-transform second-order recurrence.
#[derive(Debug, Clone, PartialEq)]
enum SecondOrderForm {
    /// Degenerate first-order (or static-gain) form when `num[2] == 0 && den[2] == 0`.
    FirstOrder(FirstOrderTransferFunction),
    /// Direct form for denominators away from a double pole at `z = 1`.
    Direct {
        /// Exponent-normalized numerator polynomial `[b0, b1 * (2/dt), b2 * (2/dt)^2]`.
        num: [ScaledFloat; 3],
        /// Exponent-normalized denominator polynomial `[a0, a1 * (2/dt), a2 * (2/dt)^2]`.
        den: [ScaledFloat; 3],
        /// Leading denominator expansion dividing the accumulated recurrence sum.
        leading: ScaledDivisor,
        /// Output immediately before the current output.
        previous_y: f64,
    },
    /// Increment form that evaluates small terms without cancellation near `z = 1`.
    Incremental {
        /// Exponent-normalized numerator polynomial `[b0, b1 * (2/dt), b2 * (2/dt)^2]`.
        num: [ScaledFloat; 3],
        /// Exponent-normalized denominator polynomial `[a0, a1 * (2/dt), a2 * (2/dt)^2]`.
        den: [ScaledFloat; 3],
        /// Leading denominator expansion dividing the accumulated correction sum.
        leading: ScaledDivisor,
        /// Previous output increment `y[k - 1] - y[k - 2]`, stored as an exact pair `(hi, lo)`
        /// (or `(y[k - 1], -y[k - 2])` when the difference overflows `f64`).
        increment: (f64, f64),
    },
}

impl SecondOrderTransferFunction {
    /// Creates a second-order transfer function for `time_step`, `num = [b0, b1, b2]`,
    /// `den = [a0, a1, a2]`, and initial steady-state `(u0, y0)`.
    #[must_use]
    pub fn new(time_step: f64, num: [f64; 3], den: [f64; 3], u0: f64, y0: f64) -> Self {
        let form = if num[2] == 0.0 && den[2] == 0.0 {
            SecondOrderForm::FirstOrder(FirstOrderTransferFunction::new(
                time_step,
                [num[0], num[1]],
                [den[0], den[1]],
                u0,
                y0,
            ))
        } else {
            let scaled_num = scale_bilinear_polynomial(num, time_step);
            let scaled_den = scale_bilinear_polynomial(den, time_step);
            let [a0, a1, a2] = scaled_den;
            let leading = ScaledDivisor::from_terms([a0, a1, a2]);
            if a2.is_finite()
                && !a2.is_zero()
                && a0.abs_le_scaled(a2, -3)
                && a1.abs_le_scaled(a2, -3)
            {
                SecondOrderForm::Incremental {
                    num: scaled_num,
                    den: scaled_den,
                    leading,
                    increment: (0.0, 0.0),
                }
            } else {
                SecondOrderForm::Direct {
                    num: scaled_num,
                    den: scaled_den,
                    leading,
                    previous_y: y0,
                }
            }
        };

        Self {
            value: y0,
            prev_u: [u0, u0],
            form,
            min: None,
            max: None,
        }
    }

    /// Sets optional `[min, max]` output saturation limits.
    #[must_use]
    pub const fn with_limits(mut self, min: f64, max: f64) -> Self {
        if let SecondOrderForm::FirstOrder(ref mut first) = self.form {
            first.min = Some(min);
            first.max = Some(max);
        }
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    /// Advances the filter by one step with input `u` and returns the new output.
    pub fn update(&mut self, u: f64) -> f64 {
        let unclamped = match &mut self.form {
            SecondOrderForm::FirstOrder(first) => {
                let next = first.update(u);
                self.prev_u = [u, self.prev_u[0]];
                self.value = next;
                return next;
            }
            SecondOrderForm::Direct {
                num: [b0, b1, b2],
                den: [a0, a1, a2],
                leading,
                previous_y,
            } => {
                let [b0, b1, b2] = [*b0, *b1, *b2];
                let [a0, a1, a2] = [*a0, *a1, *a2];
                let next = dot_scaled_div(
                    [
                        (b0, u),
                        (b0.scale_pow2(1), self.prev_u[0]),
                        (b0, self.prev_u[1]),
                        (b1, u),
                        (b1.neg(), self.prev_u[1]),
                        (b2, u),
                        (b2.neg().scale_pow2(1), self.prev_u[0]),
                        (b2, self.prev_u[1]),
                        (a0.neg().scale_pow2(1), self.value),
                        (a2.scale_pow2(1), self.value),
                        (a0.neg(), *previous_y),
                        (a1, *previous_y),
                        (a2.neg(), *previous_y),
                    ],
                    *leading,
                );
                *previous_y = self.value;
                next
            }
            SecondOrderForm::Incremental {
                num: [b0, b1, b2],
                den: [a0, a1, a2],
                leading,
                increment,
            } => {
                let [b0, b1, b2] = [*b0, *b1, *b2];
                let [a0, a1, a2] = [*a0, *a1, *a2];
                let (inc_a, inc_b) = *increment;
                let next = dot_scaled_div(
                    [
                        (b0, u),
                        (b0.scale_pow2(1), self.prev_u[0]),
                        (b0, self.prev_u[1]),
                        (b1, u),
                        (b1.neg(), self.prev_u[1]),
                        (b2, u),
                        (b2.neg().scale_pow2(1), self.prev_u[0]),
                        (b2, self.prev_u[1]),
                        (a0.neg(), self.value),
                        (a0.neg().scale_pow2(1), self.value),
                        (a1, self.value),
                        (a2, self.value),
                        (a0, inc_a),
                        (a1.neg(), inc_a),
                        (a2, inc_a),
                        (a0, inc_b),
                        (a1.neg(), inc_b),
                        (a2, inc_b),
                    ],
                    *leading,
                );
                let diff = next.sub(self.value);
                let diff_canceled =
                    diff.is_finite() && diff.abs() < next.abs().max(self.value.abs()).mul(0.5);
                if diff_canceled {
                    let inc_next = dot_scaled_div(
                        [
                            (b0, u),
                            (b0.scale_pow2(1), self.prev_u[0]),
                            (b0, self.prev_u[1]),
                            (b1, u),
                            (b1.neg(), self.prev_u[1]),
                            (b2, u),
                            (b2.neg().scale_pow2(1), self.prev_u[0]),
                            (b2, self.prev_u[1]),
                            (a0.neg().scale_pow2(2), self.value),
                            (a0, inc_a),
                            (a1.neg(), inc_a),
                            (a2, inc_a),
                            (a0, inc_b),
                            (a1.neg(), inc_b),
                            (a2, inc_b),
                        ],
                        *leading,
                    );
                    *increment = (inc_next, 0.0);
                } else {
                    *increment = exact_finite_diff(next, self.value);
                }
                next
            }
        };
        let mut next = unclamped;
        if let Some(min) = self.min
            && next < min
        {
            next = min;
        }
        if let Some(max) = self.max
            && next > max
        {
            next = max;
        }
        if next.to_bits() != unclamped.to_bits()
            && let SecondOrderForm::Incremental { increment, .. } = &mut self.form
        {
            *increment = exact_finite_diff(next, self.value);
        }
        self.prev_u = [u, self.prev_u[0]];
        self.value = next;
        next
    }

    /// Returns the current output value.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }
}

/// TLM-stable turbulent orifice flow solver (matches Hopsan's `TurbulentFlowFunction`).
///
/// Solves `q = Ks * sign(p1 - p2) * sqrt(|p1 - p2|)` implicitly coupled with TLM boundary
/// equations `p1 = c1 - Zc1 * q` and `p2 = c2 + Zc2 * q`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TurbulentFlowFunction {
    /// Flow coefficient `Ks` (`m^3 / (s * sqrt(Pa))`).
    flow_coefficient: f64,
}

impl TurbulentFlowFunction {
    /// Creates a turbulent orifice solver with flow coefficient `ks`.
    #[must_use]
    pub const fn new(ks: f64) -> Self {
        Self {
            flow_coefficient: ks,
        }
    }

    /// Updates the flow coefficient `Ks`.
    pub const fn set_flow_coefficient(&mut self, ks: f64) {
        self.flow_coefficient = ks;
    }

    /// Returns the current flow coefficient `Ks`.
    #[must_use]
    pub const fn flow_coefficient(self) -> f64 {
        self.flow_coefficient
    }

    /// Computes flow `q` from port 1 to port 2 given wave variables `(c1, c2)` and impedances
    /// `(zc1, zc2)`.
    #[must_use]
    pub fn flow(self, c1: f64, c2: f64, zc1: f64, zc2: f64) -> f64 {
        if self.flow_coefficient.is_nan()
            || c1.is_nan()
            || c2.is_nan()
            || zc1.is_nan()
            || zc2.is_nan()
        {
            return f64::NAN;
        }
        let delta = c1.sub(c2).abs();
        let zc_sum = zc1.add(zc2);
        if delta.is_nan() || zc_sum.is_nan() {
            return f64::NAN;
        }
        if delta == 0.0 {
            return 0.0;
        }
        let ks = self.flow_coefficient.abs();
        if ks == 0.0 {
            return if c1.is_finite() && c2.is_finite() {
                0.0
            } else {
                f64::NAN
            };
        }
        let neg_ks = self.flow_coefficient < 0.0;
        let eff_zc_sum = if neg_ks { zc_sum.neg() } else { zc_sum };
        let delta_overflows = delta.is_infinite() && c1.is_finite() && c2.is_finite();
        if delta.is_infinite() && !delta_overflows {
            let mag = if (zc1.is_finite() && zc2.is_finite()) || eff_zc_sum < 0.0 {
                f64::INFINITY
            } else {
                f64::NAN
            };
            let signed = if neg_ks { mag.neg() } else { mag };
            return if c1 > c2 { signed } else { signed.neg() };
        }
        let (delta, sqrt_delta) = if delta_overflows {
            // Keep half the difference for the final quotient, but compute the full square root.
            let half_delta = c1.mul(0.5).sub(c2.mul(0.5)).abs();
            (half_delta, half_delta.sqrt().mul(std::f64::consts::SQRT_2))
        } else {
            (delta, delta.sqrt())
        };
        let half_zc = if zc_sum.is_finite() {
            zc_sum.mul(0.5)
        } else {
            zc1.mul(0.5).add(zc2.mul(0.5))
        };
        let eff_half_zc = if neg_ks { half_zc.neg() } else { half_zc };

        let mag = if eff_zc_sum == 0.0 {
            ks.mul(sqrt_delta)
        } else if ks.is_infinite() {
            if eff_zc_sum < 0.0 {
                f64::INFINITY
            } else if delta_overflows {
                delta.div(eff_half_zc)
            } else if eff_zc_sum.is_infinite() {
                delta.mul(0.5).div(eff_half_zc)
            } else {
                delta.div(eff_zc_sum)
            }
        } else {
            // Rationalize the positive root to avoid cancellation. For large Ks, divide both
            // denominator terms by Ks before taking their norm to avoid overflowing Ks * Zc.
            let (linear, quadratic, factor) = if ks >= 1.0 && eff_half_zc >= f64::MIN_POSITIVE {
                (eff_half_zc, sqrt_delta.div(ks), 1.0)
            } else if eff_half_zc.abs() < f64::MIN_POSITIVE {
                (ks.mul(eff_zc_sum).mul(0.5), sqrt_delta, ks)
            } else {
                (ks.mul(eff_half_zc), sqrt_delta, ks)
            };
            let root = libm::hypot(linear, quadratic);
            if linear < 0.0 {
                let sum = root.sub(linear);
                if sum.is_infinite() && factor < 1.0 {
                    factor.mul(root).sub(factor.mul(linear))
                } else {
                    factor.mul(sum)
                }
            } else {
                let denominator = root.add(linear);
                let quotient = if delta_overflows || denominator.is_infinite() {
                    let half_delta = if delta_overflows {
                        delta
                    } else {
                        delta.mul(0.5)
                    };
                    half_delta.div(root.mul(0.5).add(linear.mul(0.5)))
                } else {
                    delta.div(denominator)
                };
                if quotient < f64::MIN_POSITIVE
                    && factor > 1.0
                    && !delta_overflows
                    && denominator.is_finite()
                    && let scaled_delta = delta.mul(factor)
                    && scaled_delta.is_finite()
                {
                    // Scale first to preserve precision before the division underflows.
                    scaled_delta.div(denominator)
                } else {
                    factor.mul(quotient)
                }
            }
        };
        let signed = if self.flow_coefficient < 0.0 {
            mag.neg()
        } else {
            mag
        };
        if c1 > c2 { signed } else { signed.neg() }
    }
}

/// Fixed-step discrete ring-buffer delay line for unit-delay and time-delay components.
#[derive(Debug, Clone, PartialEq)]
pub struct DelayLine {
    /// Ring buffer storing delayed samples.
    buffer: Vec<f64>,
    /// Index of the oldest sample to read and overwrite next.
    cursor: usize,
}

impl DelayLine {
    /// Creates a delay line of `steps` samples initialized to `initial_value`.
    ///
    /// A `steps` value of `0` acts as a pass-through.
    #[must_use]
    pub fn new(steps: usize, initial_value: f64) -> Self {
        Self {
            buffer: vec![initial_value; steps],
            cursor: 0,
        }
    }

    /// Returns the configured delay length in steps.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Returns whether the delay length is zero (pass-through).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Returns the oldest buffered sample without advancing the delay line.
    #[must_use]
    pub fn oldest(&self) -> Option<f64> {
        self.buffer.get(self.cursor).copied()
    }

    /// Pushes `input` into the delay line and returns the sample from `len()` steps ago.
    pub fn update(&mut self, input: f64) -> f64 {
        let len = self.buffer.len();
        if len == 0 {
            return input;
        }
        let Some(slot) = self.buffer.get_mut(self.cursor) else {
            return input;
        };
        let delayed = *slot;
        *slot = input;
        let next = self.cursor.saturating_add(1);
        self.cursor = if next >= len { 0 } else { next };
        delayed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrator_integrates_constant_and_respects_limits() {
        let mut integ = Integrator::new(0.1, 2.0, 0.0).with_limits(-1.0, 0.5);
        assert!((integ.update(2.0) - 0.2).abs() < 1e-12);
        assert!((integ.update(2.0) - 0.4).abs() < 1e-12);
        // Clamped at 0.5
        assert!((integ.update(2.0) - 0.5).abs() < 1e-12);
        assert!((integ.value() - 0.5).abs() < 1e-12);
    }

    #[test]
    fn integrator_avoids_overflow_when_averaging_large_samples() {
        let mut integrator = Integrator::new(0.5, f64::MAX, 0.0);
        assert_eq!(integrator.update(f64::MAX), f64::MAX * 0.5);
    }

    #[test]
    fn integrator_preserves_finite_output_when_increment_overflows() {
        let mut integrator = Integrator::new(2.0, 1e308, -1e308);
        assert_eq!(integrator.update(1e308), 1e308);
    }

    #[test]
    fn integrator_preserves_subnormal_increment() {
        let smallest_positive = f64::from_bits(1);
        let mut integrator = Integrator::new(2.0, 0.0, 0.0);
        assert_eq!(integrator.update(smallest_positive), smallest_positive);
    }

    #[test]
    fn integrator_preserves_increment_with_subnormal_timestep() {
        let time_step = f64::from_bits(1);
        let mut integrator = Integrator::new(time_step, 1e308, 0.0);
        assert_eq!(integrator.update(5e307), time_step * 7.5e307);
    }

    #[test]
    fn first_and_second_order_transfer_functions_converge_to_dc_gain() {
        let mut lp1 = FirstOrderTransferFunction::low_pass(0.01, 20.0, 0.0, 0.0);
        for _ in 0..200 {
            lp1.update(5.0);
        }
        assert!((lp1.value() - 5.0).abs() < 1e-6);

        // H(s) = 2 / (0.01*s^2 + 0.2*s + 1) -> DC gain = 2.0
        let mut tf2 =
            SecondOrderTransferFunction::new(0.005, [2.0, 0.0, 0.0], [1.0, 0.2, 0.01], 0.0, 0.0);
        for _ in 0..1000 {
            tf2.update(3.0);
        }
        assert!((tf2.value() - 6.0).abs() < 1e-5);
    }

    #[test]
    fn first_order_low_pass_preserves_large_finite_steady_state() {
        for steady in [1.2e308, -1.2e308] {
            let mut filter = FirstOrderTransferFunction::low_pass(10.0, 1.0, steady, steady);
            assert!((filter.update(steady) / steady - 1.0).abs() < 1e-15);
        }
    }

    #[test]
    fn second_order_low_pass_preserves_large_finite_steady_state() {
        for steady in [1.2e308, -1.2e308] {
            let mut filter = SecondOrderTransferFunction::new(
                10.0,
                [1.0, 0.0, 0.0],
                [1.0, 2.0, 1.0],
                steady,
                steady,
            );
            for _ in 0..3 {
                assert!((filter.update(steady) / steady - 1.0).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn second_order_low_pass_matches_cascaded_sections_at_short_timesteps() {
        let time_step = 8e-9;
        let mut second =
            SecondOrderTransferFunction::new(time_step, [1.0, 0.0, 0.0], [1.0, 2.0, 1.0], 0.0, 0.0);
        let mut first = FirstOrderTransferFunction::low_pass(time_step, 1.0, 0.0, 0.0);
        let mut reference = first.clone();
        for _ in 0..500_000 {
            second.update(1.0);
            reference.update(first.update(1.0));
        }
        assert!((second.value() / reference.value() - 1.0).abs() < 1e-8);
    }

    #[test]
    fn second_order_increment_follows_saturated_output() {
        let mut filter =
            SecondOrderTransferFunction::new(1.0, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.0, 0.0)
                .with_limits(0.0, 0.75);
        assert_eq!(filter.update(1.0), 0.25);
        assert_eq!(filter.update(1.0), 0.75);
        assert_eq!(filter.update(-1.0), 0.75);
        assert_eq!(filter.update(-1.0), 0.25);
    }

    #[test]
    fn transfer_functions_preserve_unity_gain_with_tiny_timesteps() {
        let mut first = FirstOrderTransferFunction::new(1e-309, [1.0, 0.0], [1.0, 0.0], 0.0, 0.0);
        let mut second =
            SecondOrderTransferFunction::new(1e-160, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.0, 0.0);
        assert_eq!(first.update(3.0), 3.0);
        assert_eq!(second.update(3.0), 3.0);
    }

    #[test]
    fn transfer_functions_are_invariant_under_large_common_coefficient_scaling() {
        for scale in [1.0, 1.5e308] {
            let mut first = FirstOrderTransferFunction::new(2.0, [scale; 2], [scale; 2], 0.0, 0.0);
            let mut second =
                SecondOrderTransferFunction::new(2.0, [scale; 3], [scale; 3], 0.0, 0.0);
            for sample in [1.0, -0.5, 0.0] {
                assert_eq!(first.update(sample), sample);
                assert!((second.update(sample) - sample).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn transfer_functions_are_invariant_under_subnormal_common_coefficient_scaling() {
        for scale in [1.0, f64::from_bits(1)] {
            let mut first =
                FirstOrderTransferFunction::new(1.0, [scale, 0.0], [scale; 2], 0.0, 0.0);
            let mut second =
                SecondOrderTransferFunction::new(1.0, [scale, 0.0, 0.0], [scale; 3], 0.0, 0.0);
            assert!((first.update(1.0) - 1.0 / 3.0).abs() < 1e-15);
            assert!((second.update(1.0) - 1.0 / 7.0).abs() < 1e-15);
        }
    }

    #[test]
    fn transfer_functions_preserve_small_normal_coefficients_at_short_timesteps() {
        let scale = f64::MIN_POSITIVE;
        let mut first = FirstOrderTransferFunction::new(1e-100, [scale, 0.0], [scale; 2], 0.0, 0.0);
        let mut second = SecondOrderTransferFunction::new(
            1e-100,
            [scale, 0.0, 0.0],
            [scale, 0.0, scale],
            0.0,
            0.0,
        );
        assert!((first.update(1.0) / 5e-101 - 1.0).abs() < 1e-15);
        assert!((second.update(1.0) / 2.5e-201 - 1.0).abs() < 1e-15);
    }

    #[test]
    fn transfer_functions_preserve_high_frequency_gain_with_tiny_timesteps() {
        let mut first = FirstOrderTransferFunction::new(1e-309, [1.0, -1.0], [1.0, 1.0], 0.0, 0.0);
        let mut second =
            SecondOrderTransferFunction::new(1e-160, [1.0, 1.0, -1.0], [1.0, 1.0, 1.0], 0.0, 0.0);
        assert_eq!(first.update(3.0), -3.0);
        assert_eq!(second.update(3.0), -3.0);
    }

    #[test]
    fn transfer_functions_preserve_nonzero_response_at_the_smallest_timestep() {
        let time_step = f64::from_bits(1);
        let mut first = FirstOrderTransferFunction::low_pass(time_step, 1e308, 0.0, 0.0);
        let mut second = SecondOrderTransferFunction::new(
            time_step,
            [0.0, 1e308, 0.0],
            [0.0, 0.0, 1.0],
            0.0,
            0.0,
        );
        let expected = 2.470_328_229_206_232_3e-16;
        assert!((first.update(1.0) / expected - 1.0).abs() < 1e-15);
        assert!((second.update(1.0) / expected - 1.0).abs() < 1e-15);
    }

    #[test]
    fn transfer_functions_preserve_large_finite_steady_states_without_product_overflow() {
        let mut first = FirstOrderTransferFunction::new(0.2, [1.0, 2.0], [1.0, 1.0], 1e308, 1e308);
        let y1 = first.update(1e308);
        assert!(y1.is_finite(), "first-order output overflowed: {y1}");
        assert!((y1 / 1e308 - 1.0).abs() < 1e-14);

        let mut second = SecondOrderTransferFunction::new(
            0.2,
            [1.0, 0.0, 0.0],
            [1.0, 2.0, 1.0],
            1.2e308,
            1.2e308,
        );
        let y2 = second.update(1.2e308);
        assert!(y2.is_finite(), "second-order output overflowed: {y2}");
        assert!((y2 / 1.2e308 - 1.0).abs() < 1e-14);
    }

    #[test]
    fn second_order_identity_filter_does_not_drift_on_constant_input() {
        let mut first = FirstOrderTransferFunction::new(3e-16, [1.0, 1.0], [1.0, 1.0], 1.0, 1.0);
        let mut second =
            SecondOrderTransferFunction::new(8e-9, [1.0, 2.0, 1.0], [1.0, 2.0, 1.0], 1.0, 1.0);
        for _ in 0..500_000 {
            first.update(1.0);
            second.update(1.0);
        }
        assert_eq!(first.value(), 1.0);
        assert_eq!(second.value(), 1.0);
    }

    #[test]
    fn first_order_differentiator_preserves_finite_response_at_tiny_timestep() {
        let mut diff = FirstOrderTransferFunction::new(1e-309, [0.0, 1.0], [1.0, 0.0], 0.0, 0.0);
        let y = diff.update(1e-309);
        assert!(y.is_finite(), "differentiator returned {y}");
        assert!((y - 2.0).abs() < 1e-14, "expected ~2.0, got {y}");
    }

    #[test]
    fn second_order_identity_filter_avoids_quadratic_underflow_at_large_timestep() {
        let mut identity =
            SecondOrderTransferFunction::new(1e200, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 0.0, 0.0);
        for sample in [1.0, -2.5, 0.25] {
            let y = identity.update(sample);
            assert!(y.is_finite(), "identity filter returned {y}");
            assert!((y - sample).abs() < 1e-15, "expected {sample}, got {y}");
        }
    }

    #[test]
    fn unity_transfer_functions_preserve_smallest_subnormal_sample() {
        let tiny = f64::from_bits(1);
        let mut first = FirstOrderTransferFunction::new(1.0, [1.0, 0.0], [1.0, 0.0], 0.0, 0.0);
        let mut second =
            SecondOrderTransferFunction::new(1.0, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.0, 0.0);
        assert_eq!(first.update(tiny), tiny);
        assert_eq!(second.update(tiny), tiny);
    }

    #[test]
    fn first_order_differentiator_preserves_feedback_after_large_input_cancellation() {
        let mut diff = FirstOrderTransferFunction::new(1e-100, [0.0, 1.0], [1.0, 0.0], 1e308, 1.0);
        assert_eq!(diff.update(1e308), -1.0);
    }

    #[test]
    fn first_order_incremental_mode_survives_full_scale_sign_flip() {
        let mut identity =
            FirstOrderTransferFunction::new(1e-10, [1.0, 1.0], [1.0, 1.0], 1e308, 1e308);
        let y = identity.update(-1e308);
        assert!(y.is_finite(), "expected -1e308, got {y}");
        assert!((y / -1e308 - 1.0).abs() < 1e-14);
    }

    #[test]
    fn second_order_incremental_mode_survives_full_scale_sign_flip_and_subsequent_steps() {
        let mut identity =
            SecondOrderTransferFunction::new(2.0, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1e308, 1e308);
        for expected in [-1e308, -1e308, -1e308, 1e308, 1e308] {
            let y = identity.update(expected);
            assert!(y.is_finite(), "expected {expected}, got {y}");
            assert!((y / expected - 1.0).abs() < 1e-14, "got {y}");
        }
    }

    #[test]
    fn second_order_direct_form_preserves_feedback_after_large_input_cancellation() {
        let mut filter =
            SecondOrderTransferFunction::new(2.0, [0.0, 0.0, 1e100], [1.0, 0.0, 0.0], 1e308, 1.0);
        assert_eq!(filter.update(1e308), -3.0);
    }

    #[test]
    fn transfer_functions_preserve_unity_response_after_large_to_small_transition() {
        let large = libm::ldexp(1.0, 54);
        for dt in [2.0, 1e-3] {
            let mut first =
                FirstOrderTransferFunction::new(dt, [1.0, 1.0], [1.0, 1.0], large, large);
            assert_eq!(first.update(1.0), 1.0, "first-order dt={dt} step 1");
            assert_eq!(first.update(1.0), 1.0, "first-order dt={dt} step 2");

            let mut second = SecondOrderTransferFunction::new(dt, [1.0; 3], [1.0; 3], large, large);
            assert_eq!(second.update(1.0), 1.0, "second-order dt={dt} step 1");
            assert_eq!(second.update(1.0), 1.0, "second-order dt={dt} step 2");
            assert_eq!(second.update(1.0), 1.0, "second-order dt={dt} step 3");
        }
    }

    #[test]
    fn turbulent_flow_satisfies_coupled_tlm_orifice_equation_both_directions() {
        let orifice = TurbulentFlowFunction::new(1.5e-5);
        let zc1 = 1_000.0;
        let zc2 = 2_000.0;

        for (c1, c2) in [(250_000.0, 100_000.0), (100_000.0, 250_000.0)] {
            let q = orifice.flow(c1, c2, zc1, zc2);
            let p1 = c1 - zc1 * q;
            let p2 = c2 + zc2 * q;
            let dp = p1 - p2;
            let expected_q = orifice.flow_coefficient() * dp.signum() * dp.abs().sqrt();
            assert!((q - expected_q).abs() < 1e-12);
        }
    }

    #[test]
    fn turbulent_flow_avoids_cancellation_at_high_impedance_and_small_delta() {
        let orifice = TurbulentFlowFunction::new(1e-5);
        let zc1 = 5e11;
        let zc2 = 5e11;

        assert_eq!(orifice.flow(100_000.0, 100_000.0, zc1, zc2), 0.0);

        for (c1, c2, expected_sign) in [
            (100_000.001, 100_000.0, 1.0_f64),
            (100_000.0, 100_000.001, -1.0_f64),
        ] {
            let q = orifice.flow(c1, c2, zc1, zc2);
            let expected = expected_sign * 1e-15;
            assert!(
                ((q - expected) / expected).abs() < 1e-6,
                "expected ~{expected:e}, got {q:e}"
            );
        }
    }

    #[test]
    fn turbulent_flow_avoids_overflow_in_the_quadratic_root() {
        let min_impedance = f64::from_bits(1);
        for (ks, delta, zc1, zc2, expected) in [
            (1e160, 1.0, 0.5, 0.5, 1.0),
            (1e250, 1.0, 1e100, 1e100, 5e-101),
            (1.0, 1e308, 1e308, 1e308, 0.5),
            (1e308, 1e-310, min_impedance, 0.0, 1e-310 / min_impedance),
        ] {
            let orifice = TurbulentFlowFunction::new(ks);
            for (c1, c2, expected) in [(delta, 0.0, expected), (0.0, delta, -expected)] {
                let q = orifice.flow(c1, c2, zc1, zc2);
                assert!(
                    ((q - expected) / expected).abs() < 1e-12,
                    "expected {expected:e}, got {q:e}"
                );
            }
        }
    }

    #[test]
    fn turbulent_flow_scales_wave_difference_before_overflow() {
        let orifice = TurbulentFlowFunction::new(1.0);
        for (c1, c2, sign) in [(1e308, -1e308, 1.0_f64), (-1e308, 1e308, -1.0)] {
            assert!((orifice.flow(c1, c2, 1e308, 1e308) - sign).abs() < 1e-12);
            let expected = sign * 1e154 * std::f64::consts::SQRT_2;
            assert!((orifice.flow(c1, c2, 0.0, 0.0) / expected - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn turbulent_flow_preserves_nonzero_flow_when_quotient_underflows() {
        let solver = TurbulentFlowFunction::new(1e308);
        let delta = f64::from_bits(1);
        let impedance = 2.2e-308;
        // At this scale the quadratic term is negligible relative to the impedance term.
        let expected = delta / impedance;
        let flow = solver.flow(delta, 0.0, impedance, 0.0);
        assert!((flow / expected - 1.0).abs() < 1e-15);
    }

    #[test]
    fn first_order_mixed_constant_and_derivative_preserves_steady_state_at_smallest_timestep() {
        let mut filter =
            FirstOrderTransferFunction::new(f64::from_bits(1), [1.0, 1.0], [1.0, 0.0], 1.0, 1.0);
        assert_eq!(filter.update(1.0), 1.0);
        assert_eq!(filter.update(1.0), 1.0);
    }

    #[test]
    fn second_order_preserves_gain_two_transition_across_large_exponent_cancellation() {
        let den = [1.5, 0.8, 0.6];
        let num = [3.0, 1.6, 1.2];
        let u0 = libm::ldexp(1.0, 54);
        let y0 = libm::ldexp(1.0, 55);
        let mut filter = SecondOrderTransferFunction::new(2.0, num, den, u0, y0);
        assert!((filter.update(1.0) - 2.0).abs() < 1e-12);
        assert!((filter.update(1.0) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn second_order_direct_form_preserves_dc_response_with_huge_quadratic_numerator() {
        let mut filter = SecondOrderTransferFunction::new(
            2.0,
            [1.0, 0.0, libm::ldexp(1.0, 56)],
            [1.0, 2.0, 1.0],
            1.0,
            1.0,
        );
        assert_eq!(filter.update(1.0), 1.0);
        assert_eq!(filter.update(1.0), 1.0);
    }

    #[test]
    fn first_order_differentiator_preserves_product_rounding_residuals_on_ulp_step() {
        let mut diff = FirstOrderTransferFunction::new(1e-16, [0.0, 1.0], [1.0, 0.0], 1.0, 0.0);
        let y = diff.update(1.0 + f64::EPSILON);
        let expected = (2.0 / 1e-16) * f64::EPSILON;
        assert!(
            ((y - expected) / expected).abs() < 1e-14,
            "expected {expected}, got {y}"
        );
    }

    #[test]
    fn turbulent_flow_handles_zero_and_updated_flow_coefficient() {
        let mut orifice = TurbulentFlowFunction::new(0.0);
        assert_eq!(orifice.flow(250_000.0, 100_000.0, 1_000.0, 2_000.0), 0.0);
        orifice.set_flow_coefficient(1.5e-5);
        assert_eq!(orifice.flow_coefficient(), 1.5e-5);
        assert!(orifice.flow(250_000.0, 100_000.0, 1_000.0, 2_000.0) > 0.0);
    }

    #[test]
    fn first_order_expansion_rounding_accounts_for_lower_terms_at_halfway_boundary() {
        let mut filter = FirstOrderTransferFunction::new(
            2.0,
            [f64::MAX, libm::ldexp(1.0, 970)],
            [1.0, 0.0],
            0.0,
            1.0,
        );
        assert_eq!(filter.update(1.0), f64::MAX);
    }

    #[test]
    fn second_order_identity_preserves_exact_overflowing_increment_difference() {
        let mut filter = SecondOrderTransferFunction::new(
            2.0,
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            f64::MAX,
            f64::MAX,
        );
        assert_eq!(filter.update(-1e308), -1e308);
        assert_eq!(filter.update(-1e308), -1e308);
        assert_eq!(filter.update(0.0), 0.0);
    }

    #[test]
    fn integrator_retains_input_sum_residual_on_cancellation() {
        let mut integrator = Integrator::new(2.0, f64::EPSILON / 2.0, -1.0);
        assert_eq!(integrator.update(1.0), f64::EPSILON / 2.0);
    }

    #[test]
    fn second_order_incremental_fallback_preserves_history_across_small_large_small_transition() {
        let mut filter =
            SecondOrderTransferFunction::new(2.0, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1.0, 1.0);
        let large = libm::ldexp(1.0, 54);
        assert_eq!(filter.update(large), large);
        assert_eq!(filter.update(1.0), 1.0);
        assert_eq!(filter.update(1.0), 1.0);
    }

    #[test]
    fn first_order_expansion_division_avoids_double_rounding_with_non_pow2_divisor() {
        // 0.75 * (f64::MAX + 2^970 - 1) / 0.75 should round to f64::MAX, not +inf.
        let mut filter = FirstOrderTransferFunction::new(
            2.0,
            [0.75 * f64::MAX, 0.75 * libm::ldexp(1.0, 970)],
            [0.75, 0.0],
            0.0,
            1.0,
        );
        assert_eq!(filter.update(1.0), f64::MAX);
    }

    #[test]
    fn second_order_incremental_retains_increment_residual_on_partial_cancellation() {
        let mut filter =
            SecondOrderTransferFunction::new(2.0, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 1.0, 1.0);
        let large = libm::ldexp(1.0, 54);
        let half = libm::ldexp(1.0, 53);
        assert_eq!(filter.update(large), large);
        assert_eq!(filter.update(1.0), 1.0);
        assert_eq!(filter.update(half + 1.0), half + 1.0);
        assert_eq!(filter.update(1.0), 1.0);
    }

    #[test]
    fn turbulent_flow_negative_coefficient_satisfies_coupled_equation() {
        let neg = TurbulentFlowFunction::new(-1.0);
        for (c1, c2, zc1, zc2) in [(1.0, 0.0, 1.0, 1.0), (1.0, 0.0, -1.0, -1.0)] {
            let q = neg.flow(c1, c2, zc1, zc2);
            let p1 = c1 - zc1 * q;
            let p2 = c2 + zc2 * q;
            let dp = p1 - p2;
            let expected = -dp.signum() * dp.abs().sqrt();
            assert!((q - expected).abs() < 1e-14, "q={q}, expected={expected}");
        }
    }

    #[test]
    fn identity_filters_do_not_drift_when_denominator_sum_has_residual() {
        let large = libm::ldexp(1.0, 53);
        let mut first = FirstOrderTransferFunction::new(2.0, [3.0, large], [3.0, large], 1.0, 1.0);
        let mut second =
            SecondOrderTransferFunction::new(2.0, [3.0, 0.0, large], [3.0, 0.0, large], 1.0, 1.0);
        for _ in 0..5 {
            assert_eq!(first.update(1.0), 1.0);
            assert_eq!(second.update(1.0), 1.0);
        }
    }

    #[test]
    fn turbulent_flow_handles_non_finite_and_nan_inputs() {
        let unit = TurbulentFlowFunction::new(1.0);
        assert_eq!(unit.flow(f64::INFINITY, 0.0, 1.0, 1.0), f64::INFINITY);
        assert_eq!(unit.flow(f64::INFINITY, 0.0, 1e308, 1e308), f64::INFINITY);
        assert_eq!(unit.flow(0.0, f64::INFINITY, 1.0, 1.0), f64::NEG_INFINITY);
        assert!(unit.flow(f64::INFINITY, 0.0, f64::INFINITY, 0.0).is_nan());
        assert!(unit.flow(1.0, 1.0, f64::NAN, 1.0).is_nan());
        assert!(
            TurbulentFlowFunction::new(f64::NAN)
                .flow(1.0, 1.0, 1.0, 1.0)
                .is_nan()
        );

        let closed = TurbulentFlowFunction::new(0.0);
        assert_eq!(closed.flow(1.0, 0.0, f64::INFINITY, 0.0), 0.0);
        assert!(closed.flow(f64::INFINITY, 0.0, 1.0, 1.0).is_nan());

        let inf_ks = TurbulentFlowFunction::new(f64::INFINITY);
        assert_eq!(inf_ks.flow(4e-308, 0.0, 4e-308, 0.0), 1.0);
        assert_eq!(inf_ks.flow(1.0, 0.0, 1e-310, 0.0), f64::INFINITY);
        assert_eq!(inf_ks.flow(1.0, 0.0, f64::INFINITY, 0.0), 0.0);
        assert_eq!(
            TurbulentFlowFunction::new(f64::NEG_INFINITY).flow(4e-308, 0.0, 4e-308, 0.0),
            f64::NEG_INFINITY
        );
        assert_eq!(
            TurbulentFlowFunction::new(f64::NEG_INFINITY).flow(4e-308, 0.0, -4e-308, 0.0),
            -1.0
        );

        let neg_zc_flow = TurbulentFlowFunction::new(0.7).flow(1.0, 0.0, -1.5e308, -1.5e308);
        let expected_neg_zc = 2.0 * (0.7 * 0.7 * 1.5e308);
        assert!(neg_zc_flow.is_finite());
        assert!(((neg_zc_flow - expected_neg_zc) / expected_neg_zc).abs() < 1e-14);
    }

    #[test]
    fn transfer_functions_respect_limits_across_forms_and_reject_invalid_parameters() {
        let mut first =
            FirstOrderTransferFunction::low_pass(0.1, 10.0, 0.0, 0.0).with_limits(-0.5, 0.5);
        assert_eq!(first.update(10.0), 0.5);
        assert_eq!(first.value(), 0.5);
        assert_eq!(first.update(-20.0), -0.5);
        assert_eq!(first.value(), -0.5);

        let mut direct_second =
            SecondOrderTransferFunction::new(0.5, [1.0, 0.0, 0.0], [1.0, 2.0, 1.0], 0.0, 0.0)
                .with_limits(-0.25, 0.25);
        for _ in 0..10 {
            let y = direct_second.update(10.0);
            assert!((-0.25..=0.25).contains(&y));
        }
        assert_eq!(direct_second.value(), 0.25);

        let mut degenerate_second =
            SecondOrderTransferFunction::new(0.1, [10.0, 0.0, 0.0], [10.0, 1.0, 0.0], 0.0, 0.0)
                .with_limits(-0.5, 0.5);
        assert_eq!(degenerate_second.update(10.0), 0.5);
        assert_eq!(degenerate_second.value(), 0.5);

        let mut bad_dt = FirstOrderTransferFunction::new(0.0, [1.0, 0.0], [1.0, 1.0], 0.0, 0.0);
        assert!(bad_dt.update(1.0).is_nan());
        let mut zero_den =
            SecondOrderTransferFunction::new(0.1, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.0, 0.0);
        assert!(zero_den.update(1.0).is_infinite());
    }

    #[test]
    fn first_order_unity_avoids_delta_double_rounding_at_halfway_step() {
        let mut filter = FirstOrderTransferFunction::new(0.125, [1.0, 1.0], [1.0, 1.0], 1.0, 1.0);
        assert_eq!(
            filter.update(9_007_199_254_740_994.0),
            9_007_199_254_740_994.0
        );
        assert_eq!(filter.update(1.0), 1.0);
    }

    #[test]
    fn second_order_unity_avoids_correction_double_rounding_at_halfway_step() {
        for coeffs in [[0.0, 0.0, 1.0], [0.0, 0.01, 1.0]] {
            let mut filter = SecondOrderTransferFunction::new(2.0, coeffs, coeffs, 1.0, 1.0);
            assert_eq!(
                filter.update(9_007_199_254_740_994.0),
                9_007_199_254_740_994.0
            );
            assert_eq!(filter.update(1.0), 1.0);
            assert_eq!(filter.update(1.0), 1.0);
        }
    }

    #[test]
    fn integrator_avoids_subnormal_double_rounding_above_half_min_subnormal() {
        let min_sub = f64::from_bits(1);

        // Just above 0.5 * min_sub rounds up to min_sub (both signs).
        let mut pos_above = Integrator::new(min_sub, f64::EPSILON / 2.0, 0.0);
        assert_eq!(pos_above.update(1.0), min_sub);

        let mut neg_above = Integrator::new(min_sub, -f64::EPSILON / 2.0, 0.0);
        assert_eq!(neg_above.update(-1.0), -min_sub);

        // Exact halfway ties round to even: 0.5 * min_sub -> 0.0, 1.5 * min_sub -> 2 * min_sub.
        let mut tie_zero = Integrator::new(min_sub, 0.0, 0.0);
        assert_eq!(tie_zero.update(1.0), 0.0);

        let mut tie_two = Integrator::new(min_sub, 1.0, 0.0);
        assert_eq!(tie_two.update(2.0), f64::from_bits(2));

        // Just below 1.5 * min_sub rounds down to min_sub rather than 2 * min_sub.
        let mut below_tie = Integrator::new(min_sub, 3.0, 0.0);
        assert_eq!(below_tie.update(-f64::EPSILON), min_sub);

        // Static transfer function subnormal rounding, deep underflow, and normal/subnormal edge.
        let mut static_half =
            FirstOrderTransferFunction::new(1.0, [min_sub, 0.0], [2.0, 0.0], 0.0, 0.0);
        assert_eq!(static_half.update(1.0 + f64::EPSILON), min_sub);
        assert_eq!(static_half.update(1.0), 0.0);

        let mut deep_underflow =
            FirstOrderTransferFunction::new(1.0, [min_sub, 0.0], [16.0, 0.0], 0.0, 0.0);
        assert_eq!(deep_underflow.update(1.0), 0.0);

        let largest_sub = f64::MIN_POSITIVE.next_down();
        let boundary_input = libm::ldexp(1.0, 53) - 1.0;
        let mut boundary = Integrator::new(min_sub, boundary_input, 0.0);
        assert_eq!(boundary.update(-f64::EPSILON), largest_sub);
        let mut boundary_up = Integrator::new(min_sub, boundary_input, 0.0);
        assert_eq!(boundary_up.update(0.0), f64::MIN_POSITIVE);
    }

    #[test]
    fn division_includes_low_divisor_residual_at_ordinary_and_overflow_halfway_boundaries() {
        let num_mid = [2.0, libm::ldexp(1.0, -51) - libm::ldexp(1.0, -104)];
        let num_below = [2.0, libm::ldexp(1.0, -51) - libm::ldexp(1.0, -103)];

        // Exact overflow midpoint: 2^1024 * (1 - 2^-54) rounds to even (+inf).
        let mut overflow_mid = FirstOrderTransferFunction::new(
            8.0,
            num_mid,
            [f64::MIN_POSITIVE * 0.5, f64::from_bits(1)],
            0.0,
            0.0,
        );
        assert_eq!(overflow_mid.update(1.0), f64::INFINITY);

        // Strictly below overflow midpoint rounds down to f64::MAX.
        let mut overflow_below = FirstOrderTransferFunction::new(
            8.0,
            num_below,
            [f64::MIN_POSITIVE * 0.5, f64::from_bits(1)],
            0.0,
            0.0,
        );
        assert_eq!(overflow_below.update(1.0), f64::MAX);

        // Ordinary halfway boundary: 2 * (1 - 2^-54) rounds to even (2.0); strictly below rounds down.
        let mut ordinary_mid =
            FirstOrderTransferFunction::new(8.0, num_mid, [1.0, libm::ldexp(1.0, -51)], 0.0, 0.0);
        assert_eq!(ordinary_mid.update(1.0), 2.0);

        let mut ordinary_below =
            FirstOrderTransferFunction::new(8.0, num_below, [1.0, libm::ldexp(1.0, -51)], 0.0, 0.0);
        assert_eq!(ordinary_below.update(1.0), 2.0_f64.next_down());

        // Three-component denominator preserves smallest term during halfway rounding.
        let mut three_term_den = SecondOrderTransferFunction::new(
            2.0,
            [1.0 + 2.0 * f64::EPSILON, 3.0 * libm::ldexp(1.0, -106), 0.0],
            [1.0, libm::ldexp(1.0, -53), libm::ldexp(1.0, -107)],
            0.0,
            0.0,
        );
        assert_eq!(three_term_den.update(1.0), 1.0 + f64::EPSILON);

        // Low-divisor contribution determines overflow-boundary rounding (stays finite).
        let mut ovf_low_div = FirstOrderTransferFunction::new(
            2.0,
            [f64::MAX, libm::ldexp(1.0, 971)],
            [1.0, libm::ldexp(1.0, -54)],
            0.0,
            libm::ldexp(1.0, 916) + libm::ldexp(1.0, 864),
        );
        assert_eq!(ovf_low_div.update(1.0), f64::MAX);

        // Omitted low-divisor correction outweighs opposite-sign numerator tail.
        let mut div_outweighs_tail = FirstOrderTransferFunction::new(
            libm::ldexp(1.0, 57),
            [2.0 - libm::ldexp(1.0, -52), 8.0],
            [libm::ldexp(1.0, -1023), libm::ldexp(1.0, -1074)],
            0.0,
            -1.0,
        );
        assert_eq!(div_outweighs_tail.update(1.0), f64::MAX);
    }

    #[test]
    fn delay_line_outputs_samples_delayed_by_n_steps() {
        let mut passthrough = DelayLine::new(0, 42.0);
        assert!(passthrough.is_empty());
        assert_eq!(passthrough.oldest(), None);
        assert_eq!(passthrough.update(7.0), 7.0);

        let mut delay = DelayLine::new(3, 0.0);
        assert_eq!(delay.len(), 3);
        assert!(!delay.is_empty());
        assert_eq!(delay.oldest(), Some(0.0));
        assert_eq!(delay.update(1.0), 0.0);
        assert_eq!(delay.update(2.0), 0.0);
        assert_eq!(delay.update(3.0), 0.0);
        assert_eq!(delay.oldest(), Some(1.0));
        assert_eq!(delay.update(4.0), 1.0);
        assert_eq!(delay.update(5.0), 2.0);
    }
}
