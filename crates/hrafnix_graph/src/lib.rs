//! Loads Hrafnix models and their component dependencies into a graph for simulation to use.
//!
//! External callers load and validate files via [`model_file_loader`] or run the full
//! load -> resolve -> flatten -> instantiate pipeline via [`load_simulation_model`].
//! Intermediate tree and flattening representations are crate-private:
//!
//! ```compile_fail
//! use hrafnix_graph::model_tree;
//! ```
//!
//! ```compile_fail
//! use hrafnix_graph::model_tree_flattened;
//! ```

use camino::Utf8Path;
use hrafnix_files::cache::FileCache;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::SimulationModel;
use hrafnix_validation::file_level_validation::FileValidationMode;

/// Shared component-source diagnostics.
mod diagnostics;
/// Loads a model and the local component files it references, directly or indirectly.
pub mod model_file_loader;
/// Resolved model-tree snapshots with nested built-in and user components.
mod model_tree;
/// Builds a resolved [`model_tree::Model`] from loaded model files.
mod model_tree_builder;
/// Flattened model snapshots containing evaluated built-in components and shared simulation nodes.
mod model_tree_flattened;
/// Flattens a resolved [`model_tree::Model`] into a [`model_tree_flattened::Model`].
mod model_tree_flattener;
/// Builds a [`SimulationModel`] from a [`model_tree_flattened::Model`].
mod simulation_model_builder;
#[cfg(test)]
#[allow(clippy::indexing_slicing)]
#[path = "../tests/common/mod.rs"]
mod test_common;

use model_file_loader::ModelFileLoader;

/// Loads a model file and its transitive local component dependencies from `root_path`,
/// verifies file structure and component sources, resolves and flattens the component graph,
/// and builds an executable [`SimulationModel`].
///
/// `model_file` is the model filename under `models/` (for example, `"example.hxm"`).
///
/// Returns `(Some(model), diagnostics)` when construction succeeds (preserving any
/// non-fatal warnings in `diagnostics`), or `(None, diagnostics)` on any file-load,
/// structure-validation, tree-building, flattening, or component-factory error.
#[must_use]
pub fn load_simulation_model(
    file_cache: FileCache,
    root_path: &Utf8Path,
    model_file: &Utf8Path,
) -> (Option<SimulationModel>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();
    match file_cache.read_project_file(root_path) {
        Ok(project) => {
            if let Err(errors) = project.file().validate() {
                diagnostics.extend(errors);
                return (None, diagnostics);
            }
        }
        Err(error) => {
            diagnostics.push(error);
            return (None, diagnostics);
        }
    }

    let loader = ModelFileLoader::new(file_cache);
    let model_files = match loader.load_model(root_path, model_file) {
        Ok(files) => files,
        Err(error) => {
            diagnostics.push(error);
            return (None, diagnostics);
        }
    };

    let validation_diagnostics = model_files.validate_with_mode(FileValidationMode::Structure);
    diagnostics.extend(validation_diagnostics);
    if diagnostics.has_errors() {
        return (None, diagnostics);
    }

    let model_tree = match model_tree_builder::generate_model_tree(&model_files) {
        Ok(tree) => tree,
        Err(errors) => {
            diagnostics.extend(errors);
            return (None, diagnostics);
        }
    };

    let (flattened, flatten_messages) = model_tree_flattener::flatten_model_tree(&model_tree);
    diagnostics.extend(flatten_messages);
    let Some(flattened) = flattened else {
        return (None, diagnostics);
    };

    match simulation_model_builder::build_simulation_model(&flattened) {
        Ok(simulation_model) => (Some(simulation_model), diagnostics),
        Err(errors) => {
            diagnostics.extend(errors);
            (None, diagnostics)
        }
    }
}
