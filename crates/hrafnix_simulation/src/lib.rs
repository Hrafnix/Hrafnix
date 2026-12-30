//! Transmission Line Modeling (TLM) simulation engine for Hrafnix.
//!
//! Takes an executable [`hrafnix_simulation_types::SimulationModel`], validates runtime node
//! invariants, partitions and topologically sorts components into an [`ExecutionPlan`], and
//! drives the fixed-step simulation lifecycle.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::float_cmp,
        clippy::as_conversions,
        clippy::arithmetic_side_effects,
        clippy::float_arithmetic
    )
)]

/// Single-threaded and parallel fixed-step TLM simulation engine lifecycle.
pub mod engine;
/// Waveform comparison metrics (`evs`, `r2`, `smape`) and Zarr v3 time-series readers.
pub mod metrics;
/// Deterministic Monte Carlo sampling and statistical waveform envelopes.
pub mod monte_carlo;
/// Pre-simulation validation, component partitioning, and topological scheduling.
pub mod plan;
#[cfg(test)]
mod test_support;
/// Reusable numerical solvers and filters for TLM and signal components.
pub mod utilities;
/// Zarr v3 chunked time-series output sink.
pub mod zarr_sink;
/// Read-only and writer utilities for single-file `.hxrc` ZIP-backed Zarr stores.
pub mod zip_store;

pub use engine::{
    NoopOutputSink, SimulationConfig, SimulationEngine, SimulationOptions, SimulationOutputSink,
    SimulationSummary,
};
pub use metrics::{
    ModelSignalIndex, SignalMetrics, check_time_grid, compute_signal_metrics, list_zarr_signals,
    read_zarr_signal, read_zarr_time,
};
pub use monte_carlo::{
    DeterministicRng, SignalEnvelope, compute_signal_envelope, inverse_normal_cdf,
    inverse_triangular_cdf, sample_unit_hypercube, select_weighted_index,
    write_monte_carlo_summary_zarr,
};
pub use plan::ExecutionPlan;
pub use utilities::{
    DelayLine, FirstOrderTransferFunction, Integrator, SecondOrderTransferFunction,
    TurbulentFlowFunction,
};
pub use zarr_sink::{
    BATCH_RESULTS_DIR, MONTE_CARLO_RESULTS_DIR, RESULTS_DIR, ResultsCategory,
    SIMULATION_RESULTS_DIR, TEST_RESULTS_DIR, ZarrCompression, ZarrOutputOptions, ZarrOutputSink,
    decode_zarr_path_segment, encode_zarr_path_segment, format_utc_timestamp,
    reserve_timestamped_run_dir, timestamped_results_path, timestamped_results_path_at,
    timestamped_single_file_results_path, timestamped_single_file_results_path_at,
};
pub use zarrs::filesystem::FilesystemStore;
pub use zarrs::storage::store::MemoryStore;
pub use zip_store::{ZipZarrStore, replace_file, write_store_to_zip};
