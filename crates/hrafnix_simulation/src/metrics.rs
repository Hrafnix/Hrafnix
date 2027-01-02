//! Waveform comparison metrics (`evs`, `r2`, `smape`) and Zarr v3 time-series reading
//! for baseline regression testing.

use crate::zarr_sink::{decode_zarr_path_segment, encode_zarr_path_segment};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_simulation_types::{NodeData, SimulationModel};
use std::collections::BTreeSet;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};
use std::sync::Arc;
use zarrs::array::{Array, ArrayCreateError, ArraySubset};
use zarrs::storage::{ListableStorageTraits, ReadableStorageTraits, StoreKey};

/// Relative/absolute tolerance (`eps * (1 + max(|y|))`) for an exact match on a constant baseline.
const CONSTANT_MATCH_EPS: f64 = 1e-12;
/// Relative/absolute tolerance for verifying that baseline and actual `/time` grids match.
const TIME_GRID_TOL: f64 = 1e-12;
/// Maximum fraction of the local sample spacing allowed as time-grid tolerance on multi-sample grids.
const TIME_GRID_SPACING_FRACTION: f64 = 0.25;
/// Magnitude threshold above which samples are power-of-2 prescaled by `0.25` before differencing
/// to prevent `f64` overflow without introducing significand rounding error.
const OVERFLOW_GUARD_THRESHOLD: f64 = 1.0e300;

/// Computed waveform similarity metrics comparing an actual series against a baseline series.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalMetrics {
    /// Explained Variance Score (`<= 1.0`, `1.0` is ideal).
    pub evs: f64,
    /// Coefficient of Determination R² (`<= 1.0`, `1.0` is ideal).
    pub r2: f64,
    /// Symmetric Mean Absolute Percentage Error on `[0.0, 100.0]` (`0.0` is ideal, in percent).
    pub smape: f64,
}

/// Builds a localized error for an empty time series.
fn empty_series_error() -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Project,
        "simulation_metrics_empty_series",
    )
    .build()
}

/// Builds a localized error for mismatched baseline/actual sample counts.
fn length_mismatch_error(baseline_len: usize, actual_len: usize) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Project,
        "simulation_metrics_length_mismatch",
    )
    .with_param("baseline_len", baseline_len.to_string())
    .with_param("actual_len", actual_len.to_string())
    .build()
}

/// Builds a localized error for a non-finite (`NaN` or infinite) sample.
fn non_finite_error() -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Project,
        "simulation_metrics_non_finite",
    )
    .build()
}

/// Verifies that `baseline_time` and `actual_time` have the same non-empty length,
/// contain only finite values, and agree at every sample within floating-point tolerance.
///
/// For multi-sample grids, the per-sample tolerance is capped at `0.25` of the local baseline
/// sample spacing so grids shifted by a step are rejected even at large timestamps. Single-sample
/// grids have no sample spacing and use the relative/absolute tolerance `TIME_GRID_TOL * (1 + |t|)`.
///
/// # Errors
///
/// Returns a localized [`Message`] on empty series, length mismatch, non-finite values,
/// or timestamp divergence.
pub fn check_time_grid(baseline_time: &[f64], actual_time: &[f64]) -> Result<(), Message> {
    if baseline_time.is_empty() && actual_time.is_empty() {
        return Err(empty_series_error());
    }
    if baseline_time.len() != actual_time.len() {
        return Err(length_mismatch_error(
            baseline_time.len(),
            actual_time.len(),
        ));
    }
    for (&b, &a) in baseline_time.iter().zip(actual_time.iter()) {
        if !b.is_finite() || !a.is_finite() {
            return Err(non_finite_error());
        }
    }
    for (index, (&b, &a)) in baseline_time.iter().zip(actual_time.iter()).enumerate() {
        let base_tol = TIME_GRID_TOL.mul(1.0_f64.add(b.abs()));
        let tol = if baseline_time.len() >= 2 {
            let mut local_spacing = f64::INFINITY;
            if let Some(&prev) = index.checked_sub(1).and_then(|i| baseline_time.get(i)) {
                local_spacing = local_spacing.min(b.sub(prev).abs());
            }
            if let Some(&next) = index.checked_add(1).and_then(|i| baseline_time.get(i)) {
                local_spacing = local_spacing.min(next.sub(b).abs());
            }
            base_tol.min(TIME_GRID_SPACING_FRACTION.mul(local_spacing))
        } else {
            base_tol
        };
        if b.sub(a).abs() > tol {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "simulation_metrics_time_grid_mismatch",
            )
            .with_param("index", index.to_string())
            .with_param("baseline", b.to_string())
            .with_param("actual", a.to_string())
            .build());
        }
    }
    Ok(())
}

/// Computes Explained Variance Score (`evs`), Coefficient of Determination (`r2`), and
/// Symmetric Mean Absolute Percentage Error (`smape` on `0.0..=100.0`, in percent) comparing
/// `actual` against `baseline`.
///
/// Edge-case rules:
/// - Empty or mismatched lengths return an error.
/// - Any `NaN` or infinite sample in either slice returns a `simulation_metrics_non_finite` error.
/// - If `baseline` has zero variance (constant signal), `evs` and `r2` are `1.0` when
///   `max |baseline - actual| <= 1e-12 * (1 + max |baseline|)`, and `-inf` otherwise.
/// - In `smape`, samples where both `baseline == 0.0` and `actual == 0.0` contribute `0.0`.
///
/// # Errors
///
/// Returns a localized [`Message`] if either slice is empty, lengths differ, or any sample
/// is non-finite.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub fn compute_signal_metrics(baseline: &[f64], actual: &[f64]) -> Result<SignalMetrics, Message> {
    if baseline.is_empty() && actual.is_empty() {
        return Err(empty_series_error());
    }
    if baseline.len() != actual.len() {
        return Err(length_mismatch_error(baseline.len(), actual.len()));
    }

    let mut n = 0.0_f64;
    let mut max_abs_y = 0.0_f64;
    let mut max_abs_a = 0.0_f64;
    let mut sum_smape = 0.0_f64;

    for (&y, &a) in baseline.iter().zip(actual.iter()) {
        if !y.is_finite() || !a.is_finite() {
            return Err(non_finite_error());
        }
        n = n.add(1.0);
        let abs_y = y.abs();
        let abs_a = a.abs();
        if abs_y > max_abs_y {
            max_abs_y = abs_y;
        }
        if abs_a > max_abs_a {
            max_abs_a = abs_a;
        }
        let sample_max = abs_y.max(abs_a);
        // Scale each sample pair by its own max magnitude so sMAPE neither overflows at
        // extreme values nor underflows small samples when large samples are present.
        if sample_max > 0.0 {
            let ys_pair = y.div(sample_max);
            let as_pair = a.div(sample_max);
            let denom = ys_pair.abs().add(as_pair.abs());
            if denom > 0.0 {
                sum_smape = sum_smape.add(ys_pair.sub(as_pair).abs().div(denom));
            }
        }
    }

    let baseline_prescale = if max_abs_y > OVERFLOW_GUARD_THRESHOLD {
        0.25_f64
    } else {
        1.0_f64
    };
    let actual_prescale = if max_abs_a > OVERFLOW_GUARD_THRESHOLD {
        0.25_f64
    } else {
        1.0_f64
    };
    let common_prescale = baseline_prescale.min(actual_prescale);
    let baseline_origin = baseline
        .first()
        .copied()
        .unwrap_or(0.0)
        .mul(baseline_prescale);
    let actual_origin = actual.first().copied().unwrap_or(0.0).mul(actual_prescale);

    // Shift each series by its first sample (with an exact power-of-2 prescale only near
    // f64::MAX) so constant offsets cancel exactly, small residuals on large DC offsets are
    // preserved before normalization, and baseline/actual variations keep independent scales.
    let mut baseline_span = 0.0_f64;
    let mut actual_span = 0.0_f64;
    let mut max_abs_err_raw = 0.0_f64;

    for (&y, &a) in baseline.iter().zip(actual.iter()) {
        let baseline_delta = y.mul(baseline_prescale).sub(baseline_origin).abs();
        if baseline_delta > baseline_span {
            baseline_span = baseline_delta;
        }
        let actual_delta = a.mul(actual_prescale).sub(actual_origin).abs();
        if actual_delta > actual_span {
            actual_span = actual_delta;
        }
        let abs_err = y.mul(common_prescale).sub(a.mul(common_prescale)).abs();
        if abs_err > max_abs_err_raw {
            max_abs_err_raw = abs_err;
        }
    }

    let constant_match_tol =
        CONSTANT_MATCH_EPS.mul(common_prescale.add(max_abs_y.mul(common_prescale)));
    let smape = sum_smape.div(n).mul(100.0);

    if baseline_span == 0.0 {
        let (evs, r2) = if max_abs_err_raw <= constant_match_tol {
            (1.0, 1.0)
        } else {
            (f64::NEG_INFINITY, f64::NEG_INFINITY)
        };
        return Ok(SignalMetrics { evs, r2, smape });
    }

    let baseline_norm_scale = baseline_span;
    let actual_norm_scale = if actual_span > 0.0 { actual_span } else { 1.0 };
    let mut count = 0.0_f64;
    let mut baseline_mean = 0.0_f64;
    let mut actual_mean = 0.0_f64;

    for (&y, &a) in baseline.iter().zip(actual.iter()) {
        count = count.add(1.0);
        let baseline_norm = y
            .mul(baseline_prescale)
            .sub(baseline_origin)
            .div(baseline_norm_scale);
        let actual_norm = a
            .mul(actual_prescale)
            .sub(actual_origin)
            .div(actual_norm_scale);
        baseline_mean = baseline_mean.add(baseline_norm.sub(baseline_mean).div(count));
        actual_mean = actual_mean.add(actual_norm.sub(actual_mean).div(count));
    }

    let baseline_common_span = baseline_norm_scale.mul(common_prescale.div(baseline_prescale));
    let actual_common_span = actual_span.mul(common_prescale.div(actual_prescale));
    let (baseline_weight, actual_weight) = if actual_span == 0.0 {
        (1.0, 0.0)
    } else {
        let max_common_span = baseline_common_span.max(actual_common_span);
        if max_common_span == 0.0 {
            (1.0, 0.0)
        } else {
            (
                baseline_common_span.div(max_common_span),
                actual_common_span.div(max_common_span),
            )
        }
    };
    let err_norm_scale = if max_abs_err_raw > 0.0 {
        max_abs_err_raw
    } else {
        1.0
    };

    let mut sum_sq_y_norm = 0.0_f64;
    let mut sum_sq_derr_norm = 0.0_f64;
    let mut sum_sq_err = 0.0_f64;

    for (&y, &a) in baseline.iter().zip(actual.iter()) {
        let baseline_centered = y
            .mul(baseline_prescale)
            .sub(baseline_origin)
            .div(baseline_norm_scale)
            .sub(baseline_mean);
        let actual_centered = a
            .mul(actual_prescale)
            .sub(actual_origin)
            .div(actual_norm_scale)
            .sub(actual_mean);
        sum_sq_y_norm = baseline_centered.mul_add(baseline_centered, sum_sq_y_norm);
        let derr_norm = baseline_weight
            .mul(baseline_centered)
            .sub(actual_weight.mul(actual_centered));
        sum_sq_derr_norm = derr_norm.mul_add(derr_norm, sum_sq_derr_norm);
        let err = y
            .mul(common_prescale)
            .sub(a.mul(common_prescale))
            .div(err_norm_scale);
        sum_sq_err = err.mul_add(err, sum_sq_err);
    }

    let (evs, r2) = if sum_sq_y_norm == 0.0 {
        if max_abs_err_raw <= constant_match_tol {
            (1.0, 1.0)
        } else {
            (f64::NEG_INFINITY, f64::NEG_INFINITY)
        }
    } else {
        let evs = if baseline_weight == 0.0 {
            f64::NEG_INFINITY
        } else {
            1.0_f64.sub(
                sum_sq_derr_norm
                    .div(sum_sq_y_norm)
                    .div(baseline_weight)
                    .div(baseline_weight),
            )
        };
        let r2 = if max_abs_err_raw == 0.0 {
            1.0
        } else if baseline_common_span == 0.0 {
            f64::NEG_INFINITY
        } else {
            let err_scale_ratio = max_abs_err_raw.div(baseline_common_span);
            let mse_over_var = sum_sq_err
                .div(sum_sq_y_norm)
                .mul(err_scale_ratio)
                .mul(err_scale_ratio);
            1.0_f64.sub(mse_over_var)
        };
        (evs, r2)
    };

    Ok(SignalMetrics { evs, r2, smape })
}

/// Precomputed index of signal paths (decoded, relative to `/components/`) defined by a
/// [`SimulationModel`], enabling `O(log N)` signal-reference validation without per-signal scans.
#[derive(Debug, Clone, Default)]
pub struct ModelSignalIndex {
    /// Exact signal paths for fixed-schema port variables (e.g. `"mass/a/position"`).
    fixed_signals: BTreeSet<String>,
    /// Port path prefixes for dynamic-width `SignalND` ports (e.g. `"vec/out"`),
    /// matching any canonical `v<index>` variable suffix.
    dynamic_port_prefixes: BTreeSet<String>,
}

impl ModelSignalIndex {
    /// Builds a signal index from all component port bindings in `model`.
    #[must_use]
    pub fn from_model(model: &SimulationModel) -> Self {
        let mut fixed_signals = BTreeSet::new();
        let mut dynamic_port_prefixes = BTreeSet::new();
        let nodes = model.nodes();

        for (component_path, bindings) in model.port_bindings() {
            let mut comp_prefix = component_path.root().as_str().to_owned();
            for segment in component_path.segments() {
                comp_prefix.push('/');
                comp_prefix.push_str(segment.as_str());
            }

            for single in bindings.single_ports() {
                if let Some(node) = nodes.get(single.node_id().index()) {
                    let port_prefix = format!("{comp_prefix}/{}", single.key().as_str());
                    insert_port_signals(
                        node.kind(),
                        &port_prefix,
                        &mut fixed_signals,
                        &mut dynamic_port_prefixes,
                    );
                }
            }

            for multi in bindings.multi_ports() {
                for (subport_index, &node_id) in multi.node_ids().iter().enumerate() {
                    if let Some(node) = nodes.get(node_id.index()) {
                        let port_prefix =
                            format!("{comp_prefix}/{}/{subport_index}", multi.key().as_str());
                        insert_port_signals(
                            node.kind(),
                            &port_prefix,
                            &mut fixed_signals,
                            &mut dynamic_port_prefixes,
                        );
                    }
                }
            }
        }

        Self {
            fixed_signals,
            dynamic_port_prefixes,
        }
    }

    /// Returns `true` if `signal` (relative to `/components/`) matches a port variable in the model.
    #[must_use]
    pub fn contains(&self, signal: &str) -> bool {
        if self.fixed_signals.contains(signal) {
            return true;
        }
        if let Some((prefix, var_name)) = signal.rsplit_once('/')
            && self.dynamic_port_prefixes.contains(prefix)
            && var_name
                .strip_prefix('v')
                .and_then(parse_canonical_usize)
                .is_some()
        {
            return true;
        }
        false
    }
}

/// Inserts fixed signal paths or a dynamic `SignalND` port prefix for one port node.
fn insert_port_signals(
    kind: hrafnix_simulation_types::NodeKind,
    port_prefix: &str,
    fixed_signals: &mut BTreeSet<String>,
    dynamic_port_prefixes: &mut BTreeSet<String>,
) {
    let data = NodeData::from_kind(kind);
    if let Some(names) = data.static_field_names() {
        for name in names {
            fixed_signals.insert(format!("{port_prefix}/{name}"));
        }
    } else {
        dynamic_port_prefixes.insert(port_prefix.to_owned());
    }
}

/// Parses a canonical base-10 `usize` without leading `+` or redundant leading zeros.
fn parse_canonical_usize(text: &str) -> Option<usize> {
    if text.is_empty()
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return None;
    }
    text.parse::<usize>().ok()
}

/// Reads the 1D `/time` `f64` array from any readable Zarr v3 store (e.g. `ZipZarrStore` or `MemoryStore`).
///
/// # Errors
///
/// Returns a localized [`Message`] if `/time` is missing or cannot be opened or decoded.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub fn read_zarr_time<S>(store: Arc<S>) -> Result<Vec<f64>, Message>
where
    S: ReadableStorageTraits + ListableStorageTraits + 'static,
{
    match read_1d_f64_array(store, "/time")? {
        Some(values) => Ok(values),
        None => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "simulation_zarr_array_not_found",
        )
        .with_param("path", "/time")
        .build()),
    }
}

/// Reads a 1D component signal array (`/components/<signal>`) from a Zarr v3 store.
///
/// Returns `Ok(None)` if no array exists at that path, or `Ok(Some(values))` if present.
/// Each `/`-separated segment of `signal` is encoded with [`encode_zarr_path_segment`].
///
/// # Errors
///
/// Returns a localized [`Message`] if the signal array cannot be opened or decoded.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub fn read_zarr_signal<S>(store: Arc<S>, signal: &str) -> Result<Option<Vec<f64>>, Message>
where
    S: ReadableStorageTraits + ListableStorageTraits + 'static,
{
    let encoded = signal
        .split('/')
        .map(encode_zarr_path_segment)
        .collect::<Vec<_>>()
        .join("/");
    let path = format!("/components/{encoded}");
    read_1d_f64_array(store, &path)
}

/// Lists all recorded component signal paths (decoded, relative to `/components/`) present in a Zarr v3 store.
///
/// # Errors
///
/// Returns a localized [`Message`] if the store cannot be listed or metadata cannot be read.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub fn list_zarr_signals<S>(store: &S) -> Result<Vec<String>, Message>
where
    S: ReadableStorageTraits + ListableStorageTraits,
{
    let keys = store
        .list()
        .map_err(|err| zarr_read_error("/components", &err))?;
    let mut signals = BTreeSet::new();
    for key in keys {
        let key_str = key.as_str();
        let Some(rest) = key_str.strip_prefix("components/") else {
            continue;
        };
        let Some(encoded_signal) = rest.strip_suffix("/zarr.json") else {
            continue;
        };
        let store_key = StoreKey::new(key_str).map_err(|err| zarr_read_error(key_str, &err))?;
        let Some(bytes) = store
            .get(&store_key)
            .map_err(|err| zarr_read_error(key_str, &err))?
        else {
            continue;
        };
        let meta: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|err| zarr_read_error(key_str, &err))?;
        if meta.get("node_type").and_then(serde_json::Value::as_str) != Some("array") {
            continue;
        }
        let decoded = encoded_signal
            .split('/')
            .map(decode_zarr_path_segment)
            .collect::<Vec<_>>()
            .join("/");
        signals.insert(decoded);
    }
    Ok(signals.into_iter().collect())
}

/// Builds a localized `simulation_zarr_array_read` diagnostic.
fn zarr_read_error(path: &str, error: &impl fmt::Display) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "simulation_zarr_array_read",
    )
    .with_param("path", path)
    .with_param("error", error.to_string())
    .build()
}

/// Opens and reads a full 1D `f64` Zarr array at `array_path`, returning `Ok(None)` if missing.
fn read_1d_f64_array<S>(store: Arc<S>, array_path: &str) -> Result<Option<Vec<f64>>, Message>
where
    S: ReadableStorageTraits + ListableStorageTraits + 'static,
{
    let array = match Array::open(store, array_path) {
        Ok(array) => array,
        Err(ArrayCreateError::MissingMetadata) => return Ok(None),
        Err(err) => return Err(zarr_read_error(array_path, &err)),
    };
    let shape = array.shape();
    let [len] = shape else {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "simulation_zarr_array_unexpected_shape",
        )
        .with_param("path", array_path)
        .with_param("shape", format!("{shape:?}"))
        .build());
    };
    let subset = ArraySubset::new_with_shape(vec![*len]);
    array
        .retrieve_array_subset(&subset)
        .map(Some)
        .map_err(|err| zarr_read_error(array_path, &err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_signals_score_perfectly() {
        let base = [0.0, 1.0, 2.5, 4.0, 3.0];
        let m = compute_signal_metrics(&base, &base).unwrap();
        assert!((m.evs - 1.0).abs() < 1e-12);
        assert!((m.r2 - 1.0).abs() < 1e-12);
        assert!(m.smape.abs() < 1e-12);
    }

    #[test]
    fn constant_offset_keeps_evs_perfect_but_lowers_r2() {
        let base = [1.0, 2.0, 3.0, 4.0, 5.0];
        let shifted = [2.0, 3.0, 4.0, 5.0, 6.0];
        let m = compute_signal_metrics(&base, &shifted).unwrap();
        assert!((m.evs - 1.0).abs() < 1e-12);
        assert!(m.r2 < 0.6);
        assert!(m.smape > 10.0);
    }

    #[test]
    fn gain_scaled_waveform_lowers_evs_and_r2() {
        let base = [0.0, 1.0, 2.0];
        let doubled = [0.0, 2.0, 4.0];
        let m_doubled = compute_signal_metrics(&base, &doubled).unwrap();
        assert!(
            m_doubled.evs.abs() < 1e-12,
            "expected evs == 0.0 for 2x gain error, got {}",
            m_doubled.evs
        );
        assert!(
            (m_doubled.r2 + 1.5).abs() < 1e-12,
            "expected r2 == -1.5 for 2x gain error, got {}",
            m_doubled.r2
        );

        let halved = [0.0, 0.5, 1.0];
        let m_halved = compute_signal_metrics(&base, &halved).unwrap();
        assert!(
            (m_halved.evs - 0.75).abs() < 1e-12,
            "expected evs == 0.75 for 0.5x gain error, got {}",
            m_halved.evs
        );
    }

    #[test]
    fn constant_baseline_handles_exact_match_and_mismatch() {
        let flat = [5.0, 5.0, 5.0, 5.0];
        let exact = compute_signal_metrics(&flat, &flat).unwrap();
        assert_eq!(exact.evs, 1.0);
        assert_eq!(exact.r2, 1.0);
        assert_eq!(exact.smape, 0.0);

        let off = [5.0, 5.0, 5.1, 5.0];
        let mismatch = compute_signal_metrics(&flat, &off).unwrap();
        assert_eq!(mismatch.evs, f64::NEG_INFINITY);
        assert_eq!(mismatch.r2, f64::NEG_INFINITY);
        assert!(mismatch.smape > 0.0);
    }

    #[test]
    fn long_constant_baseline_mismatch_returns_neg_infinity() {
        let len = 1_000_000;
        let base = vec![1.0_f64; len];
        let actual = vec![1.01_f64; len];
        let mismatch = compute_signal_metrics(&base, &actual).unwrap();
        assert_eq!(mismatch.evs, f64::NEG_INFINITY);
        assert_eq!(mismatch.r2, f64::NEG_INFINITY);

        let exact = compute_signal_metrics(&base, &base).unwrap();
        assert_eq!(exact.evs, 1.0);
        assert_eq!(exact.r2, 1.0);
    }

    #[test]
    fn large_constant_offset_actual_does_not_erase_baseline_variation() {
        let base = [0.0, 1.0, 2.0];
        let actual = [1e17, 1e17, 1e17];
        let m = compute_signal_metrics(&base, &actual).unwrap();
        assert!(m.evs.abs() < 1e-12, "expected evs ~ 0.0, got {}", m.evs);
        assert!(m.r2 < 0.0, "expected negative r2, got {}", m.r2);

        let huge_actual = [1e200, 1e200, 1e200];
        let m_huge = compute_signal_metrics(&base, &huge_actual).unwrap();
        assert!(
            m_huge.evs.abs() < 1e-12,
            "expected evs ~ 0.0 without underflow, got {}",
            m_huge.evs
        );
        assert!(m_huge.r2 < 0.0, "expected negative r2, got {}", m_huge.r2);
    }

    #[test]
    fn large_constant_offset_preserves_evs_invariance() {
        let base = [0.0, 2.0, 4.0];
        let shifted = [1.0e16, 1.0e16_f64.add(2.0), 1.0e16_f64.add(4.0)];
        let m = compute_signal_metrics(&base, &shifted).unwrap();
        assert!(
            (m.evs - 1.0).abs() < 1e-12,
            "expected evs == 1.0 for exact constant offset, got {}",
            m.evs
        );
        assert!(m.r2 < 0.0, "expected negative r2, got {}", m.r2);
    }

    #[test]
    fn large_dc_offset_small_residual_preserves_r2_precision() {
        let dc = 1.0e12_f64;
        let base = [dc, dc.add(10.0), dc.add(20.0)];
        let actual = [dc.add(1.0), dc.add(11.0), dc.add(21.0)];
        let m = compute_signal_metrics(&base, &actual).unwrap();
        assert!(
            (m.r2 - 0.985).abs() < 1e-12,
            "expected r2 == 0.985, got {}",
            m.r2
        );
        assert!(
            (m.evs - 1.0).abs() < 1e-12,
            "expected evs == 1.0, got {}",
            m.evs
        );
    }

    #[test]
    fn representable_variation_on_large_dc_offset_is_not_treated_as_constant() {
        let dc = 1.0e12_f64;
        let base = [dc, dc.add(1.0), dc.add(2.0)];
        let actual = [dc, dc, dc.add(2.0)];
        let m = compute_signal_metrics(&base, &actual).unwrap();
        assert!(
            (m.r2 - 0.5).abs() < 1e-12,
            "expected r2 == 0.5, got {}",
            m.r2
        );
        assert!(m.evs < 0.9, "expected evs < 0.9, got {}", m.evs);
    }

    #[test]
    fn subnormal_baseline_with_huge_constant_actual_does_not_produce_nan() {
        let tiny = f64::from_bits(1);
        let base = [0.0, tiny, tiny.add(tiny)];
        let actual = [1.0e308, 1.0e308, 1.0e308];
        let m = compute_signal_metrics(&base, &actual).unwrap();
        assert!(m.evs.is_finite() && m.evs.abs() < 1e-12, "got {}", m.evs);
        assert_eq!(m.r2, f64::NEG_INFINITY);
        assert!(m.smape.is_finite());
    }

    #[test]
    fn check_time_grid_rejects_shifted_grid_at_large_timestamps_and_handles_single_sample() {
        let t0 = 1.0e9_f64;
        let dt = 1.0e-4_f64;
        let baseline = [t0, t0.add(dt), t0.add(dt.mul(2.0))];
        let shifted = [t0.add(dt), t0.add(dt.mul(2.0)), t0.add(dt.mul(3.0))];

        assert!(check_time_grid(&baseline, &baseline).is_ok());
        let err = check_time_grid(&baseline, &shifted).unwrap_err();
        assert_eq!(
            err.translate_data().message_key(),
            "simulation_metrics_time_grid_mismatch"
        );

        assert!(check_time_grid(&[t0], &[t0]).is_ok());
        let single_err = check_time_grid(&[t0], &[t0.add(1.0e-2)]).unwrap_err();
        assert_eq!(
            single_err.translate_data().message_key(),
            "simulation_metrics_time_grid_mismatch"
        );
    }

    #[test]
    fn small_amplitude_non_constant_signal_is_not_treated_as_constant() {
        let small = [0.0, 1e-13, 2e-13];
        let dead = [0.0, 0.0, 0.0];
        let m = compute_signal_metrics(&small, &dead).unwrap();
        assert!(m.r2 < 0.0, "expected negative r2, got {}", m.r2);
        assert!(m.evs < 0.1, "expected low evs, got {}", m.evs);
    }

    #[test]
    fn large_finite_values_do_not_overflow_to_nan() {
        let base = [0.0, 1.0e308, -1.0e308, 0.5e308];
        let exact = compute_signal_metrics(&base, &base).unwrap();
        assert!(exact.evs.is_finite() && (exact.evs - 1.0).abs() < 1e-12);
        assert!(exact.r2.is_finite() && (exact.r2 - 1.0).abs() < 1e-12);
        assert!(exact.smape.is_finite() && exact.smape.abs() < 1e-12);

        let inverted = [0.0, -1.0e308, 1.0e308, -0.5e308];
        let diff = compute_signal_metrics(&base, &inverted).unwrap();
        assert!(diff.evs.is_finite() && diff.evs < 0.0);
        assert!(diff.r2.is_finite() && diff.r2 < 0.0);
        assert!(diff.smape.is_finite() && diff.smape > 50.0);

        let mixed_base = [1.0e308, 1.0e-100, 1.0e-100];
        let mixed_actual = [1.0e308, 0.0, 0.0];
        let mixed = compute_signal_metrics(&mixed_base, &mixed_actual).unwrap();
        assert!((mixed.smape - (200.0 / 3.0)).abs() < 1e-12);
    }

    #[test]
    fn f64_max_and_min_extremes_avoid_overflow() {
        let extremes = [f64::MIN, 0.0, f64::MAX];
        let exact = compute_signal_metrics(&extremes, &extremes).unwrap();
        assert!(exact.evs.is_finite() && (exact.evs - 1.0).abs() < 1e-12);
        assert!(exact.r2.is_finite() && (exact.r2 - 1.0).abs() < 1e-12);
        assert!(exact.smape.is_finite() && exact.smape.abs() < 1e-12);

        let inverted = [f64::MAX, 0.0, f64::MIN];
        let opp = compute_signal_metrics(&extremes, &inverted).unwrap();
        assert!(
            (opp.evs + 3.0).abs() < 1e-12,
            "expected evs == -3.0, got {}",
            opp.evs
        );
        assert!(
            (opp.r2 + 3.0).abs() < 1e-12,
            "expected r2 == -3.0, got {}",
            opp.r2
        );
        assert!(
            (opp.smape - (200.0 / 3.0)).abs() < 1e-12,
            "expected smape == 66.666..., got {}",
            opp.smape
        );

        let const_max = [f64::MAX, f64::MAX, f64::MAX];
        let const_min = [f64::MIN, f64::MIN, f64::MIN];
        let const_exact = compute_signal_metrics(&const_max, &const_max).unwrap();
        assert_eq!(const_exact.evs, 1.0);
        assert_eq!(const_exact.r2, 1.0);
        assert_eq!(const_exact.smape, 0.0);

        let const_opp = compute_signal_metrics(&const_max, &const_min).unwrap();
        assert_eq!(const_opp.evs, f64::NEG_INFINITY);
        assert_eq!(const_opp.r2, f64::NEG_INFINITY);
        assert!((const_opp.smape - 100.0).abs() < 1e-12);
    }

    #[test]
    fn subnormal_and_min_positive_series_avoid_underflow_to_nan() {
        let tiny = f64::from_bits(1);
        let base = [0.0, tiny, tiny.add(tiny)];

        let exact = compute_signal_metrics(&base, &base).unwrap();
        assert!((exact.evs - 1.0).abs() < 1e-12, "got {}", exact.evs);
        assert!((exact.r2 - 1.0).abs() < 1e-12, "got {}", exact.r2);
        assert!(exact.smape.abs() < 1e-12, "got {}", exact.smape);

        let doubled = [0.0, tiny.add(tiny), tiny.mul(4.0)];
        let m_doubled = compute_signal_metrics(&base, &doubled).unwrap();
        assert!(m_doubled.evs.abs() < 1e-12, "got {}", m_doubled.evs);
        assert!((m_doubled.r2 + 1.5).abs() < 1e-12, "got {}", m_doubled.r2);
        assert!(m_doubled.smape.is_finite());

        let negated = [0.0, -tiny, -(tiny.add(tiny))];
        let m_neg = compute_signal_metrics(&base, &negated).unwrap();
        assert!((m_neg.evs + 3.0).abs() < 1e-12, "got {}", m_neg.evs);
        assert!((m_neg.r2 + 9.0).abs() < 1e-12, "got {}", m_neg.r2);
        assert!((m_neg.smape - (200.0 / 3.0)).abs() < 1e-12);

        let min_pos = f64::MIN_POSITIVE;
        let mp_base = [0.0, min_pos, min_pos.mul(2.0)];
        let mp_half = [0.0, min_pos.mul(0.5), min_pos];
        let m_mp = compute_signal_metrics(&mp_base, &mp_half).unwrap();
        assert!((m_mp.evs - 0.75).abs() < 1e-12, "got {}", m_mp.evs);
        assert!((m_mp.r2 - 0.375).abs() < 1e-12, "got {}", m_mp.r2);
    }

    #[test]
    fn extreme_cross_scale_ratios_never_produce_nan() {
        let tiny = f64::from_bits(1);

        // Tiny varying baseline vs huge varying actual (prescale asymmetric, baseline_weight -> 0).
        let tiny_base = [0.0, tiny, tiny.add(tiny)];
        let huge_actual = [0.0, 0.5e308, 1.0e308];
        let m1 = compute_signal_metrics(&tiny_base, &huge_actual).unwrap();
        assert_eq!(m1.evs, f64::NEG_INFINITY);
        assert_eq!(m1.r2, f64::NEG_INFINITY);
        assert!(m1.smape.is_finite());

        // Huge varying baseline vs tiny varying actual (actual_weight underflows cleanly to 0).
        let m2 = compute_signal_metrics(&huge_actual, &tiny_base).unwrap();
        assert!(m2.evs.is_finite() && m2.evs.abs() < 1e-12, "got {}", m2.evs);
        assert!(
            m2.r2.is_finite() && (m2.r2 + 1.5).abs() < 1e-12,
            "got {}",
            m2.r2
        );
        assert!(m2.smape.is_finite());

        // Just-below vs just-above OVERFLOW_GUARD_THRESHOLD (asymmetric prescale: 1.0 vs 0.25).
        let below_guard = [0.0, 1.0e299, 2.0e299];
        let above_guard = [0.0, 2.0e301, 4.0e301];
        let m_up = compute_signal_metrics(&below_guard, &above_guard).unwrap();
        assert!(
            (m_up.evs + 39_600.0).abs() < 1e-9,
            "expected evs == -39600.0, got {}",
            m_up.evs
        );
        assert!(m_up.r2.is_finite() && m_up.r2 < -39_600.0);

        let m_down = compute_signal_metrics(&above_guard, &below_guard).unwrap();
        assert!(
            (m_down.evs - 0.009_975).abs() < 1e-12,
            "expected evs == 0.009975, got {}",
            m_down.evs
        );
        assert!(m_down.r2.is_finite() && m_down.r2 < 0.0);
    }

    #[test]
    fn check_time_grid_handles_f64_extremes_and_subnormal_spacing() {
        let wide = [f64::MIN, f64::MAX];
        assert!(check_time_grid(&wide, &wide).is_ok());
        let shifted_wide = [f64::MIN, 0.0];
        assert_eq!(
            check_time_grid(&wide, &shifted_wide)
                .unwrap_err()
                .translate_data()
                .message_key(),
            "simulation_metrics_time_grid_mismatch"
        );

        let tiny = f64::from_bits(1);
        let subnormal = [0.0, tiny, tiny.add(tiny)];
        assert!(check_time_grid(&subnormal, &subnormal).is_ok());
        let shifted_subnormal = [0.0, tiny.add(tiny), tiny.add(tiny)];
        assert_eq!(
            check_time_grid(&subnormal, &shifted_subnormal)
                .unwrap_err()
                .translate_data()
                .message_key(),
            "simulation_metrics_time_grid_mismatch"
        );
    }

    #[test]
    fn rejects_non_finite_and_mismatched_time_grids() {
        let non_finite = compute_signal_metrics(&[1.0, 2.0], &[1.0, f64::NAN]).unwrap_err();
        assert_eq!(
            non_finite.translate_data().message_key(),
            "simulation_metrics_non_finite"
        );
        let mismatch = check_time_grid(&[0.0, 0.1], &[0.0, 0.2]).unwrap_err();
        assert_eq!(
            mismatch.translate_data().message_key(),
            "simulation_metrics_time_grid_mismatch"
        );
    }

    #[test]
    fn read_zarr_signal_distinguishes_missing_from_corrupt() {
        use zarrs::storage::WritableStorageTraits;
        use zarrs::storage::store::MemoryStore;

        let store = Arc::new(MemoryStore::new());
        let missing = read_zarr_signal(Arc::clone(&store), "mass/a/position");
        assert_eq!(missing, Ok(None));

        store
            .set(
                &StoreKey::new("components/mass/a/position/zarr.json").unwrap(),
                b"{not valid json".as_slice().into(),
            )
            .unwrap();
        let corrupt = read_zarr_signal(Arc::clone(&store), "mass/a/position");
        assert_eq!(
            corrupt.unwrap_err().translate_data().message_key(),
            "simulation_zarr_array_read"
        );
    }
}
