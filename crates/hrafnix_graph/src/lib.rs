//! Loads Hrafnix models and their component dependencies into a graph for simulation to use.

/// Shared component-source diagnostics.
mod diagnostics;
/// Loads a model and the local component files it references, directly or indirectly.
pub mod model_file_loader;
/// Resolved model-tree snapshots with nested built-in and user components.
pub mod model_tree;
/// Builds a resolved [`model_tree::Model`] from loaded model files.
pub mod model_tree_builder;
/// Flattened model snapshots containing evaluated built-in components and shared simulation nodes.
pub mod model_tree_flattened;
/// Flattens a resolved [`model_tree::Model`] into a [`model_tree_flattened::Model`].
pub mod model_tree_flattener;
/// Builds a [`hrafnix_simulation_types::SimulationModel`] from a [`model_tree_flattened::Model`].
pub mod simulation_model_builder;
