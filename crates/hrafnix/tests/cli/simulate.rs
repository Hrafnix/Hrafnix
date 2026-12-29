//! Integration tests for the `hrafnix simulate` CLI subcommand.

use crate::common::{TempProject, hrafnix_command};
use std::fs;

/// Real spring-mass oscillator model fixture (`k = 100 N/m`, `m = 1 kg`, `x0 = 0.1 m`, `dt = 1 ms`).
const SPRING_MASS_MODEL: &str = include_str!("../data/spring_mass.hxm");

/// Valid `hrafnix.toml` manifest fixture.
const VALID_MANIFEST: &str = r#"file-version = "1"

[package]
name = "spring_mass_example"
version = "0.1.0"
"#;

#[test]
fn simulate_prints_only_the_result_path() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file(
        "models/spring_mass.hxm",
        &SPRING_MASS_MODEL.replace("\"value\": \"10.0\"", "\"value\": \"0.001\""),
    );

    let output = hrafnix_command()
        .arg("simulate")
        .arg(&project.root)
        .args(["--model", "spring_mass.hxm", "--print-result-path"])
        .env("LC_ALL", "de")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix simulate`");

    assert!(
        output.status.success(),
        "`hrafnix simulate` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result = fs::read_dir(project.root.join("results").join("simulation"))
        .expect("results directory")
        .next()
        .expect("one result")
        .expect("result entry")
        .path();
    assert_eq!(
        String::from_utf8(output.stdout).expect("UTF-8 result path"),
        format!("{}\n", result.display())
    );
}

#[cfg(unix)]
#[test]
fn simulate_ctrl_c_discards_an_in_progress_archive() {
    assert_signal_discards_in_progress_archive("INT");
}

#[cfg(unix)]
#[test]
fn simulate_sigterm_discards_an_in_progress_archive() {
    assert_signal_discards_in_progress_archive("TERM");
}

/// Sends a signal after the first chunk is staged and checks that nothing is published or leaked.
#[cfg(unix)]
#[allow(clippy::unwrap_used)]
fn assert_signal_discards_in_progress_archive(signal: &str) {
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file(
        "models/spring_mass.hxm",
        &SPRING_MASS_MODEL.replace("\"value\": \"10.0\"", "\"value\": \"100000.0\""),
    );
    let mut child = hrafnix_command()
        .arg("simulate")
        .arg(&project.root)
        .args([
            "--model",
            "spring_mass.hxm",
            "--single-file",
            "--print-result-path",
        ])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let results = project.root.join("results").join("simulation");
    let started = Instant::now();
    let staged_chunk = loop {
        if fs::read_dir(&results).is_ok_and(|mut entries| {
            entries.any(|entry| {
                entry.is_ok_and(|entry| {
                    let path = entry.path();
                    path.extension().is_some_and(|ext| ext == "hxrc-staging")
                        && path.join("time/c/0").is_file()
                })
            })
        }) {
            break true;
        }
        if child.try_wait().unwrap().is_some() || started.elapsed() >= Duration::from_secs(20) {
            break false;
        }
        thread::sleep(Duration::from_millis(20));
    };
    let result_visible = fs::read_dir(&results).is_ok_and(|mut entries| {
        entries.any(|entry| {
            entry.is_ok_and(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|ext| ext == "hxr" || ext == "hxrc")
            })
        })
    });
    let signaled = child.try_wait().unwrap().is_none()
        && Command::new("kill")
            .args(["-s", signal, &child.id().to_string()])
            .status()
            .is_ok_and(|status| status.success());
    let interrupted_at = Instant::now();
    while child.try_wait().unwrap().is_none() && interrupted_at.elapsed() < Duration::from_secs(10)
    {
        thread::sleep(Duration::from_millis(20));
    }
    if child.try_wait().unwrap().is_none() {
        child.kill().unwrap();
    }
    let output = child.wait_with_output().unwrap();

    assert!(
        staged_chunk && signaled,
        "failed to interrupt an active run"
    );
    assert!(!result_visible, "an unfinished result was visible");
    assert_eq!(output.status.code(), Some(130));
    assert_eq!(output.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Simulation interrupted"));
    assert_eq!(fs::read_dir(results).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn simulate_rejects_line_breaks_in_result_paths_before_writing() {
    for name in ["project\nname", "project\rname"] {
        let project = TempProject::new();
        project.write_file(&format!("{name}/hrafnix.toml"), VALID_MANIFEST);
        project.write_file(
            &format!("{name}/models/spring_mass.hxm"),
            &SPRING_MASS_MODEL.replace("\"value\": \"10.0\"", "\"value\": \"0.001\""),
        );
        let root = project.root.join(name);
        let output = hrafnix_command()
            .arg("simulate")
            .arg(&root)
            .args(["--model", "spring_mass.hxm", "--print-result-path"])
            .env("LC_ALL", "en")
            .env_remove("LANGUAGE")
            .output()
            .expect("failed to run `hrafnix simulate`");

        assert!(!output.status.success());
        assert_eq!(output.stdout, Vec::<u8>::new());
        assert!(String::from_utf8_lossy(&output.stderr).contains("containing line breaks"));
        assert!(!root.join("results").exists());
    }
}

#[test]
fn simulate_requires_model_flag() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", SPRING_MASS_MODEL);

    let output = hrafnix_command()
        .arg("simulate")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `hrafnix simulate` without `--model`");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, Vec::<u8>::new());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--model"));
}

#[cfg(feature = "hotpath")]
#[test]
fn simulate_print_result_path_fails_fast_when_hotpath_writes_to_stdout() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file(
        "models/spring_mass.hxm",
        &SPRING_MASS_MODEL.replace("\"value\": \"10.0\"", "\"value\": \"0.001\""),
    );

    for format in [None, Some("table")] {
        let mut command = hrafnix_command();
        command
            .arg("simulate")
            .arg(&project.root)
            .args(["--model", "spring_mass.hxm", "--print-result-path"])
            .env("LC_ALL", "de")
            .env_remove("LANGUAGE")
            .env_remove("LANG")
            .env_remove("HOTPATH_OUTPUT_PATH");
        match format {
            Some(value) => {
                command.env("HOTPATH_OUTPUT_FORMAT", value);
            }
            None => {
                command.env_remove("HOTPATH_OUTPUT_FORMAT");
            }
        }
        let output = command
            .output()
            .expect("failed to run `hrafnix simulate --print-result-path`");

        assert_eq!(output.status.code(), Some(2));
        assert_eq!(output.stdout, Vec::<u8>::new());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("Fehler:"));
        assert!(stderr.contains("HOTPATH_OUTPUT_PATH"));
        assert!(stderr.contains("HOTPATH_OUTPUT_FORMAT"));
    }
    assert!(!project.root.join("results").exists());
}

#[cfg(feature = "hotpath")]
#[test]
fn simulate_print_result_path_writes_hotpath_report_to_output_path() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file(
        "models/spring_mass.hxm",
        &SPRING_MASS_MODEL.replace("\"value\": \"10.0\"", "\"value\": \"0.001\""),
    );
    let report_path = project.root.join("hotpath_report.txt");

    let output = hrafnix_command()
        .arg("simulate")
        .arg(&project.root)
        .args(["--model", "spring_mass.hxm", "--print-result-path"])
        .env("HOTPATH_OUTPUT_FORMAT", "table")
        .env("HOTPATH_OUTPUT_PATH", &report_path)
        .output()
        .expect("failed to run `hrafnix simulate --print-result-path` with HOTPATH_OUTPUT_PATH");

    assert!(
        output.status.success(),
        "`hrafnix simulate` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result = fs::read_dir(project.root.join("results").join("simulation"))
        .expect("results directory")
        .next()
        .expect("one result")
        .expect("result entry")
        .path();
    assert_eq!(
        String::from_utf8(output.stdout).expect("UTF-8 result path"),
        format!("{}\n", result.display())
    );
    let report = fs::read_to_string(&report_path).expect("hotpath report file");
    assert!(!report.trim().is_empty(), "hotpath report file was empty");
}
