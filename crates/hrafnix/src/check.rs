//! Project checking subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{discover_model_files, resolve_project_root};
use camino::Utf8Path;
use clap::Args;
use hrafnix_files::cache::FileCache;
use hrafnix_graph::model_file_loader::ModelFileLoader;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// Command-line arguments for the `check` subcommand.
#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Optional path to the Hrafnix project directory.
    pub path: Option<PathBuf>,
}

/// Validates the project manifest and every model in `root` along with its
/// transitive component dependencies.
#[must_use]
pub fn check_project(root: &Utf8Path) -> MessageCollector {
    let store = SharedStringStore::new();
    let file_cache = FileCache::new(store);
    let mut diagnostics = MessageCollector::new();

    match file_cache.read_project_file(root) {
        Ok(project) => {
            if let Err(errors) = project.file().validate() {
                diagnostics.extend(errors);
            }
        }
        Err(error) => {
            diagnostics.push(error);
            return diagnostics;
        }
    }

    let loader = ModelFileLoader::new(file_cache);
    for model_path in discover_model_files(root, &mut diagnostics) {
        let Some(file_name) = model_path.file_name() else {
            continue;
        };
        match loader.load_model(root, Utf8Path::new(file_name)) {
            Ok(model_files) => diagnostics.extend(model_files.validate()),
            Err(error) => diagnostics.push(error),
        }
    }

    diagnostics
}

/// Runs the `check` subcommand, writing diagnostics to standard error.
pub fn run_check(args: &CheckArgs, language: Language) -> ExitCode {
    let mut stderr = std::io::stderr().lock();
    run_check_to_writer(args, language, &mut stderr)
}

/// Runs the `check` subcommand, writing formatted diagnostics to `writer`.
pub fn run_check_to_writer(
    args: &CheckArgs,
    language: Language,
    writer: &mut impl Write,
) -> ExitCode {
    let diagnostics = match resolve_project_root(args.path.as_deref()) {
        Ok(root) => check_project(&root),
        Err(error) => MessageCollector::from(error),
    };
    write_diagnostics(&diagnostics, language, writer)
}
