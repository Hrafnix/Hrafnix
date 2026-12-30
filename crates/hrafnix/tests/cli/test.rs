//! End-to-end integration tests for `hrafnix test` and `hrafnix check` test validation.

use crate::common::TempProject;
use std::process::Command;

/// Real spring-mass oscillator model fixture.
const SPRING_MASS_MODEL: &str = include_str!("../data/spring_mass.hxm");

/// Valid `hrafnix.toml` manifest fixture.
const VALID_MANIFEST: &str = r#"file-version = "1"

[package]
name = "spring_mass_tests"
version = "0.1.0"
"#;

/// Builds a short-duration spring-mass model exposing a model-level `p_stiffness` parameter
/// that drives the internal `spring` component's stiffness.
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
    let model = SPRING_MASS_MODEL
        .replace("\r\n", "\n")
        .replace("\"value\": \"10.0\"", "\"value\": \"0.1\"")
        .replace("\"parameter_definition\": []", model_param)
        .replace(
            "\"value\": \"100.0\",\n            \"units\": \"u_linear_stiffness_newton_per_meter\"",
            "\"value\": \"p_stiffness\",\n            \"units\": \"u_linear_stiffness_newton_per_meter\"",
        );
    assert!(
        model.contains("\"value\": \"p_stiffness\""),
        "failed to wire model-level p_stiffness into spring_mass fixture"
    );
    model
}

#[test]
fn test_update_check_pass_and_detect_parameter_regression() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &parameterized_spring_mass_model());

    let test_toml = r#"file-version = "1"
model = "spring_mass.hxm"
signals = [
    "mass/a/position",
    "mass/a/velocity",
]

[metrics]
min-evs = 0.995
min-r2 = 0.99
max-smape = 1.0

[signal-metrics."mass/a/velocity"]
max-smape = 5.0

[[case]]
name = "nominal"
signals = [
    "mass/a/position",
]

[[case]]
name = "stiff"

[case.metrics]
min-r2 = 0.98

[case.parameters]
p_stiffness = { value = 400.0, unit = "u_linear_stiffness_newton_per_meter" }
"#;
    project.write_file("tests/spring_mass.toml", test_toml);

    // 1. `hrafnix check` fails while baselines are missing.
    let check_before = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(!check_before.status.success());
    assert!(
        String::from_utf8_lossy(&check_before.stderr).contains("Missing baseline archive"),
        "expected missing baseline diagnostic, got: {}",
        String::from_utf8_lossy(&check_before.stderr)
    );

    // 2. `hrafnix test --update` generates both `.hxrc` baselines.
    let update = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .arg("--update")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update`");
    assert!(
        update.status.success(),
        "`hrafnix test --update` failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&update.stdout),
        String::from_utf8_lossy(&update.stderr)
    );
    let nominal_baseline = project
        .root
        .join("tests/baselines/spring_mass/nominal.hxrc");
    let stiff_baseline = project.root.join("tests/baselines/spring_mass/stiff.hxrc");
    assert!(nominal_baseline.is_file());
    assert!(stiff_baseline.is_file());
    let nominal_store = hrafnix_simulation::ZipZarrStore::open(&nominal_baseline).unwrap();
    assert_eq!(
        hrafnix_simulation::list_zarr_signals(&nominal_store).unwrap(),
        vec!["mass/a/position".to_owned()]
    );
    let stiff_store = hrafnix_simulation::ZipZarrStore::open(&stiff_baseline).unwrap();
    assert_eq!(
        hrafnix_simulation::list_zarr_signals(&stiff_store).unwrap(),
        vec!["mass/a/position".to_owned(), "mass/a/velocity".to_owned()]
    );

    // 3. `hrafnix check` passes now that baselines exist.
    let check_after = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(
        check_after.status.success(),
        "`hrafnix check` failed: {}",
        String::from_utf8_lossy(&check_after.stderr)
    );

    // 3b. Extra/orphaned `.hxrc` files under `tests/baselines/` are caught by `hrafnix check`.
    let orphan_top = project.root.join("tests/baselines/orphan.hxrc");
    let orphan_case = project
        .root
        .join("tests/baselines/spring_mass/stale_case.hxrc");
    std::fs::write(&orphan_top, b"orphan").unwrap();
    std::fs::write(&orphan_case, b"stale").unwrap();
    let check_extra = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(!check_extra.status.success());
    let extra_stderr = String::from_utf8_lossy(&check_extra.stderr);
    assert!(
        extra_stderr.contains("Unexpected baseline archive")
            && extra_stderr.contains("orphan.hxrc")
            && extra_stderr.contains("stale_case.hxrc"),
        "expected unexpected baseline diagnostics, got: {extra_stderr}"
    );
    std::fs::remove_file(&orphan_top).unwrap();
    std::fs::remove_file(&orphan_case).unwrap();

    // 4. `hrafnix test` passes against the saved baselines.
    let pass_run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test`");
    assert!(
        pass_run.status.success(),
        "`hrafnix test` failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&pass_run.stdout),
        String::from_utf8_lossy(&pass_run.stderr)
    );
    let pass_stdout = String::from_utf8_lossy(&pass_run.stdout);
    assert!(pass_stdout.contains("PASS spring_mass.toml::nominal"));
    assert!(pass_stdout.contains("PASS spring_mass.toml::stiff"));
    // Passing runs without `--keep-results` clean up their results/test/ run folder.
    let test_results_dir = project.root.join("results").join("test");
    assert!(
        !test_results_dir.exists() || std::fs::read_dir(&test_results_dir).unwrap().count() == 0
    );

    // 4b. `--keep-results` keeps the run folder under `results/test/` even on pass.
    let keep_run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .arg("--keep-results")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --keep-results`");
    assert!(keep_run.status.success());
    let kept_runs: Vec<_> = std::fs::read_dir(&test_results_dir)
        .expect("results/test directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    assert_eq!(kept_runs.len(), 1);
    assert!(kept_runs[0].join("nominal.hxr").is_dir());
    assert!(kept_runs[0].join("stiff.hxr").is_dir());

    // 5. Changing the `stiff` parameter override causes `hrafnix test --case stiff` to fail
    //    and automatically keep the failing `stiff.hxr` result under `results/test/`.
    project.write_file(
        "tests/spring_mass.toml",
        &test_toml.replace("value = 400.0", "value = 800.0"),
    );
    let fail_run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .args(["--test", "spring_mass.toml", "--case", "stiff"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test`");
    assert!(!fail_run.status.success());
    let fail_stderr = String::from_utf8_lossy(&fail_run.stderr);
    assert!(
        fail_stderr.contains("failed min-r2") || fail_stderr.contains("failed min-evs"),
        "expected metric failure diagnostic, got: {fail_stderr}"
    );
    let after_fail_runs: Vec<_> = std::fs::read_dir(&test_results_dir)
        .expect("results/test directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    assert_eq!(after_fail_runs.len(), 2);
}

#[test]
fn test_case_filter_across_multiple_files_and_missing_signal_validation() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &parameterized_spring_mass_model());

    project.write_file(
        "tests/alpha.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/position"]

[metrics]
min-r2 = 0.99

[[case]]
name = "alpha_only"
"#,
    );
    project.write_file(
        "tests/beta.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/position"]

[metrics]
min-r2 = 0.99

[[case]]
name = "beta_only"
"#,
    );

    let update = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .arg("--update")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update`");
    assert!(
        update.status.success(),
        "update failed: {}",
        String::from_utf8_lossy(&update.stderr)
    );

    // `--case` without `--test` matches across files without failing on non-matching files.
    let single_case = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .args(["--case", "beta_only"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --case beta_only`");
    assert!(
        single_case.status.success(),
        "expected pass:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&single_case.stdout),
        String::from_utf8_lossy(&single_case.stderr)
    );
    assert!(String::from_utf8_lossy(&single_case.stdout).contains("PASS beta.toml::beta_only"));

    // `--case` matching no file still errors cleanly.
    let unknown_case = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .args(["--case", "does_not_exist"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --case does_not_exist`");
    assert!(!unknown_case.status.success());
    assert!(String::from_utf8_lossy(&unknown_case.stderr).contains("does_not_exist"));

    let beta_baseline = project.root.join("tests/baselines/beta/beta_only.hxrc");
    let original_beta_bytes = std::fs::read(&beta_baseline).unwrap();

    // Refreshing an existing baseline with `--update` replaces it cleanly.
    let reupdate = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .args(["--test", "beta.toml", "--update"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update` on existing baseline");
    assert!(
        reupdate.status.success(),
        "re-updating existing baseline failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&reupdate.stdout),
        String::from_utf8_lossy(&reupdate.stderr)
    );

    // Typo in `signals` is caught by both `hrafnix test --update` and `hrafnix check`,
    // and failed `--update` preserves the existing valid baseline untouched.
    project.write_file(
        "tests/beta.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/nonexistent_signal"]

[metrics]
min-r2 = 0.99

[[case]]
name = "beta_only"
"#,
    );
    let check_typo = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(!check_typo.status.success());
    assert!(String::from_utf8_lossy(&check_typo.stderr).contains("mass/a/nonexistent_signal"));

    let update_typo = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .args(["--test", "beta.toml", "--update"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update`");
    assert!(!update_typo.status.success());
    assert!(
        String::from_utf8_lossy(&update_typo.stderr).contains("mass/a/nonexistent_signal"),
        "expected missing signal error, got stderr:\n{}\nstdout:\n{}",
        String::from_utf8_lossy(&update_typo.stderr),
        String::from_utf8_lossy(&update_typo.stdout)
    );
    assert_eq!(
        std::fs::read(&beta_baseline).unwrap(),
        original_beta_bytes,
        "failed --update must not overwrite existing valid baseline"
    );

    // Corrupt baseline in all-signals mode (no `signals` filter) is rejected by `hrafnix check`.
    project.write_file(
        "tests/beta.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"

[metrics]
min-r2 = 0.99

[[case]]
name = "beta_only"
"#,
    );
    std::fs::write(&beta_baseline, b"not a zip archive").unwrap();
    let check_corrupt = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(!check_corrupt.status.success());
    assert!(String::from_utf8_lossy(&check_corrupt.stderr).contains("invalid ZIP archive"));
}

#[test]
fn check_rejects_corrupted_signal_chunk_payload_and_ignores_symlink_cycles() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &parameterized_spring_mass_model());
    project.write_file(
        "tests/spring_mass.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/position"]

[metrics]
min-r2 = 0.99
"#,
    );

    let update = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .arg("--update")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update`");
    assert!(
        update.status.success(),
        "update failed: {}",
        String::from_utf8_lossy(&update.stderr)
    );

    let baseline_path = project.root.join("tests/baselines/spring_mass.hxrc");

    // Verify symlink cycles under `tests/baselines/` do not hang or break `hrafnix check`.
    #[cfg(unix)]
    {
        let baselines_dir = project.root.join("tests/baselines");
        std::os::unix::fs::symlink(&baselines_dir, baselines_dir.join("loop_a")).unwrap();
        std::os::unix::fs::symlink(&baselines_dir, baselines_dir.join("loop_b")).unwrap();
        let check_symlink = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .arg("check")
            .arg(&project.root)
            .env("LC_ALL", "en")
            .env_remove("LANGUAGE")
            .output()
            .expect("failed to run `hrafnix check` with symlink cycle");
        assert!(
            check_symlink.status.success(),
            "check should ignore directory symlink cycles, got: {}",
            String::from_utf8_lossy(&check_symlink.stderr)
        );
        std::fs::remove_file(baselines_dir.join("loop_a")).unwrap();
        std::fs::remove_file(baselines_dir.join("loop_b")).unwrap();

        // Verify orphaned symlinked `.hxrc` files ARE still detected as unexpected baselines.
        let orphan_link = baselines_dir.join("orphaned_link.hxrc");
        std::os::unix::fs::symlink(&baseline_path, &orphan_link).unwrap();
        let check_orphan_link = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .arg("check")
            .arg(&project.root)
            .env("LC_ALL", "en")
            .env_remove("LANGUAGE")
            .output()
            .expect("failed to run `hrafnix check` with orphaned symlinked baseline");
        assert!(
            !check_orphan_link.status.success(),
            "expected orphaned symlinked .hxrc to be reported"
        );
        assert!(
            String::from_utf8_lossy(&check_orphan_link.stderr).contains("orphaned_link.hxrc"),
            "expected orphaned_link.hxrc in stderr: {}",
            String::from_utf8_lossy(&check_orphan_link.stderr)
        );
        std::fs::remove_file(&orphan_link).unwrap();
    }

    // Corrupt one byte inside the stored signal chunk payload while keeping ZIP headers and `/time` valid.
    let mut raw = std::fs::read(&baseline_path).unwrap();
    let needle = b"components/mass/a/position/c/0";
    let header_pos = raw
        .windows(needle.len())
        .position(|window| window == needle)
        .expect("expected signal chunk local header in baseline archive");
    let local_header_start = header_pos - 30;
    let name_len = usize::from(u16::from_le_bytes([
        raw[local_header_start + 26],
        raw[local_header_start + 27],
    ]));
    let extra_len = usize::from(u16::from_le_bytes([
        raw[local_header_start + 28],
        raw[local_header_start + 29],
    ]));
    let data_offset = local_header_start + 30 + name_len + extra_len;
    raw[data_offset] ^= 0xff;
    std::fs::write(&baseline_path, &raw).unwrap();

    let check_corrupt_chunk = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check` on corrupted signal chunk");
    assert!(
        !check_corrupt_chunk.status.success(),
        "expected `hrafnix check` to reject corrupted signal chunk"
    );
    let stderr = String::from_utf8_lossy(&check_corrupt_chunk.stderr);
    assert!(
        stderr.contains("CRC-32") || stderr.contains("mass/a/position"),
        "expected signal chunk corruption diagnostic, got:\n{stderr}"
    );
}

#[test]
fn check_rejects_stale_baseline_when_component_is_renamed_in_model() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    let model = parameterized_spring_mass_model();
    project.write_file("models/spring_mass.hxm", &model);
    project.write_file(
        "tests/spring_mass.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/position"]

[metrics]
min-r2 = 0.99
"#,
    );

    let update = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .arg("--update")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update`");
    assert!(
        update.status.success(),
        "update failed: {}",
        String::from_utf8_lossy(&update.stderr)
    );

    // Rename the `mass` component instance in the model (keeping the built-in `component_key`)
    // while leaving the old baseline untouched.
    let renamed_model = model
        .replace("\"mass\"", "\"body\"")
        .replace("\"component_key\": \"body\"", "\"component_key\": \"mass\"");
    assert_ne!(renamed_model, model);
    project.write_file("models/spring_mass.hxm", &renamed_model);

    let check = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(
        !check.status.success(),
        "expected `hrafnix check` to fail after component rename"
    );
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        stderr.contains("mass/a/position"),
        "expected missing model signal diagnostic, got:\n{stderr}"
    );
}

#[test]
fn check_and_test_reject_misspelled_signal_metrics_override_keys() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &parameterized_spring_mass_model());
    project.write_file(
        "tests/spring_mass.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/position"]

[metrics]
min-r2 = 0.99
"#,
    );

    let update = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .arg("--update")
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test --update`");
    assert!(update.status.success());

    // Introduce a typo in `[signal-metrics]` while keeping `signals` valid.
    project.write_file(
        "tests/spring_mass.toml",
        r#"file-version = "1"
model = "spring_mass.hxm"
signals = ["mass/a/position"]

[metrics]
min-r2 = 0.99

[signal-metrics."mass/a/positon"]
max-smape = 0.5
"#,
    );

    let check = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix check`");
    assert!(
        !check.status.success(),
        "expected `hrafnix check` to reject misspelled signal-metrics key"
    );
    assert!(
        String::from_utf8_lossy(&check.stderr).contains("mass/a/positon"),
        "expected misspelled signal key in check stderr: {}",
        String::from_utf8_lossy(&check.stderr)
    );

    let run = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("test")
        .arg(&project.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .output()
        .expect("failed to run `hrafnix test`");
    assert!(
        !run.status.success(),
        "expected `hrafnix test` to reject misspelled signal-metrics key"
    );
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("mass/a/positon"),
        "expected misspelled signal key in test stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}
