//! Integration tests for the `hrafnix check` subcommand.

use crate::common::TempProject;
use std::process::Command;

/// Minimal valid spring-mass model fixture.
const SPRING_MASS_MODEL: &str = include_str!("../data/spring_mass.hxm");

/// Valid `hrafnix.toml` manifest fixture.
const VALID_MANIFEST: &str = r#"file-version = "1"

[package]
name = "spring_mass_example"
version = "0.1.0"
"#;

#[test]
fn localizes_check_subcommand_help() {
    let output = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .args(["check", "--help"])
        .env("LC_ALL", "de")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to get localized check help: {error}"),
    };

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Prüft Modelle, Tests und Basisdaten in einem Hrafnix-Projekt"));
    assert!(stdout.contains("Argumente:"));
    assert!(stdout.contains("Pfad zum Hrafnix-Projektverzeichnis"));
}

#[test]
fn check_succeeds_for_valid_project_via_path_and_current_dir() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", SPRING_MASS_MODEL);
    project.write_file("models/second_oscillator.hxm", SPRING_MASS_MODEL);

    let by_path = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check <path>`: {error}"),
    };
    assert!(
        by_path.status.success(),
        "`check <path>` failed: {}",
        String::from_utf8_lossy(&by_path.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&by_path.stderr), "");

    let by_cwd = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .current_dir(&project.root)
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check` in project dir: {error}"),
    };
    assert!(
        by_cwd.status.success(),
        "`check` in project dir failed: {}",
        String::from_utf8_lossy(&by_cwd.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&by_cwd.stderr), "");
}

#[test]
fn check_fails_when_manifest_is_missing() {
    let project = TempProject::new();
    project.write_file("models/spring_mass.hxm", SPRING_MASS_MODEL);

    let output = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check`: {error}"),
    };

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"));
    assert!(stderr.contains("hrafnix.toml"));

    let localized = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "de")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run localized `check`: {error}"),
    };

    assert!(!localized.status.success());
    let localized_stderr = String::from_utf8_lossy(&localized.stderr);
    assert!(
        localized_stderr.contains("Fehler:"),
        "expected localized severity label in stderr:\n{localized_stderr}"
    );
}

#[test]
fn check_reports_errors_across_multiple_models_and_dependencies() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", SPRING_MASS_MODEL);
    project.write_file("models/broken.hxm", "{ not valid json");
    project.write_file("models/BadName.hxm", SPRING_MASS_MODEL);

    let output = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check`: {error}"),
    };

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("broken.hxm"), "stderr was:\n{stderr}");
    assert!(stderr.contains("BadName.hxm"), "stderr was:\n{stderr}");
}

#[test]
fn check_validates_model_constraints_and_component_graph() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);

    // Violate model global setting timing constraint (start_time >= stop_time).
    let normalized_model = SPRING_MASS_MODEL.replace("\r\n", "\n");
    let invalid_timing = normalized_model.replacen(r#""value": "0.0""#, r#""value": "20.0""#, 1);
    assert_ne!(invalid_timing, normalized_model);
    project.write_file("models/timing.hxm", &invalid_timing);

    // Reference a local component file that does not exist.
    let missing_component_model = normalized_model.replacen(
        r#""type": "builtin",
          "plugin": "mechanical",
          "component_key": "linear_spring",
          "version": 1"#,
        r#""type": "file",
          "path": "missing_spring.hxc""#,
        1,
    );
    assert_ne!(missing_component_model, normalized_model);
    project.write_file("models/missing_dep.hxm", &missing_component_model);

    let output = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check`: {error}"),
    };

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("models/timing.hxm"),
        "expected timing model error in stderr:\n{stderr}"
    );
    assert!(
        stderr.contains("missing_spring.hxc"),
        "expected missing component error in stderr:\n{stderr}"
    );
}

#[test]
fn check_fails_when_models_entry_is_not_a_directory() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models", "not a directory");

    let output = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check`: {error}"),
    };

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"), "stderr was:\n{stderr}");
    assert!(stderr.contains("models"), "stderr was:\n{stderr}");
}

#[cfg(target_os = "linux")]
#[test]
fn check_reports_non_utf8_model_filenames() {
    use std::ffi::OsString;
    use std::fs;
    use std::os::unix::ffi::OsStringExt;

    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", SPRING_MASS_MODEL);
    let invalid_name = OsString::from_vec(b"bad_\xff.hxm".to_vec());
    fs::write(
        project.root.join("models").join(invalid_name),
        SPRING_MASS_MODEL,
    )
    .expect("failed to write non-UTF-8 model file");

    let output = match Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .output()
    {
        Ok(output) => output,
        Err(error) => panic!("failed to run `check`: {error}"),
    };

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("UTF-8"), "stderr was:\n{stderr}");
}
