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

/// Single-threaded fixed-step TLM simulation engine lifecycle.
pub mod engine;
/// Pre-simulation validation, component partitioning, and topological scheduling.
pub mod plan;
/// Read-only and writer utilities for single-file `.hxrc` ZIP-backed Zarr stores.
pub mod zip_store;

pub use engine::{
    NoopOutputSink, SimulationConfig, SimulationEngine, SimulationOutputSink, SimulationSummary,
};
pub use plan::ExecutionPlan;
pub use zip_store::{ZipZarrStore, write_store_to_zip};
