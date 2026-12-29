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

/// Pre-simulation validation, component partitioning, and topological scheduling.
pub mod plan;

pub use plan::ExecutionPlan;
