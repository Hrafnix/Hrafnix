//! Deterministic Monte Carlo sampling (random and Latin Hypercube), statistical
//! waveform envelopes (`mean`, `std`, `min`, `max`, `p05`, `p50`, `p95`), and Zarr v3
//! summary reading/writing.

use crate::zarr_sink::{decode_zarr_path_segment, encode_zarr_path_segment};
use crate::zip_store::write_store_to_zip;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use zarrs::array::codec::GzipCodec;
use zarrs::array::{Array, ArrayBuilder, ArraySubset, FillValue, data_type};
use zarrs::filesystem::FilesystemStore;
use zarrs::group::GroupBuilder;
use zarrs::storage::store::MemoryStore;
use zarrs::storage::{
    ListableStorageTraits, ReadableStorageTraits, ReadableWritableListableStorage, StoreKey,
};

/// Default chunk size for 1D summary envelope arrays.
const SUMMARY_CHUNK_SIZE: u64 = 65_536;
/// Default Gzip level for summary envelope arrays.
const SUMMARY_GZIP_LEVEL: u32 = 3;

/// Deterministic `SplitMix64` PRNG for reproducible Monte Carlo sampling.
#[derive(Debug, Clone)]
pub struct DeterministicRng {
    /// Internal 64-bit `SplitMix` state.
    state: u64,
}

impl DeterministicRng {
    /// Creates a new deterministic RNG seeded with `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Generates the next pseudo-random `u64`.
    #[must_use]
    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Generates a uniform `f64` strictly inside `(0.0, 1.0)` (safe for inverse CDFs).
    #[must_use]
    #[allow(
        clippy::float_arithmetic,
        clippy::cast_precision_loss,
        clippy::as_conversions
    )]
    pub fn next_f64_open(&mut self) -> f64 {
        // 53 bits of mantissa precision, shifted by 0.5 ULP so neither 0.0 nor 1.0 is returned.
        let bits = self.next_u64() >> 11;
        ((bits as f64) + 0.5) / ((1_u64 << 53) as f64)
    }

    /// Performs an in-place Fisher-Yates shuffle on `slice`.
    #[allow(
        clippy::arithmetic_side_effects,
        clippy::cast_possible_truncation,
        clippy::as_conversions,
        clippy::indexing_slicing
    )]
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        if slice.len() <= 1 {
            return;
        }
        for i in (1..slice.len()).rev() {
            let j = (self.next_u64() % ((i + 1) as u64)) as usize;
            slice.swap(i, j);
        }
    }
}

/// Generates `samples` points in `(0, 1)^dims` using either independent random draws (`lhs == false`)
/// or Latin Hypercube Sampling (`lhs == true`).
///
/// Returns a `samples`-length vector where each element has length `dims`.
#[must_use]
#[allow(
    clippy::float_arithmetic,
    clippy::cast_precision_loss,
    clippy::as_conversions,
    clippy::indexing_slicing,
    clippy::needless_range_loop
)]
pub fn sample_unit_hypercube(samples: usize, dims: usize, seed: u64, lhs: bool) -> Vec<Vec<f64>> {
    let mut rng = DeterministicRng::new(seed);
    let mut matrix = vec![vec![0.0_f64; dims]; samples];
    if samples == 0 || dims == 0 {
        return matrix;
    }

    if !lhs {
        for row in &mut matrix {
            for cell in row {
                *cell = rng.next_f64_open();
            }
        }
        return matrix;
    }

    let n_f64 = samples as f64;
    let mut strata: Vec<usize> = (0..samples).collect();
    for dim in 0..dims {
        rng.shuffle(&mut strata);
        for (sample_idx, &stratum) in strata.iter().enumerate() {
            let u = ((stratum as f64) + rng.next_f64_open()) / n_f64;
            matrix[sample_idx][dim] = u.clamp(1e-15, 1.0 - 1e-15);
        }
    }
    matrix
}

/// High-precision rational approximation (Acklam) of the standard normal inverse CDF `Φ⁻¹(p)`
/// for `p` in `(0, 1)`.
#[must_use]
#[allow(clippy::float_arithmetic)]
pub fn inverse_normal_cdf(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239e0,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838e0,
        -2.549_732_539_343_734e0,
        4.374_664_141_464_968e0,
        2.938_163_982_698_783e0,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996e0,
        3.754_408_661_907_416e0,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    let p = p.clamp(1e-15, 1.0 - 1e-15);

    if p < P_LOW {
        let q = (-2.0 * libm::log(p)).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * libm::log(1.0 - p)).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

/// Evaluates the inverse CDF of a triangular distribution on `[min, max]` with peak `mode`.
#[must_use]
#[allow(clippy::float_arithmetic)]
pub fn inverse_triangular_cdf(u: f64, min: f64, mode: f64, max: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let fc = (mode - min) / (max - min);
    if u < fc {
        min + (u * (max - min) * (mode - min)).sqrt()
    } else {
        max - ((1.0 - u) * (max - min) * (max - mode)).sqrt()
    }
}

/// Maps `u` in `(0, 1)` to a discrete choice index in `0..count` using optional relative weights.
#[must_use]
#[allow(
    clippy::float_arithmetic,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::as_conversions,
    clippy::arithmetic_side_effects
)]
pub fn select_weighted_index(u: f64, weights: Option<&[f64]>, count: usize) -> usize {
    if count <= 1 {
        return 0;
    }
    let u = u.clamp(0.0, 1.0 - 1e-15);
    if let Some(w) = weights {
        let total: f64 = w.iter().copied().sum();
        if total > 0.0 {
            let target = u * total;
            let mut acc = 0.0;
            for (idx, &weight) in w.iter().enumerate() {
                acc += weight;
                if target < acc {
                    return idx;
                }
            }
            return count - 1;
        }
    }
    ((u * (count as f64)).floor() as usize).min(count - 1)
}

/// Per-timestep statistical envelope across all Monte Carlo runs for one signal.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalEnvelope {
    /// Sample mean at each timestep.
    pub mean: Vec<f64>,
    /// Population standard deviation at each timestep.
    pub std: Vec<f64>,
    /// Minimum value at each timestep.
    pub min: Vec<f64>,
    /// Maximum value at each timestep.
    pub max: Vec<f64>,
    /// 5th percentile at each timestep.
    pub p05: Vec<f64>,
    /// 50th percentile (median) at each timestep.
    pub p50: Vec<f64>,
    /// 95th percentile at each timestep.
    pub p95: Vec<f64>,
}

/// Computes a [`SignalEnvelope`] across `runs` (each slice is one run's 1D waveform).
///
/// # Errors
///
/// Returns an error if `runs` is empty, waveforms have mismatched lengths, or any value is non-finite.
#[allow(
    clippy::float_arithmetic,
    clippy::cast_precision_loss,
    clippy::as_conversions,
    clippy::indexing_slicing
)]
pub fn compute_signal_envelope(runs: &[Vec<f64>]) -> Result<SignalEnvelope, String> {
    let Some(first) = runs.first() else {
        return Err("cannot compute Monte Carlo envelope from zero runs".to_owned());
    };
    let n_steps = first.len();
    for (idx, run) in runs.iter().enumerate() {
        if run.len() != n_steps {
            return Err(format!(
                "run {idx} length ({}) differs from run 0 length ({n_steps})",
                run.len()
            ));
        }
    }

    let n_runs = runs.len();
    let n_runs_f64 = n_runs as f64;
    let mut mean = Vec::with_capacity(n_steps);
    let mut std = Vec::with_capacity(n_steps);
    let mut min = Vec::with_capacity(n_steps);
    let mut max = Vec::with_capacity(n_steps);
    let mut p05 = Vec::with_capacity(n_steps);
    let mut p50 = Vec::with_capacity(n_steps);
    let mut p95 = Vec::with_capacity(n_steps);
    let mut col = Vec::with_capacity(n_runs);

    for step in 0..n_steps {
        col.clear();
        let mut sum = 0.0;
        for run in runs {
            let v = run[step];
            if !v.is_finite() {
                return Err(format!("non-finite sample at timestep {step}"));
            }
            sum += v;
            col.push(v);
        }
        let m = sum / n_runs_f64;
        let var = col.iter().map(|&v| (v - m) * (v - m)).sum::<f64>() / n_runs_f64;
        col.sort_by(f64::total_cmp);

        mean.push(m);
        std.push(var.sqrt());
        min.push(col[0]);
        max.push(*col.last().unwrap_or(&col[0]));
        p05.push(percentile_sorted(&col, 0.05));
        p50.push(percentile_sorted(&col, 0.50));
        p95.push(percentile_sorted(&col, 0.95));
    }

    Ok(SignalEnvelope {
        mean,
        std,
        min,
        max,
        p05,
        p50,
        p95,
    })
}

/// Linear-interpolated quantile `q` in `[0, 1]` on a non-empty sorted slice.
#[allow(
    clippy::float_arithmetic,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing
)]
fn percentile_sorted(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    if n == 1 {
        return sorted[0];
    }
    let pos = q * ((n - 1) as f64);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - (lo as f64);
    sorted[lo] + frac * (sorted[hi] - sorted[lo])
}

/// Reads the 1D `/time` `f64` array from any readable Zarr v3 store.
///
/// # Errors
///
/// Returns an error description if `/time` cannot be opened or decoded.
pub fn read_zarr_time<S>(store: Arc<S>) -> Result<Vec<f64>, String>
where
    S: ReadableStorageTraits + ListableStorageTraits + 'static,
{
    read_1d_f64_array(store, "/time")
}

/// Reads a 1D component signal array (`/components/<signal>`) from a Zarr v3 store.
///
/// # Errors
///
/// Returns an error description if the signal array is missing or cannot be decoded.
pub fn read_zarr_signal<S>(store: Arc<S>, signal: &str) -> Result<Vec<f64>, String>
where
    S: ReadableStorageTraits + ListableStorageTraits + 'static,
{
    let encoded = signal
        .split('/')
        .map(encode_zarr_path_segment)
        .collect::<Vec<_>>()
        .join("/");
    read_1d_f64_array(store, &format!("/components/{encoded}"))
}

/// Lists all recorded component signal paths (decoded, relative to `/components/`) in a Zarr store.
///
/// # Errors
///
/// Returns an error description if the store cannot be listed or metadata cannot be parsed.
pub fn list_zarr_signals<S>(store: &S) -> Result<Vec<String>, String>
where
    S: ReadableStorageTraits + ListableStorageTraits,
{
    let keys = store
        .list()
        .map_err(|err| format!("failed to list Zarr store: {err}"))?;
    let mut signals = BTreeSet::new();
    for key in keys {
        let key_str = key.as_str();
        let Some(rest) = key_str.strip_prefix("components/") else {
            continue;
        };
        let Some(encoded_signal) = rest.strip_suffix("/zarr.json") else {
            continue;
        };
        let store_key =
            StoreKey::new(key_str).map_err(|err| format!("invalid Zarr key '{key_str}': {err}"))?;
        let Some(bytes) = store
            .get(&store_key)
            .map_err(|err| format!("failed to read '{key_str}': {err}"))?
        else {
            continue;
        };
        let meta: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|err| format!("invalid JSON in '{key_str}': {err}"))?;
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

/// Writes a Monte Carlo statistical summary Zarr v3 store at `output_path`:
/// - `/time`
/// - `/components/<signal>/{mean,std,min,max,p05,p50,p95}`
///
/// When `single_file` is true, writes a `.hxrc` ZIP archive; otherwise writes a `.hxr` directory.
///
/// # Errors
///
/// Returns an error description if the store or any array cannot be created or written.
pub fn write_monte_carlo_summary_zarr(
    output_path: &Path,
    single_file: bool,
    time: &[f64],
    envelopes: &BTreeMap<String, SignalEnvelope>,
) -> Result<(), String> {
    if single_file {
        let mem = Arc::new(MemoryStore::new());
        let storage: ReadableWritableListableStorage = mem.clone();
        populate_summary_store(&storage, time, envelopes)?;
        write_store_to_zip(mem.as_ref(), output_path)
    } else {
        let fs_store = FilesystemStore::new(output_path)
            .map_err(|err| format!("failed to create '{}': {err}", output_path.display()))?;
        let storage: ReadableWritableListableStorage = Arc::new(fs_store);
        populate_summary_store(&storage, time, envelopes)
    }
}

/// Populates a Zarr v3 store with `/time` and `/components/<signal>/{mean,std,min,max,p05,p50,p95}`.
fn populate_summary_store(
    storage: &ReadableWritableListableStorage,
    time: &[f64],
    envelopes: &BTreeMap<String, SignalEnvelope>,
) -> Result<(), String> {
    let mut created_groups = BTreeSet::new();
    create_group_once(storage, "/", &mut created_groups)?;
    create_group_once(storage, "/components", &mut created_groups)?;
    write_1d_f64_array(storage, "/time", time)?;

    for (signal, env) in envelopes {
        let mut current = String::from("/components");
        for seg in signal.split('/') {
            current.push('/');
            current.push_str(&encode_zarr_path_segment(seg));
            create_group_once(storage, &current, &mut created_groups)?;
        }
        for (stat_name, data) in [
            ("mean", &env.mean),
            ("std", &env.std),
            ("min", &env.min),
            ("max", &env.max),
            ("p05", &env.p05),
            ("p50", &env.p50),
            ("p95", &env.p95),
        ] {
            write_1d_f64_array(storage, &format!("{current}/{stat_name}"), data)?;
        }
    }
    Ok(())
}

/// Creates a Zarr v3 group if it has not yet been created in this store.
fn create_group_once(
    storage: &ReadableWritableListableStorage,
    path: &str,
    created: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !created.insert(path.to_owned()) {
        return Ok(());
    }
    let group = GroupBuilder::new()
        .build(Arc::clone(storage), path)
        .map_err(|err| format!("failed to build Zarr group '{path}': {err}"))?;
    group
        .store_metadata()
        .map_err(|err| format!("failed to store Zarr group '{path}': {err}"))
}

/// Creates and writes a 1D `f64` Zarr v3 array at `path`.
#[allow(clippy::as_conversions)]
fn write_1d_f64_array(
    storage: &ReadableWritableListableStorage,
    path: &str,
    values: &[f64],
) -> Result<(), String> {
    let len = values.len() as u64;
    let chunk_len = len.clamp(1, SUMMARY_CHUNK_SIZE);
    let codec = GzipCodec::new(SUMMARY_GZIP_LEVEL)
        .map_err(|err| format!("failed to build Gzip codec: {err}"))?;
    let array = ArrayBuilder::new(
        vec![len],
        vec![chunk_len],
        data_type::float64(),
        FillValue::from(f64::NAN),
    )
    .bytes_to_bytes_codecs(vec![Arc::new(codec)])
    .build(Arc::clone(storage), path)
    .map_err(|err| format!("failed to build Zarr array '{path}': {err}"))?;
    array
        .store_metadata()
        .map_err(|err| format!("failed to store metadata for '{path}': {err}"))?;
    if !values.is_empty() {
        let subset = ArraySubset::new_with_shape(vec![len]);
        array
            .store_array_subset(&subset, values)
            .map_err(|err| format!("failed to write values for '{path}': {err}"))?;
    }
    Ok(())
}

/// Opens and reads a full 1D `f64` Zarr array at `array_path`.
fn read_1d_f64_array<S>(store: Arc<S>, array_path: &str) -> Result<Vec<f64>, String>
where
    S: ReadableStorageTraits + ListableStorageTraits + 'static,
{
    let array = Array::open(store, array_path)
        .map_err(|err| format!("failed to open Zarr array '{array_path}': {err}"))?;
    let shape = array.shape();
    let [len] = shape else {
        return Err(format!(
            "expected 1D array at '{array_path}', got shape {shape:?}"
        ));
    };
    let subset = ArraySubset::new_with_shape(vec![*len]);
    array
        .retrieve_array_subset(&subset)
        .map_err(|err| format!("failed to read Zarr array '{array_path}': {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn lhs_samples_one_point_per_stratum_and_is_deterministic() {
        let a = sample_unit_hypercube(10, 3, 42, true);
        let b = sample_unit_hypercube(10, 3, 42, true);
        assert_eq!(a, b);
        for dim in 0..3 {
            let mut strata: Vec<usize> = a
                .iter()
                .map(|row| (row[dim] * 10.0).floor() as usize)
                .collect();
            strata.sort_unstable();
            assert_eq!(strata, (0..10).collect::<Vec<_>>());
        }
    }

    #[test]
    fn inverse_normal_cdf_matches_reference_quantiles() {
        assert!(inverse_normal_cdf(0.5).abs() < 1e-9);
        assert!((inverse_normal_cdf(0.841_344_746) - 1.0).abs() < 1e-6);
        assert!((inverse_normal_cdf(0.025) + 1.959_963_984).abs() < 1e-6);
    }

    #[test]
    fn envelope_and_summary_zarr_round_trip() {
        let runs = vec![
            vec![1.0, 10.0],
            vec![2.0, 20.0],
            vec![3.0, 30.0],
            vec![4.0, 40.0],
            vec![5.0, 50.0],
        ];
        let env = compute_signal_envelope(&runs).unwrap();
        assert!((env.mean[0] - 3.0).abs() < 1e-12);
        assert!((env.p50[1] - 30.0).abs() < 1e-12);
        assert_eq!(env.min, vec![1.0, 10.0]);
        assert_eq!(env.max, vec![5.0, 50.0]);

        let dir =
            std::env::temp_dir().join(format!("hrafnix_mc_summary_{}.hxrc", std::process::id()));
        drop(std::fs::remove_file(&dir));
        let mut envelopes = BTreeMap::new();
        envelopes.insert("mass/a/position".to_owned(), env);
        write_monte_carlo_summary_zarr(&dir, true, &[0.0, 0.1], &envelopes).unwrap();

        let zip = Arc::new(crate::ZipZarrStore::open(&dir).unwrap());
        assert_eq!(read_zarr_time(Arc::clone(&zip)).unwrap(), vec![0.0, 0.1]);
        assert_eq!(
            read_zarr_signal(Arc::clone(&zip), "mass/a/position/mean").unwrap(),
            vec![3.0, 30.0]
        );
        drop(std::fs::remove_file(&dir));
    }
}
