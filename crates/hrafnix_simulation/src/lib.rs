//! Transmission Line Modeling (TLM) simulation engine for Hrafnix.
//!
//! Takes an executable [`hrafnix_simulation_types::SimulationModel`], validates runtime node
//! invariants, partitions and topologically sorts components into an [`ExecutionPlan`], and
//! drives the fixed-step simulation lifecycle.
