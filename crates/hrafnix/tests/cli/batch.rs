//! End-to-end integration tests for `hrafnix batch` and `hrafnix check` batch validation.

use crate::common::TempProject;
use std::path::PathBuf;
use std::process::Command;

/// Real spring-mass oscillator model fixture.
const SPRING_MASS_MODEL: &str = include_str!("../data/spring_mass.hxm");

/// Valid `hrafnix.toml` manifest fixture.
const VALID_MANIFEST: &str = r#"file-version = "1"

[package]
name = "spring_mass_batch"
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
        .replace("\"value\": \"10.0\"", "\"value\": \"0.1\"")
        .replace("\"parameter_definition\": []", model_param)
        .replace(
            "\"value\": \"100.0\",\n            \"units\": \"u_linear_stiffness_newton_per_meter\"",
            "\"value\": \"p_stiffness\",\n            \"units\": \"u_linear_stiffness_newton_per_meter\"",
        )
}

#[test]
fn batch_check_and_run_writes_results_for_each_case() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &parameterized_spring_mass_model());

    let batch_toml = r#"file-version = "1"
model = "spring_mass.hxm"

[[case]]
name = "nominal"

[[case]]
name = "stiff"

[case.parameters]
p_stiffness = { value = 400.0, unit = "u_linear_stiffness_newton_per_meter" }
"#;
    project.write_file("batch/stiffness_sweep.toml", batch_toml);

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

    let run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("batch")
        .arg(&project.root)
        .args(["--single-file", "--print-result-path"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix batch`");
    assert!(
        run.status.success(),
        "`hrafnix batch` failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let paths: Vec<PathBuf> = String::from_utf8(run.stdout)
        .expect("UTF-8 stdout")
        .lines()
        .map(PathBuf::from)
        .collect();
    assert_eq!(paths.len(), 2);
    for path in &paths {
        assert!(path.is_file(), "expected archive at {}", path.display());
        assert_eq!(path.extension().and_then(|e| e.to_str()), Some("hxrc"));
    }
    assert_eq!(paths[0].parent(), paths[1].parent());
    let run_dir = paths[0].parent().expect("shared run dir");
    assert!(
        run_dir.starts_with(project.root.join("results").join("batch")),
        "expected under results/batch/, got {}",
        run_dir.display()
    );
    assert_eq!(
        paths[0].file_name().and_then(|n| n.to_str()),
        Some("nominal.hxrc")
    );
    assert_eq!(
        paths[1].file_name().and_then(|n| n.to_str()),
        Some("stiff.hxrc")
    );
}
