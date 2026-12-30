//! Project checking subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{
    discover_batch_files, discover_model_files, discover_test_files, io_error, resolve_project_root,
};
use crate::test::STAGED_UPDATE_DIR_PREFIX;
use camino::{Utf8Path, Utf8PathBuf};
use clap::Args;
use hrafnix_common::paths::{
    get_batch_relative_path, get_test_baseline_path, get_test_baselines_dir, get_test_relative_path,
};
use hrafnix_files::cache::FileCache;
use hrafnix_files::formats::batch::read_batch_file;
use hrafnix_files::formats::test::read_test_file;
use hrafnix_graph::load_simulation_model_with_parameters;
use hrafnix_graph::model_file_loader::ModelFileLoader;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path as DiagnosticPath;
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_simulation::{
    ModelSignalIndex, ZipZarrStore, list_zarr_signals, read_zarr_signal, read_zarr_time,
};
use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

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

    let loader = ModelFileLoader::new(file_cache.clone());
    for model_path in discover_model_files(root, &mut diagnostics) {
        let Some(file_name) = model_path.file_name() else {
            continue;
        };
        match loader.load_model(root, Utf8Path::new(file_name)) {
            Ok(model_files) => diagnostics.extend(model_files.validate()),
            Err(error) => diagnostics.push(error),
        }
    }

    let mut expected_baselines: BTreeSet<Utf8PathBuf> = BTreeSet::new();
    let mut skipped_test_stems: BTreeSet<String> = BTreeSet::new();

    for test_path in discover_test_files(root, &mut diagnostics) {
        let Some(file_name) = test_path.file_name() else {
            continue;
        };
        let test_rel = get_test_relative_path(Utf8Path::new(file_name));
        let test_diag_path = DiagnosticPath::new(test_rel.as_str());
        let test_stem = Utf8Path::new(file_name).file_stem();

        let test_file = match read_test_file(root, Utf8Path::new(file_name)) {
            Ok(tf) => tf,
            Err(error) => {
                if let Some(stem) = test_stem {
                    skipped_test_stems.insert(stem.to_owned());
                }
                diagnostics.extend_with_file_path(&test_diag_path, MessageCollector::from(error));
                continue;
            }
        };
        if let Err(errors) = test_file.validate() {
            if let Some(stem) = test_stem {
                skipped_test_stems.insert(stem.to_owned());
            }
            diagnostics.extend_with_file_path(&test_diag_path, errors);
            continue;
        }

        let Some(test_stem) = test_stem else {
            continue;
        };
        let cases: Vec<Option<&hrafnix_files::data::test::TestCase>> =
            if test_file.cases().is_empty() {
                vec![None]
            } else {
                test_file.cases().iter().map(Some).collect()
            };
        for case in cases {
            let case_name = case.map(|c| c.name().as_str());
            let case_label = case_name.unwrap_or("default");
            let case_scope = DiagnosticPath::new(case_label);
            let baseline_path = get_test_baseline_path(root, test_stem, case_name);
            expected_baselines.insert(baseline_path.clone());
            let mut baseline_signals: Option<Vec<String>> = None;
            if baseline_path.is_file() {
                match ZipZarrStore::open(baseline_path.as_std_path()) {
                    Ok(store) => {
                        let store = Arc::new(store);
                        let expected_len = match read_zarr_time(Arc::clone(&store)) {
                            Ok(times) if times.is_empty() => {
                                push_scoped_diagnostic(
                                    &mut diagnostics,
                                    &test_diag_path,
                                    &case_scope,
                                    MessageBuilder::new(
                                        MessageLevel::Error,
                                        MessageCategory::File,
                                        "files_test_baseline_empty_time",
                                    )
                                    .with_param("path", baseline_path.as_str())
                                    .build(),
                                );
                                None
                            }
                            Ok(times) => {
                                if times.iter().any(|t| !t.is_finite()) {
                                    push_scoped_diagnostic(
                                        &mut diagnostics,
                                        &test_diag_path,
                                        &case_scope,
                                        MessageBuilder::new(
                                            MessageLevel::Error,
                                            MessageCategory::Project,
                                            "simulation_metrics_non_finite",
                                        )
                                        .build(),
                                    );
                                }
                                Some(times.len())
                            }
                            Err(err) => {
                                push_scoped_diagnostic(
                                    &mut diagnostics,
                                    &test_diag_path,
                                    &case_scope,
                                    err,
                                );
                                None
                            }
                        };
                        match list_zarr_signals(store.as_ref()) {
                            Ok(available) => {
                                if let Some(expected_signals) = test_file.resolved_signals(case) {
                                    let available: BTreeSet<String> =
                                        available.into_iter().collect();
                                    for signal in expected_signals {
                                        let signal_scope =
                                            DiagnosticPath::new(format!("{case_label}/{signal}"));
                                        let missing = if available.contains(signal) {
                                            match read_zarr_signal(Arc::clone(&store), signal) {
                                                Ok(Some(values)) => {
                                                    validate_baseline_signal_values(
                                                        &values,
                                                        expected_len,
                                                        &test_diag_path,
                                                        &signal_scope,
                                                        &mut diagnostics,
                                                    );
                                                    false
                                                }
                                                Ok(None) => true,
                                                Err(err) => {
                                                    push_scoped_diagnostic(
                                                        &mut diagnostics,
                                                        &test_diag_path,
                                                        &signal_scope,
                                                        err,
                                                    );
                                                    false
                                                }
                                            }
                                        } else {
                                            true
                                        };
                                        if missing {
                                            push_scoped_diagnostic(
                                                &mut diagnostics,
                                                &test_diag_path,
                                                &case_scope,
                                                MessageBuilder::new(
                                                    MessageLevel::Error,
                                                    MessageCategory::File,
                                                    "files_test_signal_missing",
                                                )
                                                .with_param("signal", signal.as_str())
                                                .with_param("source", baseline_path.as_str())
                                                .build(),
                                            );
                                        }
                                    }
                                } else if available.is_empty() {
                                    push_scoped_diagnostic(
                                        &mut diagnostics,
                                        &test_diag_path,
                                        &case_scope,
                                        MessageBuilder::new(
                                            MessageLevel::Error,
                                            MessageCategory::File,
                                            "files_test_baseline_no_signals",
                                        )
                                        .with_param("path", baseline_path.as_str())
                                        .build(),
                                    );
                                } else {
                                    for signal in &available {
                                        let signal_scope =
                                            DiagnosticPath::new(format!("{case_label}/{signal}"));
                                        match read_zarr_signal(Arc::clone(&store), signal) {
                                            Ok(Some(values)) => validate_baseline_signal_values(
                                                &values,
                                                expected_len,
                                                &test_diag_path,
                                                &signal_scope,
                                                &mut diagnostics,
                                            ),
                                            Ok(None) => {
                                                push_scoped_diagnostic(
                                                    &mut diagnostics,
                                                    &test_diag_path,
                                                    &signal_scope,
                                                    MessageBuilder::new(
                                                        MessageLevel::Error,
                                                        MessageCategory::File,
                                                        "files_test_signal_missing",
                                                    )
                                                    .with_param("signal", signal.as_str())
                                                    .with_param("source", baseline_path.as_str())
                                                    .build(),
                                                );
                                            }
                                            Err(err) => {
                                                push_scoped_diagnostic(
                                                    &mut diagnostics,
                                                    &test_diag_path,
                                                    &signal_scope,
                                                    err,
                                                );
                                            }
                                        }
                                    }
                                    baseline_signals = Some(available);
                                }
                            }
                            Err(err) => {
                                push_scoped_diagnostic(
                                    &mut diagnostics,
                                    &test_diag_path,
                                    &case_scope,
                                    err,
                                );
                            }
                        }
                    }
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
                    }
                }
            } else {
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
            }
            let params = test_file.resolved_parameters(case);
            let (loaded_model, load_diags) = load_simulation_model_with_parameters(
                file_cache.clone(),
                root,
                Utf8Path::new(test_file.model()),
                &params,
            );
            let mut scoped_load_diags = MessageCollector::new();
            scoped_load_diags.extend_with_object_path_prefix(&case_scope, load_diags);
            diagnostics.extend_with_file_path(&test_diag_path, scoped_load_diags);

            if let Some(ref sim_model) = loaded_model {
                let mut signals_to_check: BTreeSet<&str> = BTreeSet::new();
                if let Some(signals) = test_file
                    .resolved_signals(case)
                    .or(baseline_signals.as_deref())
                {
                    for signal in signals {
                        signals_to_check.insert(signal.as_str());
                    }
                }
                for signal in test_file.signal_metrics().keys() {
                    signals_to_check.insert(signal.as_str());
                }
                if let Some(case) = case {
                    for signal in case.signal_metrics().keys() {
                        signals_to_check.insert(signal.as_str());
                    }
                }
                if !signals_to_check.is_empty() {
                    let signal_index = ModelSignalIndex::from_model(sim_model);
                    let mut model_signal_diags = MessageCollector::new();
                    for signal in signals_to_check {
                        if !signal_index.contains(signal) {
                            model_signal_diags.push(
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
                    let mut scoped_signal_diags = MessageCollector::new();
                    scoped_signal_diags
                        .extend_with_object_path_prefix(&case_scope, model_signal_diags);
                    diagnostics.extend_with_file_path(&test_diag_path, scoped_signal_diags);
                }
            }
        }
    }

    check_unexpected_baselines(
        root,
        &expected_baselines,
        &skipped_test_stems,
        &mut diagnostics,
    );

    for batch_path in discover_batch_files(root, &mut diagnostics) {
        let Some(file_name) = batch_path.file_name() else {
            continue;
        };
        let batch_rel = get_batch_relative_path(Utf8Path::new(file_name));
        let batch_diag_path = DiagnosticPath::new(batch_rel.as_str());

        let batch_file = match read_batch_file(root, Utf8Path::new(file_name)) {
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

        let cases: Vec<Option<&hrafnix_files::data::batch::BatchCase>> =
            if batch_file.cases().is_empty() {
                vec![None]
            } else {
                batch_file.cases().iter().map(Some).collect()
            };
        for case in cases {
            let params = batch_file.resolved_parameters(case);
            let (_, load_diags) = load_simulation_model_with_parameters(
                file_cache.clone(),
                root,
                Utf8Path::new(batch_file.model()),
                &params,
            );
            diagnostics.extend_with_file_path(&batch_diag_path, load_diags);
        }
    }
    diagnostics
}

/// Attaches `message` under `object_scope` and `test_diag_path`.
fn push_scoped_diagnostic(
    diagnostics: &mut MessageCollector,
    test_diag_path: &DiagnosticPath,
    object_scope: &DiagnosticPath,
    message: hrafnix_message::message::Message,
) {
    let mut scoped = MessageCollector::new();
    scoped.extend_with_object_path_prefix(object_scope, MessageCollector::from(message));
    diagnostics.extend_with_file_path(test_diag_path, scoped);
}

/// Validates that a decoded baseline signal array is non-empty, matches the `/time` length when
/// available, and contains only finite samples.
fn validate_baseline_signal_values(
    values: &[f64],
    expected_len: Option<usize>,
    test_diag_path: &DiagnosticPath,
    signal_scope: &DiagnosticPath,
    diagnostics: &mut MessageCollector,
) {
    if let Some(time_len) = expected_len {
        if values.len() != time_len {
            push_scoped_diagnostic(
                diagnostics,
                test_diag_path,
                signal_scope,
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Project,
                    "simulation_metrics_length_mismatch",
                )
                .with_param("baseline_len", time_len.to_string())
                .with_param("actual_len", values.len().to_string())
                .build(),
            );
        }
    } else if values.is_empty() {
        push_scoped_diagnostic(
            diagnostics,
            test_diag_path,
            signal_scope,
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "simulation_metrics_empty_series",
            )
            .build(),
        );
    }
    if values.iter().any(|v| !v.is_finite()) {
        push_scoped_diagnostic(
            diagnostics,
            test_diag_path,
            signal_scope,
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "simulation_metrics_non_finite",
            )
            .build(),
        );
    }
}

/// Reports any `.hxrc` files under `tests/baselines/` that do not correspond to a configured
/// test case (excluding stems whose test file failed to parse or validate).
fn check_unexpected_baselines(
    root: &Utf8Path,
    expected_baselines: &BTreeSet<Utf8PathBuf>,
    skipped_test_stems: &BTreeSet<String>,
    diagnostics: &mut MessageCollector,
) {
    let baselines_dir = get_test_baselines_dir(root);
    let mut found = Vec::new();
    collect_baseline_archives(&baselines_dir, &mut found, diagnostics);
    found.sort();

    for archive in found {
        if expected_baselines.contains(&archive) {
            continue;
        }
        if belongs_to_skipped_stem(&baselines_dir, &archive, skipped_test_stems) {
            continue;
        }
        let diag_path = archive
            .strip_prefix(root)
            .map_or(archive.as_str(), Utf8Path::as_str);
        diagnostics.extend_with_file_path(
            &DiagnosticPath::new(diag_path),
            MessageCollector::from(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_test_unexpected_baseline",
                )
                .with_param("path", archive.as_str())
                .build(),
            ),
        );
    }
}

/// Returns true if `archive` belongs to a test file stem whose spec could not be parsed/validated.
fn belongs_to_skipped_stem(
    baselines_dir: &Utf8Path,
    archive: &Utf8Path,
    skipped_test_stems: &BTreeSet<String>,
) -> bool {
    let Ok(rel) = archive.strip_prefix(baselines_dir) else {
        return false;
    };
    let mut components = rel.components();
    let Some(first) = components.next() else {
        return false;
    };
    let first_str = first.as_str();
    if components.next().is_some() {
        skipped_test_stems.contains(first_str)
    } else {
        Utf8Path::new(first_str)
            .file_stem()
            .is_some_and(|stem| skipped_test_stems.contains(stem))
    }
}

/// Recursively collects `.hxrc` files under `dir`, ignoring a missing directory.
fn collect_baseline_archives(
    dir: &Utf8Path,
    out: &mut Vec<Utf8PathBuf>,
    diagnostics: &mut MessageCollector,
) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(error) => {
            diagnostics.push(io_error(dir.as_str(), &error));
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                diagnostics.push(io_error(dir.as_str(), &error));
                continue;
            }
        };
        let path = entry.path();
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) => {
                diagnostics.push(io_error(&path.to_string_lossy(), &error));
                continue;
            }
        };
        let Ok(utf8_path) = Utf8PathBuf::from_path_buf(path.clone()) else {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "hrafnix_error_invalid_utf8_path",
                )
                .with_param("path", path.to_string_lossy().into_owned())
                .build(),
            );
            continue;
        };
        if metadata.is_dir() {
            if utf8_path
                .file_name()
                .is_some_and(|name| name.starts_with(STAGED_UPDATE_DIR_PREFIX))
            {
                continue;
            }
            collect_baseline_archives(&utf8_path, out, diagnostics);
        } else if utf8_path.extension().is_some_and(|ext| ext == "hxrc")
            && (metadata.is_file()
                || (metadata.file_type().is_symlink()
                    && !fs::metadata(&path).is_ok_and(|target| target.is_dir())))
        {
            out.push(utf8_path);
        }
    }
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn validate_baseline_signal_values_rejects_length_mismatch_and_non_finite_samples() {
        let diag_path = DiagnosticPath::new("tests/demo.toml");
        let signal_scope = DiagnosticPath::new("nominal/mass/a/position");

        let mut ok_diags = MessageCollector::new();
        validate_baseline_signal_values(
            &[0.0, 1.0, 2.0],
            Some(3),
            &diag_path,
            &signal_scope,
            &mut ok_diags,
        );
        assert!(ok_diags.is_empty());

        let mut len_diags = MessageCollector::new();
        validate_baseline_signal_values(
            &[0.0, 1.0],
            Some(3),
            &diag_path,
            &signal_scope,
            &mut len_diags,
        );
        assert_eq!(len_diags.len(), 1);
        assert_eq!(
            len_diags
                .iter()
                .next()
                .map(|m| m.translate_data().message_key().as_str()),
            Some("simulation_metrics_length_mismatch")
        );

        let mut nan_diags = MessageCollector::new();
        validate_baseline_signal_values(
            &[0.0, f64::NAN, 2.0],
            Some(3),
            &diag_path,
            &signal_scope,
            &mut nan_diags,
        );
        assert_eq!(nan_diags.len(), 1);
        assert_eq!(
            nan_diags
                .iter()
                .next()
                .map(|m| m.translate_data().message_key().as_str()),
            Some("simulation_metrics_non_finite")
        );
    }

    #[test]
    fn collect_baseline_archives_ignores_update_staging_directories() {
        let dir = std::env::temp_dir().join(format!(
            "hrafnix_cli_check_ignore_staging_{}",
            std::process::id()
        ));
        drop(fs::remove_dir_all(&dir));
        let root_staging = dir.join(format!("{STAGED_UPDATE_DIR_PREFIX}1234.0"));
        let nested_dir = dir.join("spring_mass");
        let nested_staging = nested_dir.join(format!("{STAGED_UPDATE_DIR_PREFIX}1234.1"));
        fs::create_dir_all(&root_staging).unwrap();
        fs::create_dir_all(&nested_staging).unwrap();

        let published = nested_dir.join("nominal.hxrc");
        fs::write(&published, b"published").unwrap();
        fs::write(root_staging.join("baseline.hxrc"), b"staged-root").unwrap();
        fs::write(nested_staging.join("baseline.hxrc"), b"staged-nested").unwrap();

        let mut found = Vec::new();
        let mut diagnostics = MessageCollector::new();
        let utf8_dir = Utf8PathBuf::try_from(dir.clone()).unwrap();
        collect_baseline_archives(&utf8_dir, &mut found, &mut diagnostics);

        assert!(diagnostics.is_empty());
        assert_eq!(found, vec![Utf8PathBuf::try_from(published).unwrap()]);
        drop(fs::remove_dir_all(&dir));
    }
}
