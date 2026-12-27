//! Loads Hrafnix models and their component dependencies into a graph for simulation to use.

/// Shared component-source diagnostics.
mod diagnostics;
/// Loads a model and the local component files it references, directly or indirectly.
pub mod model_file_loader;
/// Builds a resolved [`hrafnix_domain::model_tree::Model`] from loaded model files.
pub mod model_tree_builder;
/// Flattens a resolved [`hrafnix_domain::model_tree::Model`] into a [`hrafnix_domain::model_tree_flattened::Model`].
pub mod model_tree_flattener;
/// Builds a [`hrafnix_simulation_types::SimulationModel`] from a [`hrafnix_domain::model_tree_flattened::Model`].
pub mod simulation_model_builder;
