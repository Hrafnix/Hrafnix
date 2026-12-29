//! Project baseline testing subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{discover_test_files, io_error, resolve_project_root};
use camino::{Utf8Path, Utf8PathBuf};
use clap::Args;
use hrafnix_common::paths::{get_test_baseline_path, get_test_relative_path};
use hrafnix_files::cache::FileCache;
use hrafnix_files::data::test::{MetricThresholds, TestCase, TestFile};
use hrafnix_files::formats::test::read_test_file;
use hrafnix_graph::load_simulation_model_with_parameters;
use hrafnix_keys::FileNameKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path as DiagnosticPath;
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_simulation::{
    FilesystemStore, ModelSignalIndex, ResultsCategory, SignalMetrics, SimulationEngine,
    SimulationOptions, ZarrOutputOptions, ZarrOutputSink, ZipZarrStore, check_time_grid,
    compute_signal_metrics, list_zarr_signals, read_zarr_signal, read_zarr_time, replace_file,
    reserve_timestamped_run_dir,
};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Command-line arguments for the `test` subcommand.
#[derive(Debug, Args)]
pub struct TestArgs {
    /// Optional path to the Hrafnix project directory.
    pub path: Option<PathBuf>,
    /// Optional test filename under `tests/` to run (defaults to all tests).
    #[arg(long)]
    pub test: Option<String>,
    /// Optional specific case name to run within the selected test file(s).
    #[arg(long)]
    pub case: Option<String>,
    /// Number of worker threads for parallel TLM C/Q phases (`0` = auto).
    #[arg(long, default_value_t = 0)]
    pub threads: usize,
    /// Write or refresh `.hxrc` baseline archives instead of comparing against existing baselines.
    #[arg(long)]
    pub update: bool,
    /// Keep simulated test results under `results/test/` even when tests pass.
    #[arg(long)]
    pub keep_results: bool,
}

/// Comparison result for one recorded signal.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalTestResult {
    /// Signal path relative to `/components/`.
    pub signal: String,
    /// Computed waveform similarity metrics.
    pub metrics: SignalMetrics,
    /// Resolved thresholds enforced for this signal.
    pub thresholds: MetricThresholds,
    /// Whether all configured thresholds passed.
    pub passed: bool,
}

/// Result of running one test case (or implicit default case).
#[derive(Debug, Clone, PartialEq)]
pub struct TestCaseRunResult {
    /// Test filename under `tests/`.
    pub test_file: String,
    /// Optional case name (`None` for an implicit single-case test file).
    pub case_name: Option<String>,
    /// Path to the baseline `.hxrc` archive.
    pub baseline_path: Utf8PathBuf,
    /// Kept result path under `results/test/` (present on failure or with `--keep-results`).
    pub result_path: Option<PathBuf>,
    /// True when `--update` wrote/refreshed the baseline.
    pub updated: bool,
    /// True when the case succeeded.
    pub passed: bool,
    /// Per-signal comparison results (empty in `--update` mode).
    pub signal_results: Vec<SignalTestResult>,
}

/// Runs all selected project tests in `root` against their `.hxrc` baselines (or writes
/// baselines when `args.update` is set).
#[must_use]
pub fn test_project(
    root: &Utf8Path,
    args: &TestArgs,
) -> (Vec<TestCaseRunResult>, MessageCollector) {
    test_project_with_interrupt(root, args, None)
}

/// Runs all selected project tests in `root` with an optional cooperative interrupt flag.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
#[must_use]
pub fn test_project_with_interrupt(
    root: &Utf8Path,
    args: &TestArgs,
    interrupt_flag: Option<&Arc<AtomicBool>>,
) -> (Vec<TestCaseRunResult>, MessageCollector) {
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

    let test_files: Vec<String> = if let Some(ref test) = args.test {
        vec![test.clone()]
    } else {
        discover_test_files(root, &mut diagnostics)
            .into_iter()
            .filter_map(|path| path.file_name().map(ToOwned::to_owned))
            .collect()
    };

    let mut results = Vec::new();
    let run_options = SimulationOptions::new().with_num_threads(args.threads);
    let mut matched_case_in_any_file = false;
    let require_case_in_each_file = args.test.is_some();

    for file_name in test_files {
        if is_interrupted(interrupt_flag) {
            break;
        }
        let test_rel_path = get_test_relative_path(Utf8Path::new(&file_name));
        let test_diag_path = DiagnosticPath::new(test_rel_path.as_str());

        let test_file = match read_test_file(root, Utf8Path::new(&file_name)) {
            Ok(tf) => tf,
            Err(error) => {
                diagnostics.extend_with_file_path(&test_diag_path, MessageCollector::from(error));
                continue;
            }
        };
        if let Err(errors) = test_file.validate() {
            diagnostics.extend_with_file_path(&test_diag_path, errors);
            continue;
        }

        let test_key = match FileNameKey::from_file_name(&file_name, "toml") {
            Ok(key) => key,
            Err(error) => {
                diagnostics.extend_with_file_path(&test_diag_path, MessageCollector::from(error));
                continue;
            }
        };
        let test_stem = test_key.as_str();

        let selected_cases: Vec<Option<&TestCase>> = match select_cases(
            &test_file,
            args.case.as_deref(),
            &file_name,
            require_case_in_each_file,
        ) {
            Ok(cases) => cases,
            Err(err) => {
                diagnostics.extend_with_file_path(&test_diag_path, MessageCollector::from(err));
                continue;
            }
        };
        if selected_cases.is_empty() {
            continue;
        }
        matched_case_in_any_file = true;

        let mut run_dir: Option<PathBuf> = None;
        let mut kept_any_result = false;

        for case in selected_cases {
            if is_interrupted(interrupt_flag) {
                break;
            }
            let case_name = case.map(|c| c.name().as_str().to_owned());
            let baseline_path = get_test_baseline_path(root, test_stem, case_name.as_deref());
            let params = test_file.resolved_parameters(case);

            let (loaded, load_diagnostics) = load_simulation_model_with_parameters(
                file_cache.clone(),
                root,
                Utf8Path::new(test_file.model()),
                &params,
            );
            let case_label = case_name.as_deref().unwrap_or("default");
            let mut scoped_load_diags = MessageCollector::new();
            scoped_load_diags
                .extend_with_object_path_prefix(&DiagnosticPath::new(case_label), load_diagnostics);
            diagnostics.extend_with_file_path(&test_diag_path, scoped_load_diags);
            let Some(mut sim_model) = loaded else {
                continue;
            };

            let mut configured_signals: BTreeSet<&str> = test_file
                .signal_metrics()
                .keys()
                .map(String::as_str)
                .collect();
            if let Some(signals) = test_file.resolved_signals(case) {
                configured_signals.extend(signals.iter().map(String::as_str));
            }
            if let Some(case) = case {
                configured_signals.extend(case.signal_metrics().keys().map(String::as_str));
            }
            if !configured_signals.is_empty() {
                let signal_index = ModelSignalIndex::from_model(&sim_model);
                let mut signal_diags = MessageCollector::new();
                for signal in configured_signals {
                    if !signal_index.contains(signal) {
                        signal_diags.push(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::File,
                                "files_test_signal_missing_in_simulation",
                            )
                            .with_param("signal", signal)
                            .build(),
                        );
                    }
                }
                if !signal_diags.is_empty() {
                    let mut scoped_signal_diags = MessageCollector::new();
                    scoped_signal_diags.extend_with_object_path_prefix(
                        &DiagnosticPath::new(case_label),
                        signal_diags,
                    );
                    diagnostics.extend_with_file_path(&test_diag_path, scoped_signal_diags);
                    continue;
                }
            }

            if args.update {
                let parent = baseline_path.parent().unwrap_or_else(|| Utf8Path::new("."));
                if let Err(err) = fs::create_dir_all(parent) {
                    diagnostics.extend_with_file_path(
                        &test_diag_path,
                        MessageCollector::from(io_error(parent.as_str(), &err)),
                    );
                    continue;
                }
                let staged_dir = match StagedUpdateDir::reserve(parent.as_std_path()) {
                    Ok(dir) => dir,
                    Err(err) => {
                        diagnostics.extend_with_file_path(
                            &test_diag_path,
                            MessageCollector::from(io_error(parent.as_str(), &err)),
                        );
                        continue;
                    }
                };
                let temp_archive = staged_dir.archive_path();
                let mut sink_options = ZarrOutputOptions::new();
                if let Some(expected_signals) = test_file.resolved_signals(case) {
                    sink_options =
                        sink_options.with_recorded_signals(expected_signals.iter().cloned());
                }
                let mut sink = match ZarrOutputSink::single_file(&temp_archive, sink_options) {
                    Ok(sink) => sink,
                    Err(errors) => {
                        extend_scoped_diagnostics(
                            &mut diagnostics,
                            &test_diag_path,
                            &DiagnosticPath::new(case_label),
                            errors,
                        );
                        continue;
                    }
                };
                if let Some(flag) = interrupt_flag {
                    sink = sink.with_interrupt_flag(Arc::clone(flag));
                }
                match SimulationEngine::run(&mut sim_model, &run_options, &mut sink) {
                    Ok(_) => {
                        drop(sink);
                        let signals_valid = !is_interrupted(interrupt_flag)
                            && verify_baseline_signals(
                                &temp_archive,
                                &baseline_path,
                                test_file.resolved_signals(case),
                                case_label,
                                &test_diag_path,
                                &mut diagnostics,
                            );
                        let published = publish_staged_baseline(
                            &temp_archive,
                            &baseline_path,
                            signals_valid,
                            interrupt_flag,
                            &test_diag_path,
                            &mut diagnostics,
                        );
                        drop(staged_dir);
                        if is_interrupted(interrupt_flag) {
                            break;
                        }
                        results.push(TestCaseRunResult {
                            test_file: file_name.clone(),
                            case_name,
                            baseline_path,
                            result_path: None,
                            updated: published,
                            passed: published,
                            signal_results: Vec::new(),
                        });
                    }
                    Err(errors) => {
                        drop(sink);
                        drop(staged_dir);
                        extend_scoped_diagnostics(
                            &mut diagnostics,
                            &test_diag_path,
                            &DiagnosticPath::new(case_label),
                            errors,
                        );
                    }
                }
                continue;
            }

            if !baseline_path.is_file() {
                diagnostics.extend_with_file_path(
                    &test_diag_path,
                    MessageCollector::from(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::File,
                            "files_test_missing_baseline",
                        )
                        .with_param("path", baseline_path.as_str())
                        .build(),
                    ),
                );
                continue;
            }

            let baseline_store = match ZipZarrStore::open(baseline_path.as_std_path()) {
                Ok(store) => Arc::new(store),
                Err(err) => {
                    diagnostics.extend_with_file_path(
                        &test_diag_path,
                        MessageCollector::from(
                            MessageBuilder::new(
                                MessageLevel::Error,
                                MessageCategory::File,
                                "files_test_baseline_read_error",
                            )
                            .with_param("path", baseline_path.as_str())
                            .with_param("error", err.to_string())
                            .build(),
                        ),
                    );
                    continue;
                }
            };

            let case_key = match case_name.as_deref() {
                Some(name) => match FileNameKey::new(name.into()) {
                    Ok(key) => key,
                    Err(error) => {
                        diagnostics
                            .extend_with_file_path(&test_diag_path, MessageCollector::from(error));
                        continue;
                    }
                },
                None => test_key.clone(),
            };

            let active_run_dir = match &run_dir {
                Some(dir) => dir.clone(),
                None => match reserve_timestamped_run_dir(
                    root.as_std_path(),
                    ResultsCategory::Test,
                    &test_key,
                ) {
                    Ok(dir) => {
                        run_dir = Some(dir.clone());
                        dir
                    }
                    Err(errors) => {
                        diagnostics.extend_with_file_path(&test_diag_path, errors);
                        continue;
                    }
                },
            };

            let (mut sink, output_path) = match ZarrOutputSink::for_run_case(
                &active_run_dir,
                &case_key,
                false,
                ZarrOutputOptions::new(),
            ) {
                Ok(pair) => pair,
                Err(errors) => {
                    extend_scoped_diagnostics(
                        &mut diagnostics,
                        &test_diag_path,
                        &DiagnosticPath::new(case_label),
                        errors,
                    );
                    continue;
                }
            };
            if let Some(flag) = interrupt_flag {
                sink = sink.with_interrupt_flag(Arc::clone(flag));
            }

            if let Err(errors) = SimulationEngine::run(&mut sim_model, &run_options, &mut sink) {
                drop(sink);
                extend_scoped_diagnostics(
                    &mut diagnostics,
                    &test_diag_path,
                    &DiagnosticPath::new(case_label),
                    errors,
                );
                if is_interrupted(interrupt_flag) {
                    drop(fs::remove_dir_all(&output_path));
                    break;
                }
                if output_path.exists() {
                    kept_any_result = true;
                }
                continue;
            }
            drop(sink);

            let actual_store = match FilesystemStore::new(&output_path) {
                Ok(store) => Arc::new(store),
                Err(err) => {
                    push_scoped_diagnostic(
                        &mut diagnostics,
                        &test_diag_path,
                        &DiagnosticPath::new(case_label),
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Project,
                            "simulation_zarr_store_open",
                        )
                        .with_param("path", output_path.display().to_string())
                        .with_param("error", err.to_string())
                        .build(),
                    );
                    if output_path.exists() {
                        kept_any_result = true;
                    }
                    continue;
                }
            };

            let case_label = case_name.as_deref().unwrap_or("default");
            let (case_passed, signal_results, case_diags) = compare_against_baseline(
                &test_file,
                case,
                case_label,
                &baseline_path,
                &baseline_store,
                &actual_store,
            );
            drop(actual_store);
            let mut scoped_case_diags = MessageCollector::new();
            scoped_case_diags
                .extend_with_object_path_prefix(&DiagnosticPath::new(case_label), case_diags);
            diagnostics.extend_with_file_path(&test_diag_path, scoped_case_diags);

            let kept_path = if case_passed && !args.keep_results {
                drop(fs::remove_dir_all(&output_path));
                None
            } else {
                kept_any_result = true;
                Some(output_path)
            };

            results.push(TestCaseRunResult {
                test_file: file_name.clone(),
                case_name,
                baseline_path,
                result_path: kept_path,
                updated: false,
                passed: case_passed,
                signal_results,
            });
        }

        if let Some(dir) = run_dir
            && !kept_any_result
        {
            drop(fs::remove_dir(&dir));
        }
    }

    if !is_interrupted(interrupt_flag)
        && !require_case_in_each_file
        && !matched_case_in_any_file
        && let Some(ref requested) = args.case
    {
        diagnostics.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_test_unknown_case",
            )
            .with_param("case", requested.as_str())
            .with_param("test", "tests/")
            .build(),
        );
    }

    (results, diagnostics)
}

/// Prefix of temporary sibling directories reserved by `--update` while staging `.hxrc` archives.
pub(crate) const STAGED_UPDATE_DIR_PREFIX: &str = ".hrafnix.update.";

/// Maximum number of candidate sibling directory names tried when reserving a staged update directory.
const MAX_STAGED_UPDATE_ATTEMPTS: u32 = 10_000;

/// Exclusively owned sibling directory used to stage a baseline `.hxrc` update before publishing.
///
/// The directory is reserved atomically with [`fs::create_dir`], retrying on `AlreadyExists` so
/// pre-existing files or directories are never overwritten or removed on cleanup.
struct StagedUpdateDir {
    /// Exclusively created staging directory path.
    dir: PathBuf,
}

impl StagedUpdateDir {
    /// Atomically reserves a unique sibling staging directory under `parent`.
    fn reserve(parent: &Path) -> std::io::Result<Self> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        Self::reserve_with_counter(parent, &COUNTER)
    }

    /// Atomically reserves a unique sibling staging directory under `parent` using `counter`.
    fn reserve_with_counter(parent: &Path, counter: &AtomicU64) -> std::io::Result<Self> {
        for _ in 0..MAX_STAGED_UPDATE_ATTEMPTS {
            let seq = counter.fetch_add(1, Ordering::Relaxed);
            let candidate = parent.join(format!(
                "{STAGED_UPDATE_DIR_PREFIX}{}.{seq}",
                std::process::id()
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => return Ok(Self { dir: candidate }),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(err),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "failed to reserve a unique staging directory for baseline update",
        ))
    }

    /// Returns the archive path inside this owned staging directory.
    fn archive_path(&self) -> PathBuf {
        self.dir.join("baseline.hxrc")
    }
}

impl Drop for StagedUpdateDir {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.dir));
    }
}

/// Attaches `messages` under `object_scope` and `test_diag_path`.
fn extend_scoped_diagnostics(
    diagnostics: &mut MessageCollector,
    test_diag_path: &DiagnosticPath,
    object_scope: &DiagnosticPath,
    messages: MessageCollector,
) {
    let mut scoped = MessageCollector::new();
    scoped.extend_with_object_path_prefix(object_scope, messages);
    diagnostics.extend_with_file_path(test_diag_path, scoped);
}

/// Attaches `message` under `object_scope` and `test_diag_path`.
fn push_scoped_diagnostic(
    diagnostics: &mut MessageCollector,
    test_diag_path: &DiagnosticPath,
    object_scope: &DiagnosticPath,
    message: Message,
) {
    extend_scoped_diagnostics(
        diagnostics,
        test_diag_path,
        object_scope,
        MessageCollector::from(message),
    );
}

/// Verifies that `archive_path` is a readable baseline archive with a non-empty, finite `/time`
/// array and that every signal in `expected_signals` (or every recorded signal when
/// `expected_signals` is `None`, requiring at least one) decodes cleanly with matching length and
/// finite samples.
///
/// Diagnostics report `display_path` (the target baseline path) scoped under `case_label`.
fn verify_baseline_signals(
    archive_path: &Path,
    display_path: &Utf8Path,
    expected_signals: Option<&[String]>,
    case_label: &str,
    test_diag_path: &DiagnosticPath,
    diagnostics: &mut MessageCollector,
) -> bool {
    let case_scope = DiagnosticPath::new(case_label);
    let store = match ZipZarrStore::open(archive_path) {
        Ok(store) => Arc::new(store),
        Err(err) => {
            push_scoped_diagnostic(
                diagnostics,
                test_diag_path,
                &case_scope,
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_baseline_read_error",
                )
                .with_param("path", display_path.as_str())
                .with_param("error", err.to_string())
                .build(),
            );
            return false;
        }
    };
    let expected_len = match read_zarr_time(Arc::clone(&store)) {
        Ok(times) if times.is_empty() => {
            push_scoped_diagnostic(
                diagnostics,
                test_diag_path,
                &case_scope,
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_baseline_empty_time",
                )
                .with_param("path", display_path.as_str())
                .build(),
            );
            return false;
        }
        Ok(times) => {
            if times.iter().any(|t| !t.is_finite()) {
                push_scoped_diagnostic(
                    diagnostics,
                    test_diag_path,
                    &case_scope,
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Project,
                        "simulation_metrics_non_finite",
                    )
                    .build(),
                );
                return false;
            }
            times.len()
        }
        Err(err) => {
            push_scoped_diagnostic(diagnostics, test_diag_path, &case_scope, err);
            return false;
        }
    };
    let available: BTreeSet<String> = match list_zarr_signals(store.as_ref()) {
        Ok(list) => list.into_iter().collect(),
        Err(err) => {
            push_scoped_diagnostic(diagnostics, test_diag_path, &case_scope, err);
            return false;
        }
    };
    let Some(expected_signals) = expected_signals else {
        if available.is_empty() {
            push_scoped_diagnostic(
                diagnostics,
                test_diag_path,
                &case_scope,
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_baseline_no_signals",
                )
                .with_param("path", display_path.as_str())
                .build(),
            );
            return false;
        }
        let mut all_valid = true;
        for signal in &available {
            if !verify_baseline_signal_array(
                &store,
                signal,
                expected_len,
                display_path,
                case_label,
                test_diag_path,
                diagnostics,
            ) {
                all_valid = false;
            }
        }
        return all_valid;
    };
    let mut all_valid = true;
    for signal in expected_signals {
        if !available.contains(signal) {
            push_scoped_diagnostic(
                diagnostics,
                test_diag_path,
                &case_scope,
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_signal_missing",
                )
                .with_param("signal", signal.as_str())
                .with_param("source", display_path.as_str())
                .build(),
            );
            all_valid = false;
        } else if !verify_baseline_signal_array(
            &store,
            signal,
            expected_len,
            display_path,
            case_label,
            test_diag_path,
            diagnostics,
        ) {
            all_valid = false;
        }
    }
    all_valid
}

/// Decodes `signal` from `store` and validates its length against `expected_len` and sample
/// finiteness, returning `true` when valid.
fn verify_baseline_signal_array(
    store: &Arc<ZipZarrStore>,
    signal: &str,
    expected_len: usize,
    display_path: &Utf8Path,
    case_label: &str,
    test_diag_path: &DiagnosticPath,
    diagnostics: &mut MessageCollector,
) -> bool {
    let signal_scope = DiagnosticPath::new(format!("{case_label}/{signal}"));
    match read_zarr_signal(Arc::clone(store), signal) {
        Ok(Some(values)) => {
            let mut valid = true;
            if values.len() != expected_len {
                push_scoped_diagnostic(
                    diagnostics,
                    test_diag_path,
                    &signal_scope,
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Project,
                        "simulation_metrics_length_mismatch",
                    )
                    .with_param("baseline_len", expected_len.to_string())
                    .with_param("actual_len", values.len().to_string())
                    .build(),
                );
                valid = false;
            }
            if values.iter().any(|v| !v.is_finite()) {
                push_scoped_diagnostic(
                    diagnostics,
                    test_diag_path,
                    &signal_scope,
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Project,
                        "simulation_metrics_non_finite",
                    )
                    .build(),
                );
                valid = false;
            }
            valid
        }
        Ok(None) => {
            push_scoped_diagnostic(
                diagnostics,
                test_diag_path,
                &signal_scope,
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_signal_missing",
                )
                .with_param("signal", signal)
                .with_param("source", display_path.as_str())
                .build(),
            );
            false
        }
        Err(err) => {
            push_scoped_diagnostic(diagnostics, test_diag_path, &signal_scope, err);
            false
        }
    }
}

/// Selects matching cases from `test_file`, returning `files_test_unknown_case` when
/// `require_match` is true and no case matches `case_filter`.
fn select_cases<'a>(
    test_file: &'a TestFile,
    case_filter: Option<&str>,
    file_name: &str,
    require_match: bool,
) -> Result<Vec<Option<&'a TestCase>>, Message> {
    if test_file.cases().is_empty() {
        if let Some(requested) = case_filter {
            if !require_match {
                return Ok(Vec::new());
            }
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_test_unknown_case",
            )
            .with_param("case", requested)
            .with_param("test", file_name)
            .build());
        }
        return Ok(vec![None]);
    }
    if let Some(requested) = case_filter {
        let Some(found) = test_file
            .cases()
            .iter()
            .find(|c| c.name().as_str() == requested)
        else {
            if !require_match {
                return Ok(Vec::new());
            }
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_test_unknown_case",
            )
            .with_param("case", requested)
            .with_param("test", file_name)
            .build());
        };
        return Ok(vec![Some(found)]);
    }
    Ok(test_file.cases().iter().map(Some).collect())
}

/// Compares a disk-backed simulation store against a baseline `.hxrc` store.
fn compare_against_baseline(
    test_file: &TestFile,
    case: Option<&TestCase>,
    case_label: &str,
    baseline_path: &Utf8Path,
    baseline_store: &Arc<ZipZarrStore>,
    actual_store: &Arc<FilesystemStore>,
) -> (bool, Vec<SignalTestResult>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();

    let baseline_time = match read_zarr_time(Arc::clone(baseline_store)) {
        Ok(t) => t,
        Err(err) => {
            diagnostics.push(err);
            return (false, Vec::new(), diagnostics);
        }
    };
    let actual_time = match read_zarr_time(Arc::clone(actual_store)) {
        Ok(t) => t,
        Err(err) => {
            diagnostics.push(err);
            return (false, Vec::new(), diagnostics);
        }
    };

    if let Err(err) = check_time_grid(&baseline_time, &actual_time) {
        diagnostics.push(err);
        diagnostics.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_test_time_grid_mismatch",
            )
            .with_param("case", case_label)
            .build(),
        );
        return (false, Vec::new(), diagnostics);
    }

    let signals: Vec<String> = match test_file.resolved_signals(case) {
        Some(list) => list.to_vec(),
        None => match list_zarr_signals(baseline_store.as_ref()) {
            Ok(list) => list,
            Err(err) => {
                diagnostics.push(err);
                return (false, Vec::new(), diagnostics);
            }
        },
    };

    if signals.is_empty() {
        diagnostics.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_test_baseline_no_signals",
            )
            .with_param("path", baseline_path.as_str())
            .build(),
        );
        return (false, Vec::new(), diagnostics);
    }

    let mut all_passed = true;
    let mut signal_results = Vec::with_capacity(signals.len());

    for signal in signals {
        let base_vals = match read_zarr_signal(Arc::clone(baseline_store), &signal) {
            Ok(Some(vals)) => vals,
            Ok(None) => {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_test_signal_missing",
                    )
                    .with_param("signal", signal.as_str())
                    .with_param("source", baseline_path.as_str())
                    .build(),
                );
                all_passed = false;
                continue;
            }
            Err(err) => {
                diagnostics.push(err);
                all_passed = false;
                continue;
            }
        };
        let actual_vals = match read_zarr_signal(Arc::clone(actual_store), &signal) {
            Ok(Some(vals)) => vals,
            Ok(None) => {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_test_signal_missing_in_simulation",
                    )
                    .with_param("signal", signal.as_str())
                    .build(),
                );
                all_passed = false;
                continue;
            }
            Err(err) => {
                diagnostics.push(err);
                all_passed = false;
                continue;
            }
        };

        let metrics = match compute_signal_metrics(&base_vals, &actual_vals) {
            Ok(m) => m,
            Err(err) => {
                diagnostics.extend_with_object_path_prefix(
                    &DiagnosticPath::new(signal.as_str()),
                    MessageCollector::from(err),
                );
                all_passed = false;
                continue;
            }
        };

        let thresholds = test_file.resolved_metrics(case, &signal);
        let mut sig_passed = true;

        if let Some(min_evs) = thresholds.min_evs()
            && (!metrics.evs.is_finite() || metrics.evs < min_evs)
        {
            sig_passed = false;
            diagnostics.push(metric_failed_msg(&signal, "min-evs", metrics.evs, min_evs));
        }
        if let Some(min_r2) = thresholds.min_r2()
            && (!metrics.r2.is_finite() || metrics.r2 < min_r2)
        {
            sig_passed = false;
            diagnostics.push(metric_failed_msg(&signal, "min-r2", metrics.r2, min_r2));
        }
        if let Some(max_smape) = thresholds.max_smape()
            && (!metrics.smape.is_finite() || metrics.smape > max_smape)
        {
            sig_passed = false;
            diagnostics.push(metric_failed_msg(
                &signal,
                "max-smape",
                metrics.smape,
                max_smape,
            ));
        }

        if !sig_passed {
            all_passed = false;
        }
        signal_results.push(SignalTestResult {
            signal,
            metrics,
            thresholds,
            passed: sig_passed,
        });
    }

    (all_passed, signal_results, diagnostics)
}

/// Builds a localized metric-failure diagnostic.
fn metric_failed_msg(signal: &str, metric: &str, actual: f64, threshold: f64) -> Message {
    let (actual_str, threshold_str) = if metric == "max-smape" {
        (format!("{actual}%"), format!("{threshold}%"))
    } else {
        (actual.to_string(), threshold.to_string())
    };
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_test_metric_failed",
    )
    .with_param("signal", signal)
    .with_param("metric", metric)
    .with_param("actual", actual_str)
    .with_param("threshold", threshold_str)
    .build()
}

/// Runs the `test` subcommand, writing results to stdout and diagnostics to stderr.
pub fn run_test(args: &TestArgs, language: Language) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();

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

    run_test_with_interrupt(args, language, &mut stdout, &mut stderr, Some(&flag))
}

/// Runs the `test` subcommand, writing results to `stdout` and diagnostics to `stderr`.
pub fn run_test_to_writers(
    args: &TestArgs,
    language: Language,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> ExitCode {
    run_test_with_interrupt(args, language, stdout, stderr, None)
}

/// Runs the `test` subcommand with an optional interrupt flag and maps cancellation to exit code 130.
fn run_test_with_interrupt(
    args: &TestArgs,
    language: Language,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
    interrupt_flag: Option<&Arc<AtomicBool>>,
) -> ExitCode {
    let (results, diagnostics) = match resolve_project_root(args.path.as_deref()) {
        Ok(root) => test_project_with_interrupt(&root, args, interrupt_flag),
        Err(error) => (Vec::new(), MessageCollector::from(error)),
    };

    let mut stdout_failed = false;
    for run in &results {
        let label = match &run.case_name {
            Some(case) => format!("{}::{case}", run.test_file),
            None => run.test_file.clone(),
        };
        let status = if run.updated && run.passed {
            "UPDATED"
        } else if run.passed {
            "PASS"
        } else {
            "FAIL"
        };
        if writeln!(stdout, "{status} {label}").is_err() {
            stdout_failed = true;
            break;
        }
    }

    let diag_exit = write_diagnostics(&diagnostics, language, stderr);
    if is_interrupted(interrupt_flag) {
        ExitCode::from(130)
    } else if stdout_failed || diag_exit != ExitCode::SUCCESS || results.iter().any(|r| !r.passed) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Publishes `temp_archive` to `baseline_path` when `signals_valid` is true and no interrupt was
/// requested; otherwise removes `temp_archive` without modifying `baseline_path`.
fn publish_staged_baseline(
    temp_archive: &Path,
    baseline_path: &Utf8Path,
    signals_valid: bool,
    interrupt_flag: Option<&Arc<AtomicBool>>,
    test_diag_path: &DiagnosticPath,
    diagnostics: &mut MessageCollector,
) -> bool {
    if signals_valid && !is_interrupted(interrupt_flag) {
        match replace_file(temp_archive, baseline_path.as_std_path()) {
            Ok(()) => true,
            Err(err) => {
                drop(fs::remove_file(temp_archive));
                diagnostics.extend_with_file_path(
                    test_diag_path,
                    MessageCollector::from(io_error(baseline_path.as_str(), &err)),
                );
                false
            }
        }
    } else {
        drop(fs::remove_file(temp_archive));
        false
    }
}

/// Returns whether the optional signal handler requested interruption.
fn is_interrupted(flag: Option<&Arc<AtomicBool>>) -> bool {
    flag.is_some_and(|flag| flag.load(Ordering::Relaxed))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::new::create_project;

    #[test]
    fn interrupted_test_run_exits_with_130_and_leaves_no_artifacts() {
        let dir =
            std::env::temp_dir().join(format!("hrafnix_cli_test_interrupt_{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        let root = Utf8PathBuf::try_from(dir.clone()).unwrap();
        create_project(&root, Some("interrupt_demo")).unwrap();
        fs::create_dir_all(dir.join("tests")).unwrap();
        fs::write(
            dir.join("tests/demo.toml"),
            "file-version = \"1\"\nmodel = \"missing.hxm\"\n[metrics]\nmin-r2 = 0.99\n",
        )
        .unwrap();

        let args = TestArgs {
            path: Some(dir.clone()),
            test: None,
            case: None,
            threads: 0,
            update: true,
            keep_results: false,
        };
        let flag = Arc::new(AtomicBool::new(true));
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code =
            run_test_with_interrupt(&args, Language::En, &mut stdout, &mut stderr, Some(&flag));

        assert_eq!(code, ExitCode::from(130));
        assert_eq!(stdout, b"");
        assert_eq!(stderr, b"");
        assert!(!dir.join("tests/baselines").exists());
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn cancelled_publication_removes_staged_archive_and_preserves_baseline() {
        let dir = std::env::temp_dir().join(format!(
            "hrafnix_cli_test_cancel_publish_{}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&dir));
        fs::create_dir_all(&dir).unwrap();

        let baseline = Utf8PathBuf::try_from(dir.join("existing.hxrc")).unwrap();
        let staged = dir.join(".hrafnix.update.staged.hxrc");
        fs::write(&baseline, b"original-baseline").unwrap();
        fs::write(&staged, b"new-staged-baseline").unwrap();

        let flag = Arc::new(AtomicBool::new(true));
        let diag_path = DiagnosticPath::new("tests/demo.toml");
        let mut diagnostics = MessageCollector::new();
        let published = publish_staged_baseline(
            &staged,
            &baseline,
            true,
            Some(&flag),
            &diag_path,
            &mut diagnostics,
        );

        assert!(!published);
        assert!(!staged.exists());
        assert_eq!(fs::read(&baseline).unwrap(), b"original-baseline");
        assert!(diagnostics.is_empty());
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn staged_update_dir_skips_preexisting_collisions_without_deleting_them() {
        let dir = std::env::temp_dir().join(format!(
            "hrafnix_cli_test_staged_collision_{}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&dir));
        fs::create_dir_all(&dir).unwrap();

        let existing = dir.join(format!(".hrafnix.update.{}.0", std::process::id()));
        fs::write(&existing, b"unowned-file").unwrap();

        let counter = AtomicU64::new(0);
        let staged = StagedUpdateDir::reserve_with_counter(&dir, &counter).unwrap();
        assert_ne!(staged.dir, existing);
        assert!(staged.dir.is_dir());
        let reserved_dir = staged.dir.clone();
        drop(staged);

        assert!(!reserved_dir.exists());
        assert_eq!(fs::read(&existing).unwrap(), b"unowned-file");
        drop(fs::remove_dir_all(&dir));
    }

    #[test]
    fn metric_failed_msg_preserves_small_value_precision() {
        let msg = metric_failed_msg("mass/a/position", "max-smape", 2.0e-8, 1.0e-8);
        let params = msg.translate_data().message_params();
        let actual = params
            .get("actual")
            .map(hrafnix_shareable_string::ShareableString::as_str);
        let threshold = params
            .get("threshold")
            .map(hrafnix_shareable_string::ShareableString::as_str);
        assert_ne!(actual, threshold);
        assert_eq!(actual, Some("0.00000002%"));
        assert_eq!(threshold, Some("0.00000001%"));
    }

    fn write_test_zarr_array(
        store: &Arc<hrafnix_simulation::MemoryStore>,
        path: &str,
        data: &[f64],
    ) {
        use zarrs::array::{ArrayBuilder, FillValue, data_type};

        let len = u64::try_from(data.len()).unwrap();
        let array = ArrayBuilder::new(
            vec![len],
            vec![len.max(1)],
            data_type::float64(),
            FillValue::from(0.0_f64),
        )
        .build(Arc::clone(store), path)
        .unwrap();
        array.store_metadata().unwrap();
        if !data.is_empty() {
            array.store_chunk(&[0], data).unwrap();
        }
    }

    #[test]
    fn verify_baseline_signals_rejects_non_finite_mismatched_and_corrupt_arrays() {
        use hrafnix_simulation::{MemoryStore, write_store_to_zip};
        use zarrs::storage::{StoreKey, WritableStorageTraits};

        let dir = std::env::temp_dir().join(format!(
            "hrafnix_cli_test_verify_baseline_arrays_{}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&dir));
        fs::create_dir_all(&dir).unwrap();
        let diag_path = DiagnosticPath::new("tests/demo.toml");
        let explicit = vec!["mass/a/position".to_owned()];

        // 1. Valid archive passes both all-signals and explicit-signals verification.
        let valid_store = Arc::new(MemoryStore::new());
        write_test_zarr_array(&valid_store, "/time", &[0.0, 0.1, 0.2]);
        write_test_zarr_array(
            &valid_store,
            "/components/mass/a/position",
            &[1.0, 2.0, 3.0],
        );
        let valid_archive = dir.join("valid.hxrc");
        write_store_to_zip(valid_store.as_ref(), &valid_archive).unwrap();
        let valid_display = Utf8PathBuf::try_from(valid_archive.clone()).unwrap();

        let mut diags = MessageCollector::new();
        assert!(verify_baseline_signals(
            &valid_archive,
            &valid_display,
            None,
            "nominal",
            &diag_path,
            &mut diags,
        ));
        assert!(diags.is_empty());
        assert!(verify_baseline_signals(
            &valid_archive,
            &valid_display,
            Some(&explicit),
            "nominal",
            &diag_path,
            &mut diags,
        ));
        assert!(diags.is_empty());

        // 2. Non-finite signal sample is rejected in both all-signals and explicit-signals modes.
        let nan_store = Arc::new(MemoryStore::new());
        write_test_zarr_array(&nan_store, "/time", &[0.0, 0.1, 0.2]);
        write_test_zarr_array(
            &nan_store,
            "/components/mass/a/position",
            &[1.0, f64::NAN, 3.0],
        );
        let nan_archive = dir.join("nan.hxrc");
        write_store_to_zip(nan_store.as_ref(), &nan_archive).unwrap();
        let nan_display = Utf8PathBuf::try_from(nan_archive.clone()).unwrap();

        for selection in [None, Some(explicit.as_slice())] {
            let mut diags = MessageCollector::new();
            assert!(!verify_baseline_signals(
                &nan_archive,
                &nan_display,
                selection,
                "nominal",
                &diag_path,
                &mut diags,
            ));
            assert_eq!(
                diags
                    .iter()
                    .next()
                    .map(|m| m.translate_data().message_key().as_str()),
                Some("simulation_metrics_non_finite")
            );
        }

        // 3. Length mismatch between signal and `/time` is rejected.
        let len_store = Arc::new(MemoryStore::new());
        write_test_zarr_array(&len_store, "/time", &[0.0, 0.1, 0.2]);
        write_test_zarr_array(&len_store, "/components/mass/a/position", &[1.0, 2.0]);
        let len_archive = dir.join("len_mismatch.hxrc");
        write_store_to_zip(len_store.as_ref(), &len_archive).unwrap();
        let len_display = Utf8PathBuf::try_from(len_archive.clone()).unwrap();

        let mut len_diags = MessageCollector::new();
        assert!(!verify_baseline_signals(
            &len_archive,
            &len_display,
            None,
            "nominal",
            &diag_path,
            &mut len_diags,
        ));
        assert_eq!(
            len_diags
                .iter()
                .next()
                .map(|m| m.translate_data().message_key().as_str()),
            Some("simulation_metrics_length_mismatch")
        );

        // 4. Corrupt signal array chunk is rejected.
        let corrupt_store = Arc::new(MemoryStore::new());
        write_test_zarr_array(&corrupt_store, "/time", &[0.0, 0.1, 0.2]);
        write_test_zarr_array(
            &corrupt_store,
            "/components/mass/a/position",
            &[1.0, 2.0, 3.0],
        );
        corrupt_store
            .set(
                &StoreKey::new("components/mass/a/position/c/0").unwrap(),
                b"truncated".as_slice().into(),
            )
            .unwrap();
        let corrupt_archive = dir.join("corrupt.hxrc");
        write_store_to_zip(corrupt_store.as_ref(), &corrupt_archive).unwrap();
        let corrupt_display = Utf8PathBuf::try_from(corrupt_archive.clone()).unwrap();

        let mut corrupt_diags = MessageCollector::new();
        assert!(!verify_baseline_signals(
            &corrupt_archive,
            &corrupt_display,
            None,
            "nominal",
            &diag_path,
            &mut corrupt_diags,
        ));
        assert_eq!(
            corrupt_diags
                .iter()
                .next()
                .map(|m| m.translate_data().message_key().as_str()),
            Some("simulation_zarr_array_read")
        );

        // 5. Non-finite `/time` is rejected.
        let bad_time_store = Arc::new(MemoryStore::new());
        write_test_zarr_array(&bad_time_store, "/time", &[0.0, f64::INFINITY, 0.2]);
        write_test_zarr_array(
            &bad_time_store,
            "/components/mass/a/position",
            &[1.0, 2.0, 3.0],
        );
        let bad_time_archive = dir.join("bad_time.hxrc");
        write_store_to_zip(bad_time_store.as_ref(), &bad_time_archive).unwrap();
        let bad_time_display = Utf8PathBuf::try_from(bad_time_archive.clone()).unwrap();

        let mut bad_time_diags = MessageCollector::new();
        assert!(!verify_baseline_signals(
            &bad_time_archive,
            &bad_time_display,
            None,
            "nominal",
            &diag_path,
            &mut bad_time_diags,
        ));
        assert_eq!(
            bad_time_diags
                .iter()
                .next()
                .map(|m| m.translate_data().message_key().as_str()),
            Some("simulation_metrics_non_finite")
        );

        drop(fs::remove_dir_all(&dir));
    }
}
