//! Project Monte Carlo simulation subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{discover_monte_carlo_files, io_error, resolve_project_root};
use camino::Utf8Path;
use clap::Args;
use hrafnix_common::paths::get_monte_carlo_relative_path;
use hrafnix_files::cache::FileCache;
use hrafnix_files::data::monte_carlo::{MonteCarloFile, ParameterDistribution, SamplingMethod};
use hrafnix_files::data::parameter_override::ParameterOverrideValue;
use hrafnix_files::formats::monte_carlo::read_monte_carlo_file;
use hrafnix_graph::load_simulation_model_with_parameters;
use hrafnix_keys::{FileNameKey, ParameterKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path as DiagnosticPath;
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_simulation::{
    FilesystemStore, ResultsCategory, SimulationEngine, SimulationOptions, ZarrOutputOptions,
    ZarrOutputSink, compute_signal_envelope, inverse_normal_cdf, inverse_triangular_cdf,
    list_zarr_signals, read_zarr_signal, read_zarr_time, reserve_timestamped_run_dir,
    sample_unit_hypercube, select_weighted_index, write_monte_carlo_summary_zarr,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

/// Command-line arguments for the `monte-carlo` subcommand.
#[derive(Debug, Args)]
pub struct MonteCarloArgs {
    /// Optional path to the Hrafnix project directory.
    pub path: Option<PathBuf>,
    /// Optional Monte Carlo filename under `monte_carlo/` to run (defaults to all files).
    #[arg(long)]
    pub config: Option<String>,
    /// Number of worker threads for parallel TLM C/Q phases (`0` = auto).
    #[arg(long, default_value_t = 0)]
    pub threads: usize,
    /// Write the summary as a single-file `summary.hxrc` archive instead of `summary.hxr`.
    #[arg(long)]
    pub single_file: bool,
    /// Keep individual per-sample Zarr stores alongside `summary` and `manifest.json`.
    #[arg(long)]
    pub keep_samples: bool,
}

/// Completed Monte Carlo study output paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonteCarloRunResult {
    /// Config filename under `monte_carlo/`.
    pub config_file: String,
    /// Run directory under `results/monte_carlo/`.
    pub run_dir: PathBuf,
    /// Path to `summary.hxr` or `summary.hxrc`.
    pub summary_path: PathBuf,
    /// Path to `manifest.json`.
    pub manifest_path: PathBuf,
    /// Number of samples completed.
    pub samples_completed: usize,
}

/// Deterministically generates `mc_file.samples()` parameter override maps from `mc_file`.
#[must_use]
#[allow(clippy::float_arithmetic, clippy::indexing_slicing)]
pub fn generate_sample_parameters(
    mc_file: &MonteCarloFile,
) -> Vec<BTreeMap<ParameterKey, ParameterOverrideValue>> {
    let n_samples = usize::try_from(mc_file.samples()).unwrap_or(0);
    let dist_entries: Vec<(&ParameterKey, &ParameterDistribution)> =
        mc_file.distributions().iter().collect();
    let unit_points = sample_unit_hypercube(
        n_samples,
        dist_entries.len(),
        mc_file.seed(),
        mc_file.method() == SamplingMethod::Lhs,
    );

    let mut samples = Vec::with_capacity(n_samples);
    for point in unit_points {
        let mut params = mc_file.parameters().clone();
        for (dim, (key, dist)) in dist_entries.iter().enumerate() {
            let u = point[dim];
            let value = sample_distribution(dist, u);
            params.insert((*key).clone(), value);
        }
        samples.push(params);
    }
    samples
}

/// Transforms a uniform sample `u` in `(0, 1)` through `dist`.
#[allow(clippy::float_arithmetic, clippy::indexing_slicing)]
fn sample_distribution(dist: &ParameterDistribution, u: f64) -> ParameterOverrideValue {
    match dist {
        ParameterDistribution::Uniform { min, max, unit } => {
            wrap_scalar(min + u * (max - min), unit.as_deref())
        }
        ParameterDistribution::Normal { mean, std, unit } => {
            wrap_scalar(mean + std * inverse_normal_cdf(u), unit.as_deref())
        }
        ParameterDistribution::LogNormal { mu, sigma, unit } => wrap_scalar(
            libm::exp(mu + sigma * inverse_normal_cdf(u)),
            unit.as_deref(),
        ),
        ParameterDistribution::Triangular {
            min,
            mode,
            max,
            unit,
        } => wrap_scalar(
            inverse_triangular_cdf(u, *min, *mode, *max),
            unit.as_deref(),
        ),
        ParameterDistribution::Choice { values, weights } => {
            let idx = select_weighted_index(u, weights.as_deref(), values.len());
            values[idx].clone()
        }
    }
}

/// Wraps a sampled scalar into `Number` or `NumberWithUnits`.
fn wrap_scalar(value: f64, unit: Option<&str>) -> ParameterOverrideValue {
    match unit {
        Some(u) => ParameterOverrideValue::NumberWithUnits {
            value,
            unit: u.to_owned(),
        },
        None => ParameterOverrideValue::Number(value),
    }
}

/// Serializes one [`ParameterOverrideValue`] to JSON for `manifest.json`.
fn override_value_to_json(value: &ParameterOverrideValue) -> Value {
    match value {
        ParameterOverrideValue::Boolean(b) => json!(b),
        ParameterOverrideValue::Integer(i) => json!(i),
        ParameterOverrideValue::Number(n) => json!(n),
        ParameterOverrideValue::NumberWithUnits { value, unit } => {
            json!({ "value": value, "unit": unit })
        }
        ParameterOverrideValue::String(s) => json!(s),
        ParameterOverrideValue::Table(rows) => json!(rows),
        ParameterOverrideValue::TableWithUnits { values, units } => {
            json!({ "values": values, "units": units })
        }
        ParameterOverrideValue::Map(entries) => {
            let mut outer = Map::new();
            for (entry_key, fields) in entries {
                let mut inner = Map::new();
                for (field_key, field_val) in fields {
                    inner.insert(field_key.clone(), override_value_to_json(field_val));
                }
                outer.insert(entry_key.clone(), Value::Object(inner));
            }
            Value::Object(outer)
        }
    }
}

/// Runs all selected Monte Carlo studies in `root`, writing `manifest.json` and `summary.hxr[c]`
/// under `results/monte_carlo/<name>_<timestamp>/`.
#[must_use]
pub fn monte_carlo_project(
    root: &Utf8Path,
    args: &MonteCarloArgs,
) -> (Vec<MonteCarloRunResult>, MessageCollector) {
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

    let config_files: Vec<String> = if let Some(ref cfg) = args.config {
        vec![cfg.clone()]
    } else {
        discover_monte_carlo_files(root, &mut diagnostics)
            .into_iter()
            .filter_map(|path| path.file_name().map(ToOwned::to_owned))
            .collect()
    };

    let mut results = Vec::new();
    let zarr_options = ZarrOutputOptions::new();
    let run_options = SimulationOptions::new().with_num_threads(args.threads);

    for file_name in config_files {
        let mc_rel = get_monte_carlo_relative_path(Utf8Path::new(&file_name));
        let mc_diag_path = DiagnosticPath::new(mc_rel.as_str());

        let mc_file = match read_monte_carlo_file(root, Utf8Path::new(&file_name)) {
            Ok(f) => f,
            Err(error) => {
                diagnostics.extend_with_file_path(&mc_diag_path, MessageCollector::from(error));
                continue;
            }
        };
        if let Err(errors) = mc_file.validate() {
            diagnostics.extend_with_file_path(&mc_diag_path, errors);
            continue;
        }

        let Some(stem) = Utf8Path::new(&file_name).file_stem() else {
            continue;
        };
        let stem_key = match FileNameKey::new(stem.into()) {
            Ok(key) => key,
            Err(error) => {
                diagnostics.extend_with_file_path(&mc_diag_path, MessageCollector::from(error));
                continue;
            }
        };

        let run_dir = match reserve_timestamped_run_dir(
            root.as_std_path(),
            ResultsCategory::MonteCarlo,
            &stem_key,
        ) {
            Ok(dir) => dir,
            Err(errors) => {
                diagnostics.extend_with_file_path(&mc_diag_path, errors);
                continue;
            }
        };

        let sample_params = generate_sample_parameters(&mc_file);
        let mut time_axis: Option<Vec<f64>> = None;
        let mut signal_names: Option<Vec<String>> =
            mc_file.resolved_signals().map(<[String]>::to_vec);
        let mut signal_runs: BTreeMap<String, Vec<Vec<f64>>> = BTreeMap::new();
        let mut manifest_samples = Vec::with_capacity(sample_params.len());
        let mut failed = false;

        for (idx, params) in sample_params.iter().enumerate() {
            let sample_id = format!("sample_{:04}", idx.saturating_add(1));
            let sample_key = match FileNameKey::new(sample_id.clone().into()) {
                Ok(key) => key,
                Err(error) => {
                    diagnostics.extend_with_file_path(&mc_diag_path, MessageCollector::from(error));
                    failed = true;
                    break;
                }
            };
            let (loaded, load_diags) = load_simulation_model_with_parameters(
                file_cache.clone(),
                root,
                Utf8Path::new(mc_file.model()),
                params,
            );
            diagnostics.extend_with_file_path(&mc_diag_path, load_diags);
            let Some(mut sim_model) = loaded else {
                failed = true;
                break;
            };

            let (mut sink, sample_path) = match ZarrOutputSink::for_run_case(
                &run_dir,
                &sample_key,
                false,
                zarr_options.clone(),
            ) {
                Ok(pair) => pair,
                Err(errors) => {
                    diagnostics.extend_with_file_path(&mc_diag_path, errors);
                    failed = true;
                    break;
                }
            };

            if let Err(errors) = SimulationEngine::run(&mut sim_model, &run_options, &mut sink) {
                diagnostics.extend_with_file_path(&mc_diag_path, errors);
                failed = true;
                break;
            }
            drop(sink);

            let sample_store = match FilesystemStore::new(&sample_path) {
                Ok(s) => Arc::new(s),
                Err(err) => {
                    diagnostics.extend_with_file_path(
                        &mc_diag_path,
                        MessageCollector::from(summary_error(
                            &sample_path.display().to_string(),
                            &err.to_string(),
                        )),
                    );
                    failed = true;
                    break;
                }
            };

            if time_axis.is_none() {
                match read_zarr_time(Arc::clone(&sample_store)) {
                    Ok(t) => time_axis = Some(t),
                    Err(err) => {
                        diagnostics
                            .extend_with_file_path(&mc_diag_path, MessageCollector::from(err));
                        failed = true;
                        break;
                    }
                }
            }

            let active_signals = match &signal_names {
                Some(list) => list.clone(),
                None => match list_zarr_signals(sample_store.as_ref()) {
                    Ok(list) => {
                        signal_names = Some(list.clone());
                        list
                    }
                    Err(err) => {
                        diagnostics
                            .extend_with_file_path(&mc_diag_path, MessageCollector::from(err));
                        failed = true;
                        break;
                    }
                },
            };

            for signal in &active_signals {
                match read_zarr_signal(Arc::clone(&sample_store), signal) {
                    Ok(Some(series)) => {
                        signal_runs.entry(signal.clone()).or_default().push(series);
                    }
                    Ok(None) => {
                        diagnostics.extend_with_file_path(
                            &mc_diag_path,
                            MessageCollector::from(summary_error(
                                &sample_path.display().to_string(),
                                &format!("signal '{signal}' not found"),
                            )),
                        );
                        failed = true;
                        break;
                    }
                    Err(err) => {
                        diagnostics
                            .extend_with_file_path(&mc_diag_path, MessageCollector::from(err));
                        failed = true;
                        break;
                    }
                }
            }
            drop(sample_store);

            if !args.keep_samples {
                drop(fs::remove_dir_all(&sample_path));
            }
            if failed {
                break;
            }

            let mut param_json = Map::new();
            for (k, v) in params {
                param_json.insert(k.as_str().to_owned(), override_value_to_json(v));
            }
            manifest_samples.push(json!({
                "id": sample_id,
                "parameters": Value::Object(param_json),
            }));
        }

        if failed {
            continue;
        }

        let Some(time) = time_axis else {
            continue;
        };

        let mut envelopes = BTreeMap::new();
        for (signal, runs) in &signal_runs {
            match compute_signal_envelope(runs) {
                Ok(env) => {
                    envelopes.insert(signal.clone(), env);
                }
                Err(err) => {
                    diagnostics.extend_with_file_path(
                        &mc_diag_path,
                        MessageCollector::from(summary_error(signal, &err)),
                    );
                    failed = true;
                    break;
                }
            }
        }
        if failed {
            continue;
        }

        let summary_path = run_dir.join(if args.single_file {
            "summary.hxrc"
        } else {
            "summary.hxr"
        });
        if let Err(err) =
            write_monte_carlo_summary_zarr(&summary_path, args.single_file, &time, &envelopes)
        {
            diagnostics.extend_with_file_path(
                &mc_diag_path,
                MessageCollector::from(summary_error(&summary_path.display().to_string(), &err)),
            );
            continue;
        }

        let manifest_path = run_dir.join("manifest.json");
        let manifest = json!({
            "model": mc_file.model(),
            "samples": mc_file.samples(),
            "seed": mc_file.seed(),
            "method": mc_file.method().as_str(),
            "runs": manifest_samples,
        });
        match serde_json::to_string_pretty(&manifest) {
            Ok(json_text) => {
                if let Err(err) = fs::write(&manifest_path, json_text) {
                    diagnostics.extend_with_file_path(
                        &mc_diag_path,
                        MessageCollector::from(io_error(&manifest_path.to_string_lossy(), &err)),
                    );
                    continue;
                }
            }
            Err(err) => {
                diagnostics.extend_with_file_path(
                    &mc_diag_path,
                    MessageCollector::from(summary_error(
                        &manifest_path.display().to_string(),
                        &err.to_string(),
                    )),
                );
                continue;
            }
        }

        results.push(MonteCarloRunResult {
            config_file: file_name,
            run_dir,
            summary_path,
            manifest_path,
            samples_completed: sample_params.len(),
        });
    }

    (results, diagnostics)
}

/// Builds a localized summary read/write error diagnostic.
fn summary_error(path: &str, error: &str) -> hrafnix_message::message::Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_mc_summary_write_error",
    )
    .with_param("path", path)
    .with_param("error", error)
    .build()
}

/// Runs the `monte-carlo` subcommand, writing results to stdout and diagnostics to stderr.
pub fn run_monte_carlo(args: &MonteCarloArgs, language: Language) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_monte_carlo_to_writers(args, language, &mut stdout, &mut stderr)
}

/// Runs the `monte-carlo` subcommand, writing results to `stdout` and diagnostics to `stderr`.
pub fn run_monte_carlo_to_writers(
    args: &MonteCarloArgs,
    language: Language,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    let (runs, diagnostics) = match resolve_project_root(args.path.as_deref()) {
        Ok(root) => monte_carlo_project(&root, args),
        Err(error) => (Vec::new(), MessageCollector::from(error)),
    };

    for run in &runs {
        drop(writeln!(
            stdout,
            "{} ({} samples) -> {}",
            run.config_file,
            run.samples_completed,
            run.summary_path.display()
        ));
    }

    write_diagnostics(&diagnostics, language, stderr)
}
