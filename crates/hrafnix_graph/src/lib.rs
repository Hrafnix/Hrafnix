//! Loads Hrafnix models and their component dependencies into a graph for simulation to use.

/// Shared component-source diagnostics.
mod diagnostics;
/// Loads a model and the local component files it references, directly or indirectly.
pub mod model_file_loader;
