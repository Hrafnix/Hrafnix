//! End-to-end integration tests for `hrafnix monte-carlo` and `hrafnix check` validation.

use crate::common::TempProject;
use hrafnix_simulation::{ZipZarrStore, read_zarr_signal, read_zarr_time};
use std::fs;
use std::process::Command;
use std::sync::Arc;

/// Real spring-mass oscillator model fixture.
const SPRING_MASS_MODEL: &str = include_str!("../data/spring_mass.hxm");

/// Valid `hrafnix.toml` manifest fixture.
const VALID_MANIFEST: &str = r#"file-version = "1"

[package]
name = "spring_mass_mc"
version = "0.1.0"
"#;

/// Builds a short-duration spring-mass model exposing a model-level `p_stiffness` parameter.
fn parameterized_spring_mass_model() -> String {
    let model_param = r#""parameter_definition": [
      {
        "key": "p_stiffness",
        "type": "number_with_units",
        "description": "Model spring stiffness",
        "default": "100.0",
        "constraint": {
          "type": "min",
          "min": 0.0,
          "inclusive": true
        },
        "preferred_unit": "linear_stiffness_newton_per_meter"
      }
    ]"#;
    SPRING_MASS_MODEL
        .replace("\"value\": \"10.0\"", "\"value\": \"0.05\"")
        .replace("\"parameter_definition\": []", model_param)
        .replace(
            "\"value\": \"100.0\",\n            \"units\": \"u_linear_stiffness_newton_per_meter\"",
            "\"value\": \"p_stiffness\",\n            \"units\": \"u_linear_stiffness_newton_per_meter\"",
        )
}

#[test]
fn monte_carlo_check_and_run_writes_summary_manifest_and_respects_keep_samples() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &parameterized_spring_mass_model());

    let mc_toml = r#"file-version = "1"
model = "spring_mass.hxm"
samples = 4
seed = 42
method = "lhs"
signals = ["mass/a/position"]

[distributions]
p_stiffness = { dist = "uniform", min = 80.0, max = 120.0, unit = "u_linear_stiffness_newton_per_meter" }
"#;
    project.write_file("monte_carlo/stiffness.toml", mc_toml);

    // 1. `hrafnix check` validates the Monte Carlo spec and parameter distribution.
    let check = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(
        check.status.success(),
        "`hrafnix check` failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );

    // 2. Default run writes `manifest.json` + `summary.hxrc` and cleans up individual samples.
    let run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("monte-carlo")
        .arg(&project.root)
        .arg("--single-file")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix monte-carlo`");
    assert!(
        run.status.success(),
        "`hrafnix monte-carlo` failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let mc_results_dir = project.root.join("results").join("monte_carlo");
    let run_dirs: Vec<_> = fs::read_dir(&mc_results_dir)
        .expect("results/monte_carlo dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    assert_eq!(run_dirs.len(), 1);
    let first_run = &run_dirs[0];
    assert!(first_run.join("manifest.json").is_file());
    assert!(first_run.join("summary.hxrc").is_file());
    assert!(!first_run.join("sample_0001.hxr").exists());

    let zip = Arc::new(ZipZarrStore::open(first_run.join("summary.hxrc")).expect("open summary"));
    let time = read_zarr_time(Arc::clone(&zip)).expect("read /time");
    let mean = read_zarr_signal(Arc::clone(&zip), "mass/a/position/mean")
        .expect("read mean")
        .expect("mean present");
    let p05 = read_zarr_signal(Arc::clone(&zip), "mass/a/position/p05")
        .expect("read p05")
        .expect("p05 present");
    let p95 = read_zarr_signal(Arc::clone(&zip), "mass/a/position/p95")
        .expect("read p95")
        .expect("p95 present");
    assert_eq!(time.len(), mean.len());
    assert!(p05.iter().zip(p95.iter()).all(|(lo, hi)| lo <= hi));

    // 3. `--keep-samples` retains individual sample stores alongside summary and manifest.
    let keep_run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("monte-carlo")
        .arg(&project.root)
        .arg("--keep-samples")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix monte-carlo --keep-samples`");
    assert!(keep_run.status.success());

    let all_runs: Vec<_> = fs::read_dir(&mc_results_dir)
        .expect("results/monte_carlo dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    assert_eq!(all_runs.len(), 2);
    let kept_dir = all_runs
        .iter()
        .find(|p| p != &first_run)
        .expect("second run");
    assert!(kept_dir.join("summary.hxr").is_dir());
    assert!(kept_dir.join("sample_0001.hxr").is_dir());
    assert!(kept_dir.join("sample_0004.hxr").is_dir());
}
