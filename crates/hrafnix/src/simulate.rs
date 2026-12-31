//! Project simulation subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{discover_model_files, resolve_project_root};
use camino::Utf8Path;
use clap::Args;
use hrafnix_common::paths::get_model_relative_path;
use hrafnix_files::cache::FileCache;
use hrafnix_graph::load_simulation_model;
use hrafnix_keys::FileNameKey;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path as DiagnosticPath;
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_simulation::{
    SimulationEngine, SimulationOptions, SimulationSummary, ZarrOutputOptions, ZarrOutputSink,
};
use hrafnix_translation::generate_translation_map;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Command-line arguments for the `simulate` subcommand.
#[derive(Debug, Args)]
pub struct SimulateArgs {
    /// Optional path to the Hrafnix project directory.
    pub path: Option<PathBuf>,
    /// Optional model filename under `models/` to simulate (defaults to all models).
    #[arg(long)]
    pub model: Option<String>,
    /// Number of worker threads for parallel TLM C/Q phases (`0` = auto).
    #[arg(long, default_value_t = 0)]
    pub threads: usize,
    /// Write results as a single-file `.hxrc` result container instead of a `.hxr` folder.
    #[arg(long)]
    pub single_file: bool,
    /// Print one result path per line. Project paths containing line breaks are rejected.
    #[arg(long)]
    pub print_result_path: bool,
}

/// Result of a single simulated model file.
#[derive(Debug, Clone, PartialEq)]
pub struct SimulatedModelRun {
    /// Model filename under `models/`.
    pub model_file: String,
    /// Path where the Zarr v3 output store was written.
    pub output_path: PathBuf,
    /// Timing summary of the completed simulation.
    pub summary: SimulationSummary,
}

/// Loads and simulates the selected model(s) in `root`, writing Zarr v3 outputs and returning
/// completed runs alongside any collected diagnostics.
#[must_use]
pub fn simulate_project(
    root: &Utf8Path,
    args: &SimulateArgs,
) -> (Vec<SimulatedModelRun>, MessageCollector) {
    simulate_project_with_interrupt(root, args, None)
}

/// Runs the selected models until they finish or an archive run is interrupted.
fn simulate_project_with_interrupt(
    root: &Utf8Path,
    args: &SimulateArgs,
    interrupt_flag: Option<&Arc<AtomicBool>>,
) -> (Vec<SimulatedModelRun>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();
    if args.print_result_path && root.as_str().contains(['\n', '\r']) {
        diagnostics.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "hrafnix_simulate_result_path_line_break",
            )
            .build(),
        );
        return (Vec::new(), diagnostics);
    }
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

    let model_files: Vec<String> = if let Some(ref model) = args.model {
        vec![model.clone()]
    } else {
        discover_model_files(root, &mut diagnostics)
            .into_iter()
            .filter_map(|path| path.file_name().map(ToOwned::to_owned))
            .collect()
    };

    let mut runs = Vec::new();
    let options = ZarrOutputOptions::new();
    let run_options = SimulationOptions::new().with_num_threads(args.threads);

    for file_name in model_files {
        if is_interrupted(interrupt_flag) {
            break;
        }
        let model_rel_path = get_model_relative_path(Utf8Path::new(&file_name));
        let model_file_path = DiagnosticPath::new(model_rel_path.as_str());

        let (loaded, load_diagnostics) =
            load_simulation_model(file_cache.clone(), root, Utf8Path::new(&file_name));
        diagnostics.extend_with_file_path(&model_file_path, load_diagnostics);
        if is_interrupted(interrupt_flag) {
            break;
        }
        let Some(mut sim_model) = loaded else {
            continue;
        };

        let model_key = match FileNameKey::from_file_name(&file_name, "hxm") {
            Ok(key) => key,
            Err(error) => {
                diagnostics.extend_with_file_path(&model_file_path, MessageCollector::from(error));
                continue;
            }
        };

        let sink_result = if args.single_file {
            ZarrOutputSink::for_project_single_file_results(
                root.as_std_path(),
                &model_key,
                options.clone(),
            )
        } else {
            ZarrOutputSink::for_project_results(root.as_std_path(), &model_key, options.clone())
        };
        let (mut sink, output_path) = match sink_result {
            Ok(pair) => pair,
            Err(errors) => {
                diagnostics.extend_with_file_path(&model_file_path, errors);
                continue;
            }
        };
        if let Some(flag) = interrupt_flag {
            sink = sink.with_interrupt_flag(Arc::clone(flag));
        }

        match SimulationEngine::run(&mut sim_model, &run_options, &mut sink) {
            Ok(summary) => runs.push(SimulatedModelRun {
                model_file: file_name,
                output_path,
                summary,
            }),
            Err(errors) => diagnostics.extend_with_file_path(&model_file_path, errors),
        }
    }

    (runs, diagnostics)
}

/// Runs the `simulate` subcommand, writing completion notices to stdout and diagnostics to stderr.
pub fn run_simulate(args: &SimulateArgs, language: Language) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    if !args.single_file {
        return run_simulate_to_writers(args, language, &mut stdout, &mut stderr);
    }

    let flag = Arc::new(AtomicBool::new(false));
    let handler_flag = Arc::clone(&flag);
    if let Err(error) = ctrlc::set_handler(move || handler_flag.store(true, Ordering::Relaxed)) {
        let diagnostics = MessageCollector::from(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "hrafnix_simulate_interrupt_handler_failed",
            )
            .with_extra_detail(Some(error.to_string().into()))
            .build(),
        );
        return write_diagnostics(&diagnostics, language, &mut stderr);
    }

    run_simulate_with_interrupt(args, language, &mut stdout, &mut stderr, Some(&flag))
}

/// Runs the `simulate` subcommand, writing completion notices to `stdout` and diagnostics to `stderr`.
pub fn run_simulate_to_writers(
    args: &SimulateArgs,
    language: Language,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    run_simulate_with_interrupt(args, language, stdout, stderr, None)
}

/// Runs the command with an optional interrupt flag and maps cancellation to exit code 130.
fn run_simulate_with_interrupt(
    args: &SimulateArgs,
    language: Language,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
    interrupt_flag: Option<&Arc<AtomicBool>>,
) -> ExitCode {
    let (runs, diagnostics) = match resolve_project_root(args.path.as_deref()) {
        Ok(root) => simulate_project_with_interrupt(&root, args, interrupt_flag),
        Err(error) => (Vec::new(), MessageCollector::from(error)),
    };

    if args.print_result_path {
        for run in &runs {
            if writeln!(stdout, "{}", run.output_path.display()).is_err() {
                return ExitCode::FAILURE;
            }
        }
    } else if !runs.is_empty() {
        let store = SharedStringStore::new();
        let translations = generate_translation_map(&store);
        let template = translations
            .get_translation("hrafnix_simulate_completed", language.code(), None)
            .map_or_else(
                || "Simulated '%{model}' (%{steps} steps) -> '%{output}'".to_owned(),
                |s| s.as_str().to_owned(),
            );

        for run in &runs {
            let line = template
                .replace("%{model}", &run.model_file)
                .replace("%{steps}", &run.summary.steps_completed().to_string())
                .replace("%{output}", &run.output_path.display().to_string());
            if writeln!(stdout, "{line}").is_err() {
                return ExitCode::FAILURE;
            }
        }
    }

    let exit_code = write_diagnostics(&diagnostics, language, stderr);
    if is_interrupted(interrupt_flag) {
        ExitCode::from(130)
    } else {
        exit_code
    }
}

/// Returns whether the optional signal handler requested interruption.
fn is_interrupted(flag: Option<&Arc<AtomicBool>>) -> bool {
    flag.is_some_and(|flag| flag.load(Ordering::Relaxed))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::build_command;
    use crate::new::create_project;
    use camino::Utf8PathBuf;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    const EMPTY_MODEL_HXM: &str = r#"{
  "file-version": "1",
  "model": {
    "metadata": {
      "display-name": "Empty Demo",
      "description": "Minimal model for CLI simulation test",
      "author": "Hrafnix",
      "minimum-version-major": 0,
      "minimum-version-minor": 1
    },
    "parameter_definition": [],
    "variable_definition": [],
    "constraint_definition": [],
    "foreground_decorations": [],
    "background_decorations": [],
    "global_settings": [
      {
        "key": "g_start_time",
        "type": "number_with_units",
        "definition": {
          "description": "Simulation start time",
          "default": "0.0",
          "constraint": { "type": "min", "min": 0.0, "inclusive": true },
          "preferred_unit": "time_second"
        },
        "value": "0.0",
        "units": "u_time_second"
      },
      {
        "key": "g_stop_time",
        "type": "number_with_units",
        "definition": {
          "description": "Simulation stop time",
          "default": "10.0",
          "constraint": { "type": "min", "min": 0.0, "inclusive": false },
          "preferred_unit": "time_second"
        },
        "value": "0.005",
        "units": "u_time_second"
      },
      {
        "key": "g_time_step",
        "type": "number_with_units",
        "definition": {
          "description": "Simulation time step",
          "default": "0.001",
          "constraint": { "type": "min", "min": 0.0, "inclusive": false },
          "preferred_unit": "time_second"
        },
        "value": "0.001",
        "units": "u_time_second"
      }
    ],
    "components": [],
    "connections": [],
    "translations": {
      "language": "en",
      "translations": {}
    }
  }
}"#;

    fn temp_project_dir(label: &str) -> Utf8PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "hrafnix_cli_sim_{label}_{}_{id}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&path));
        Utf8PathBuf::from_path_buf(path).unwrap()
    }

    #[test]
    fn simulate_help_renders_localized_flags() {
        let command = build_command(Language::En);
        let error = command
            .try_get_matches_from(["hrafnix", "simulate", "--help"])
            .unwrap_err();
        let help = error.to_string();
        assert!(help.contains("--model"));
        assert!(help.contains("--threads"));
        assert!(!help.contains("--output"));
        assert!(!help.contains("hrafnix_simulate_"));
    }

    #[test]
    fn simulate_runs_empty_model_and_writes_timestamped_zarr_under_results() {
        let root = temp_project_dir("empty_model");
        create_project(&root, Some("sim_demo")).unwrap();
        fs::write(
            root.as_std_path().join("models").join("demo.hxm"),
            EMPTY_MODEL_HXM,
        )
        .unwrap();

        let args = SimulateArgs {
            path: Some(root.as_std_path().to_path_buf()),
            model: Some("demo.hxm".to_owned()),
            threads: 1,
            single_file: false,
            print_result_path: false,
        };

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run_simulate_to_writers(&args, Language::En, &mut stdout, &mut stderr);
        assert_eq!(
            code,
            ExitCode::SUCCESS,
            "stderr={}",
            String::from_utf8_lossy(&stderr)
        );

        let out_text = String::from_utf8(stdout).unwrap();
        assert!(out_text.contains("Simulated 'demo.hxm' (5 steps)"));
        let expected_prefix = format!(
            "results{}simulation{}demo_",
            std::path::MAIN_SEPARATOR,
            std::path::MAIN_SEPARATOR
        );
        assert!(
            out_text.contains(&expected_prefix),
            "stdout was:\n{out_text}"
        );
        assert!(out_text.contains(".hxr"));

        let results_dir = root.as_std_path().join("results").join("simulation");
        let entries: Vec<_> = fs::read_dir(&results_dir)
            .unwrap()
            .filter_map(Result::ok)
            .collect();
        assert_eq!(entries.len(), 1);
        let zarr_root = entries[0].path();
        assert!(zarr_root.join("zarr.json").exists());
        assert!(zarr_root.join("time").join("zarr.json").exists());

        drop(fs::remove_dir_all(&root));
    }

    #[test]
    fn simulate_fails_when_project_file_is_missing() {
        let root = temp_project_dir("missing_manifest");
        fs::create_dir_all(root.as_std_path().join("models")).unwrap();
        fs::write(
            root.as_std_path().join("models").join("demo.hxm"),
            EMPTY_MODEL_HXM,
        )
        .unwrap();

        let args = SimulateArgs {
            path: Some(root.as_std_path().to_path_buf()),
            model: Some("demo.hxm".to_owned()),
            threads: 1,
            single_file: false,
            print_result_path: false,
        };

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run_simulate_to_writers(&args, Language::En, &mut stdout, &mut stderr);
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(String::from_utf8_lossy(&stdout), "");
        assert_ne!(String::from_utf8_lossy(&stderr), "");

        drop(fs::remove_dir_all(&root));
    }

    #[test]
    fn simulate_fails_when_model_file_is_missing() {
        let root = temp_project_dir("missing_model");
        create_project(&root, Some("sim_missing")).unwrap();

        let args = SimulateArgs {
            path: Some(root.as_std_path().to_path_buf()),
            model: Some("does_not_exist.hxm".to_owned()),
            threads: 1,
            single_file: false,
            print_result_path: false,
        };

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run_simulate_to_writers(&args, Language::En, &mut stdout, &mut stderr);
        assert_eq!(code, ExitCode::FAILURE);
        assert_eq!(stdout, Vec::<u8>::new());

        drop(fs::remove_dir_all(&root));
    }

    #[test]
    fn simulate_attributes_engine_diagnostics_to_model_file_path() {
        let root = temp_project_dir("engine_error_attribution");
        create_project(&root, Some("sim_engine_err")).unwrap();
        // Trigger `simulation_config_too_many_steps` (> MAX_STEPS) in two models.
        let bad_model = EMPTY_MODEL_HXM.replace("\"value\": \"0.005\"", "\"value\": \"1.0e20\"");
        fs::write(
            root.as_std_path().join("models").join("alpha.hxm"),
            &bad_model,
        )
        .unwrap();
        fs::write(
            root.as_std_path().join("models").join("beta.hxm"),
            &bad_model,
        )
        .unwrap();

        let args = SimulateArgs {
            path: Some(root.as_std_path().to_path_buf()),
            model: None,
            threads: 1,
            single_file: false,
            print_result_path: false,
        };

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run_simulate_to_writers(&args, Language::En, &mut stdout, &mut stderr);
        assert_eq!(code, ExitCode::FAILURE);

        let err_text = String::from_utf8(stderr).unwrap();
        let alpha_path = get_model_relative_path(Utf8Path::new("alpha.hxm"));
        let beta_path = get_model_relative_path(Utf8Path::new("beta.hxm"));
        assert!(
            err_text.contains(alpha_path.as_str()),
            "stderr missing alpha model path:\n{err_text}"
        );
        assert!(
            err_text.contains(beta_path.as_str()),
            "stderr missing beta model path:\n{err_text}"
        );

        drop(fs::remove_dir_all(&root));
    }
}
