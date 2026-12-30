//! Project batch simulation subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{discover_batch_files, resolve_project_root};
use camino::Utf8Path;
use clap::Args;
use hrafnix_common::paths::get_batch_relative_path;
use hrafnix_files::cache::FileCache;
use hrafnix_files::data::batch::{BatchCase, BatchFile};
use hrafnix_files::formats::batch::read_batch_file;
use hrafnix_graph::load_simulation_model_with_parameters;
use hrafnix_keys::FileNameKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path as DiagnosticPath;
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_simulation::{
    ResultsCategory, SimulationEngine, SimulationOptions, SimulationSummary, ZarrOutputOptions,
    ZarrOutputSink, reserve_timestamped_run_dir,
};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// Command-line arguments for the `batch` subcommand.
#[derive(Debug, Args)]
pub struct BatchArgs {
    /// Optional path to the Hrafnix project directory.
    pub path: Option<PathBuf>,
    /// Optional batch filename under `batch/` to run (defaults to all batch files).
    #[arg(long)]
    pub batch: Option<String>,
    /// Optional specific case name to run within the selected batch file(s).
    #[arg(long)]
    pub case: Option<String>,
    /// Number of worker threads for parallel TLM C/Q phases (`0` = auto).
    #[arg(long, default_value_t = 0)]
    pub threads: usize,
    /// Write each result as a single-file `.hxrc` archive instead of a `.hxr` folder.
    #[arg(long)]
    pub single_file: bool,
    /// Print one result path per line.
    #[arg(long)]
    pub print_result_path: bool,
}

/// Completed simulation run for one batch case.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchCaseRun {
    /// Batch filename under `batch/`.
    pub batch_file: String,
    /// Optional case name (`None` for an implicit single-case batch file).
    pub case_name: Option<String>,
    /// Path where the Zarr v3 output store was written.
    pub output_path: PathBuf,
    /// Timing summary of the completed simulation.
    pub summary: SimulationSummary,
}

/// Runs all selected batch specifications in `root`, writing Zarr v3 results under `results/`.
#[must_use]
pub fn batch_project(root: &Utf8Path, args: &BatchArgs) -> (Vec<BatchCaseRun>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();
    let store = SharedStringStore::new();
    let file_cache = FileCache::new(store);

    match file_cache.read_project_file(root) {
        Ok(project) => {
            if let Err(errors) = project.file().validate() {
                diagnostics.extend(errors);
                return (Vec::new(), diagnostics);
            }
        }
        Err(error) => {
            diagnostics.push(error);
            return (Vec::new(), diagnostics);
        }
    }

    let batch_files: Vec<String> = if let Some(ref batch) = args.batch {
        vec![batch.clone()]
    } else {
        discover_batch_files(root, &mut diagnostics)
            .into_iter()
            .filter_map(|path| path.file_name().map(ToOwned::to_owned))
            .collect()
    };

    let mut runs = Vec::new();
    let zarr_options = ZarrOutputOptions::new();
    let run_options = SimulationOptions::new().with_num_threads(args.threads);

    for file_name in batch_files {
        let batch_rel_path = get_batch_relative_path(Utf8Path::new(&file_name));
        let batch_diag_path = DiagnosticPath::new(batch_rel_path.as_str());

        let batch_file = match read_batch_file(root, Utf8Path::new(&file_name)) {
            Ok(bf) => bf,
            Err(error) => {
                diagnostics.extend_with_file_path(&batch_diag_path, MessageCollector::from(error));
                continue;
            }
        };
        if let Err(errors) = batch_file.validate() {
            diagnostics.extend_with_file_path(&batch_diag_path, errors);
            continue;
        }

        let Some(batch_stem) = Utf8Path::new(&file_name).file_stem() else {
            continue;
        };

        let selected_cases = match select_cases(&batch_file, args.case.as_deref(), &file_name) {
            Ok(cases) => cases,
            Err(err) => {
                diagnostics.extend_with_file_path(&batch_diag_path, MessageCollector::from(err));
                continue;
            }
        };

        let batch_key = match FileNameKey::new(batch_stem.into()) {
            Ok(key) => key,
            Err(error) => {
                diagnostics.extend_with_file_path(&batch_diag_path, MessageCollector::from(error));
                continue;
            }
        };

        let run_dir = match reserve_timestamped_run_dir(
            root.as_std_path(),
            ResultsCategory::Batch,
            &batch_key,
        ) {
            Ok(dir) => dir,
            Err(errors) => {
                diagnostics.extend_with_file_path(&batch_diag_path, errors);
                continue;
            }
        };

        let mut wrote_any = false;
        for case in selected_cases {
            let case_name = case.map(|c| c.name().as_str().to_owned());
            let params = batch_file.resolved_parameters(case);

            let (loaded, load_diagnostics) = load_simulation_model_with_parameters(
                file_cache.clone(),
                root,
                Utf8Path::new(batch_file.model()),
                &params,
            );
            diagnostics.extend_with_file_path(&batch_diag_path, load_diagnostics);
            let Some(mut sim_model) = loaded else {
                continue;
            };

            let case_key = match case_name.as_deref() {
                Some(name) => match FileNameKey::new(name.into()) {
                    Ok(key) => key,
                    Err(error) => {
                        diagnostics
                            .extend_with_file_path(&batch_diag_path, MessageCollector::from(error));
                        continue;
                    }
                },
                None => batch_key.clone(),
            };
            let (mut sink, output_path) = match ZarrOutputSink::for_run_case(
                &run_dir,
                &case_key,
                args.single_file,
                zarr_options.clone(),
            ) {
                Ok(pair) => pair,
                Err(errors) => {
                    diagnostics.extend_with_file_path(&batch_diag_path, errors);
                    continue;
                }
            };

            match SimulationEngine::run(&mut sim_model, &run_options, &mut sink) {
                Ok(summary) => {
                    wrote_any = true;
                    runs.push(BatchCaseRun {
                        batch_file: file_name.clone(),
                        case_name,
                        output_path,
                        summary,
                    });
                }
                Err(errors) => diagnostics.extend_with_file_path(&batch_diag_path, errors),
            }
        }
        if !wrote_any {
            drop(std::fs::remove_dir(&run_dir));
        }
    }

    (runs, diagnostics)
}

/// Selects matching cases from `batch_file`, or returns `files_batch_unknown_case`.
fn select_cases<'a>(
    batch_file: &'a BatchFile,
    case_filter: Option<&str>,
    file_name: &str,
) -> Result<Vec<Option<&'a BatchCase>>, Message> {
    if batch_file.cases().is_empty() {
        if let Some(requested) = case_filter {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_batch_unknown_case",
            )
            .with_param("case", requested)
            .with_param("batch", file_name)
            .build());
        }
        return Ok(vec![None]);
    }
    if let Some(requested) = case_filter {
        let Some(found) = batch_file
            .cases()
            .iter()
            .find(|c| c.name().as_str() == requested)
        else {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_batch_unknown_case",
            )
            .with_param("case", requested)
            .with_param("batch", file_name)
            .build());
        };
        return Ok(vec![Some(found)]);
    }
    Ok(batch_file.cases().iter().map(Some).collect())
}

/// Runs the `batch` subcommand, writing results to stdout and diagnostics to stderr.
pub fn run_batch(args: &BatchArgs, language: Language) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_batch_to_writers(args, language, &mut stdout, &mut stderr)
}

/// Runs the `batch` subcommand, writing results to `stdout` and diagnostics to `stderr`.
pub fn run_batch_to_writers(
    args: &BatchArgs,
    language: Language,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    let (runs, diagnostics) = match resolve_project_root(args.path.as_deref()) {
        Ok(root) => batch_project(&root, args),
        Err(error) => (Vec::new(), MessageCollector::from(error)),
    };

    for run in &runs {
        if args.print_result_path {
            drop(writeln!(stdout, "{}", run.output_path.display()));
        } else {
            let label = match &run.case_name {
                Some(case) => format!("{}::{case}", run.batch_file),
                None => run.batch_file.clone(),
            };
            drop(writeln!(stdout, "{label} -> {}", run.output_path.display()));
        }
    }

    write_diagnostics(&diagnostics, language, stderr)
}
