/// Static definition of the Pressure-temperature source component.
pub mod definition;
/// Simulation implementation of the PneumaticPtSource component.
pub(crate) mod simulation;

pub use definition::{DEFINITION, KEY};
