//! Core simulation component traits and types for Transmission Line Modeling (TLM).
//!
//! Components are classified by their simulation role:
//! - [`QComponent`] (Q-type): reads wave variables from connected C-type nodes and computes
//!   flow and effort variables (e.g., orifices, masses, resistors).
//! - [`CComponent`] (C-type): computes wave variables from connected Q-type flow/effort
//!   variables and internal state (e.g., hydraulic volumes, springs, capacitors).
//! - [`SignalComponent`]: processes directional signal inputs and outputs (e.g., math blocks,
//!   filters, controllers, sources, sensors).
//! - [`PetriNetComponent`]: evaluates discrete state and token flow for Petri-net components.
//!
//! [`SimulationComponent`] wraps any of these trait objects in a single enum returned by
//! component factories.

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

/// Simulation component enum and kind classification.
pub mod component;
/// Simulation execution context and port data types.
pub mod context;
/// Bounded, fallible delay history buffer allocation helpers for simulation components.
pub mod delay_buffer;
/// Executable simulation model containing constructed components and shared nodes.
pub mod model;
/// Shared simulation nodes and their attached port endpoints.
pub mod node;
/// Typed runtime storage for shared simulation nodes.
pub mod node_data;
/// Convenience re-exports for simulation component types and traits.
pub mod prelude;
/// Simulation component traits (`Q`, `C`, `Signal`, and `PetriNet`).
pub mod traits;
/// Shared periodic waveform evaluation helpers for signal components.
pub mod waveform;

pub use component::{SimulationComponent, SimulationComponentKind};
pub use context::{
    ComponentPortBindings, MultiPortBinding, MultiPortHandle, PortAccessError, PortData,
    PortHandle, SimulationContext, SinglePortBinding, ensure_finite,
};
pub use delay_buffer::{MAX_DELAY_BUFFER_BYTES, MAX_DELAY_BUFFER_SAMPLES, allocate_delay_buffer};
pub use model::SimulationModel;
pub use node::{SimulationEndpoint, SimulationNode};
pub use node_data::{
    ElectricNodeData, HydraulicNodeData, HydraulicTemperatureNodeData, NodeData, NodeId, NodeKind,
    PetriNetNodeData, PlanarMechanicalNodeData, PneumaticNodeData, RotationalMechanicalNodeData,
    TranslationalMechanicalNodeData,
};
pub use traits::{CComponent, PetriNetComponent, QComponent, SignalComponent};
pub use waveform::{elapsed_cycles_mod_one_signed, is_periodic_pulse_high};
