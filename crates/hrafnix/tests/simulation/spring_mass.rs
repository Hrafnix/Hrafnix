//! End-to-end simulation integration tests for the spring-mass oscillator model.

use crate::common::TempProject;
use std::fs;
use std::process::Command;
use std::sync::Arc;
use zarrs::array::{Array, ArraySubset};
use zarrs::filesystem::FilesystemStore;

/// Real spring-mass oscillator model fixture (`k = 100 N/m`, `m = 1 kg`, `x0 = 0.1 m`, `dt = 1 ms`).
const SPRING_MASS_MODEL: &str = include_str!("../data/spring_mass.hxm");

/// Returns [`SPRING_MASS_MODEL`] with LF line endings so multi-line replacements work on Windows.
fn spring_mass_model() -> String {
    SPRING_MASS_MODEL.replace("\r\n", "\n")
}

/// Valid `hrafnix.toml` manifest fixture.
const VALID_MANIFEST: &str = r#"file-version = "1"

[package]
name = "spring_mass_example"
version = "0.1.0"
"#;

#[test]
#[allow(clippy::float_arithmetic, clippy::unwrap_used)]
fn simulate_free_mass_preserves_finite_state_at_numeric_limits() {
    for (mass, initial_velocity, velocity, position, step, expected_position) in [
        ("1e308", "2.0", 2.0, "0.1", "0.001", 0.102),
        ("1e308", "1e308", 1e308, "0.1", "0.001", 1e305),
        ("5e-324", "0.5", 0.5, "0.1", "0.001", 0.1005),
        ("1.0", "2.0", 2.0, "-1e308", "1e308", 1e308),
    ] {
        let project = TempProject::new();
        project.write_file("hrafnix.toml", VALID_MANIFEST);
        let model = spring_mass_model()
            .replace("\"value\": \"0.001\"", &format!("\"value\": \"{step}\""))
            .replace("\"value\": \"10.0\"", &format!("\"value\": \"{step}\""))
            .replace("\"value\": \"100.0\"", "\"value\": \"0.0\"")
            .replace("\"value\": \"0.1\"", &format!("\"value\": \"{position}\""))
            .replace(
                "\"value\": \"1.0\",\n            \"units\": \"u_mass_kilogram\"",
                &format!("\"value\": \"{mass}\",\n            \"units\": \"u_mass_kilogram\""),
            )
            .replace(
                "\"value\": \"0.0\",\n            \"units\": \"u_speed_meter_per_second\"",
                &format!(
                    "\"value\": \"{initial_velocity}\",\n            \"units\": \"u_speed_meter_per_second\""
                ),
            );
        project.write_file("models/spring_mass.hxm", &model);

        let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .arg("simulate")
            .arg(&project.root)
            .args(["--model", "spring_mass.hxm", "--print-result-path"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        let store = Arc::new(FilesystemStore::new(stdout.trim_end()).unwrap());
        let subset = ArraySubset::new_with_start_shape(vec![1], vec![1]).unwrap();
        let velocities: Vec<f64> = Array::open(Arc::clone(&store), "/components/mass/b/velocity")
            .unwrap()
            .retrieve_array_subset(&subset)
            .unwrap();
        let positions: Vec<f64> = Array::open(store, "/components/mass/b/position")
            .unwrap()
            .retrieve_array_subset(&subset)
            .unwrap();
        assert_eq!(velocities, [velocity]);
        assert!((positions.first().unwrap() / expected_position - 1.0).abs() < 1e-12);
    }
}

#[test]
#[allow(clippy::float_arithmetic, clippy::unwrap_used)]
fn simulate_mass_preserves_finite_velocity_at_numeric_limits() {
    for (step, position, stiffness, mass, expected_velocity) in [
        ("0.001", "1.0", "1e308", "1e308", -0.001 / 1.0000005),
        ("1.5", "0.1", "1e308", "1e308", -0.15 / 2.125),
        ("1.0", "1.0", "1e308", "1e306", -100.0 / 51.0),
        ("1e-300", "1.0", "1e308", "1e-300", -1e308 / (1.0 + 0.5e8)),
        ("1e-300", "1.0", "1.0", "1e-300", -1.0),
        ("1e-300", "1.0", "0.25", "1e-300", -0.25),
        ("1.5", "0.5", "1e-323", "5e-324", -1.5 / 3.25),
        ("1.5", "1e100", "1e-323", "5e-324", -3e100 / 3.25),
    ] {
        let model = spring_mass_model()
            .replace("\"value\": \"0.001\"", &format!("\"value\": \"{step}\""))
            .replace("\"value\": \"10.0\"", &format!("\"value\": \"{step}\""))
            .replace(
                "\"value\": \"100.0\"",
                &format!("\"value\": \"{stiffness}\""),
            )
            .replace("\"value\": \"0.1\"", &format!("\"value\": \"{position}\""))
            .replace(
                "\"value\": \"1.0\",\n            \"units\": \"u_mass_kilogram\"",
                &format!("\"value\": \"{mass}\",\n            \"units\": \"u_mass_kilogram\""),
            );
        let project = TempProject::new();
        project.write_file("hrafnix.toml", VALID_MANIFEST);
        project.write_file("models/spring_mass.hxm", &model);

        let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .arg("simulate")
            .arg(&project.root)
            .args(["--model", "spring_mass.hxm", "--print-result-path"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        let store = Arc::new(FilesystemStore::new(stdout.trim_end()).unwrap());
        let subset = ArraySubset::new_with_start_shape(vec![1], vec![1]).unwrap();
        let velocities: Vec<f64> = Array::open(store, "/components/mass/b/velocity")
            .unwrap()
            .retrieve_array_subset(&subset)
            .unwrap();
        let velocity = velocities.first().unwrap();
        assert!(
            (velocity / expected_velocity - 1.0).abs() < 1e-12,
            "expected {expected_velocity}, got {velocity}"
        );
    }
}

#[test]
#[allow(clippy::float_arithmetic, clippy::unwrap_used)]
fn simulate_spring_preserves_finite_initial_force_when_displacement_sum_overflows() {
    let model = spring_mass_model()
        .replace("\"value\": \"10.0\"", "\"value\": \"0.001\"")
        .replace("\"value\": \"0.1\"", "\"value\": \"-1e308\"")
        .replace("\"value\": \"100.0\"", "\"value\": \"0.1\"")
        .replacen(
            "\"value\": \"0.0\",\n            \"units\": \"u_length_meter\"",
            "\"value\": \"1e308\",\n            \"units\": \"u_length_meter\"",
            1,
        );
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", &model);

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("simulate")
        .arg(&project.root)
        .args(["--model", "spring_mass.hxm", "--print-result-path"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let store = Arc::new(FilesystemStore::new(stdout.trim_end()).unwrap());
    let subset = ArraySubset::new_with_start_shape(vec![0], vec![1]).unwrap();
    let forces: Vec<f64> = Array::open(store, "/components/spring/a/force")
        .unwrap()
        .retrieve_array_subset(&subset)
        .unwrap();
    assert!((forces.first().unwrap() / 2e307 - 1.0).abs() < 1e-15);
}

#[test]
#[allow(clippy::unwrap_used)]
fn simulate_spring_preserves_finite_reflected_waves_at_numeric_limits() {
    for (step, stiffness, velocity, expected_wave) in [
        ("0.001", "1000.0", "-1e308", 1e308),
        ("1.0", "1e308", "-0.25", 2.5e307),
        ("1.0", "5e-324", "-0.5", f64::from_bits(1)),
    ] {
        let model = spring_mass_model()
            .replace("\"value\": \"0.001\"", &format!("\"value\": \"{step}\""))
            .replace("\"value\": \"10.0\"", &format!("\"value\": \"{step}\""))
            .replace(
                "\"value\": \"100.0\"",
                &format!("\"value\": \"{stiffness}\""),
            )
            .replace("\"value\": \"0.1\"", "\"value\": \"0.0\"")
            .replace(
                "\"value\": \"0.0\",\n            \"units\": \"u_speed_meter_per_second\"",
                &format!(
                    "\"value\": \"{velocity}\",\n            \"units\": \"u_speed_meter_per_second\""
                ),
            );
        let project = TempProject::new();
        project.write_file("hrafnix.toml", VALID_MANIFEST);
        project.write_file("models/spring_mass.hxm", &model);

        let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .arg("simulate")
            .arg(&project.root)
            .args(["--model", "spring_mass.hxm", "--print-result-path"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        let store = Arc::new(FilesystemStore::new(stdout.trim_end()).unwrap());
        let subset = ArraySubset::new_with_start_shape(vec![1], vec![1]).unwrap();
        let waves: Vec<f64> = Array::open(store, "/components/spring/a/wave_variable")
            .unwrap()
            .retrieve_array_subset(&subset)
            .unwrap();
        assert_eq!(waves, [expected_wave]);
    }
}

#[test]
#[allow(clippy::unwrap_used)]
fn simulate_rejects_non_finite_mechanical_state_before_recording_it() {
    let model = spring_mass_model().replace("\"value\": \"0.001\"", "\"value\": \"10.0\"");
    let spring_overflow = model.replace("\"value\": \"100.0\"", "\"value\": \"1e308\"");
    let mass_overflow = model
        .replace("\"value\": \"100.0\"", "\"value\": \"0.0\"")
        .replace(
            "\"value\": \"0.0\",\n            \"units\": \"u_speed_meter_per_second\"",
            "\"value\": \"1e308\",\n            \"units\": \"u_speed_meter_per_second\"",
        );

    for (component, model) in [("spring", spring_overflow), ("mass", mass_overflow)] {
        let project = TempProject::new();
        project.write_file("hrafnix.toml", VALID_MANIFEST);
        project.write_file("models/spring_mass.hxm", &model);

        let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .arg("simulate")
            .arg(&project.root)
            .args(["--model", "spring_mass.hxm", "--print-result-path"])
            .env("LC_ALL", "en")
            .env_remove("LANGUAGE")
            .output()
            .unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success());
        assert_eq!(output.stdout, Vec::<u8>::new());
        assert!(
            stderr.contains(&format!("({component}): Simulation value '"))
                && stderr.contains("is not finite ("),
            "{stderr}"
        );

        let results: Vec<_> = fs::read_dir(project.root.join("results").join("simulation"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        if component == "spring" {
            assert!(results.is_empty(), "initialization did not succeed");
        } else {
            assert_eq!(results.len(), 1);
            let result = results.first().unwrap();
            let store = Arc::new(FilesystemStore::new(result).unwrap());
            let time = Array::open(store, "/time").unwrap();
            assert_eq!(time.shape(), &[1]);
        }
    }
}

#[test]
#[allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]
fn simulate_spring_mass_matches_analytical_harmonic_oscillator() {
    let project = TempProject::new();
    project.write_file("hrafnix.toml", VALID_MANIFEST);
    project.write_file("models/spring_mass.hxm", SPRING_MASS_MODEL);

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("simulate")
        .arg(&project.root)
        .args(["--model", "spring_mass.hxm"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `hrafnix simulate`");

    assert!(
        output.status.success(),
        "`hrafnix simulate` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Simulated 'spring_mass.hxm' (10000 steps)"));

    let results_dir = project.root.join("results").join("simulation");
    let stores: Vec<_> = fs::read_dir(&results_dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(stores.len(), 1);
    let zarr_path = &stores[0];

    let store = Arc::new(FilesystemStore::new(zarr_path).unwrap());
    let subset = ArraySubset::new_with_start_shape(vec![0], vec![10_001]).unwrap();

    let time_array = Array::open(Arc::clone(&store), "/time").unwrap();
    assert_eq!(time_array.shape(), &[10_001]);
    let times: Vec<f64> = time_array.retrieve_array_subset(&subset).unwrap();

    let pos_array = Array::open(Arc::clone(&store), "/components/mass/b/position").unwrap();
    let positions: Vec<f64> = pos_array.retrieve_array_subset(&subset).unwrap();

    let vel_array = Array::open(Arc::clone(&store), "/components/mass/b/velocity").unwrap();
    let velocities: Vec<f64> = vel_array.retrieve_array_subset(&subset).unwrap();

    let spring_force_array = Array::open(Arc::clone(&store), "/components/spring/b/force").unwrap();
    let spring_forces: Vec<f64> = spring_force_array.retrieve_array_subset(&subset).unwrap();
    let spring_wave_array =
        Array::open(Arc::clone(&store), "/components/spring/b/wave_variable").unwrap();
    let spring_waves: Vec<f64> = spring_wave_array.retrieve_array_subset(&subset).unwrap();

    // At t = 0 (x0 = 0.1 m, k = 100 N/m, v0 = 0), initial waves and forces are seeded before the
    // initial sample is recorded: f0 = k * (0 + (-0.1) + 0) = -10 N.
    assert!(
        (spring_forces[0] - (-10.0)).abs() < 1e-12,
        "expected initial spring force -10.0 N at t=0, got {}",
        spring_forces[0]
    );
    assert!(
        (spring_waves[0] - (-10.0)).abs() < 1e-12,
        "expected initial spring wave -10.0 N at t=0, got {}",
        spring_waves[0]
    );

    // Analytical solution for k = 100 N/m, m = 1 kg, x0 = 0.1 m, v0 = 0 m/s:
    //   omega = sqrt(k / m) = 10 rad/s
    //   x(t)  = 0.1 * cos(10 * t)
    //   v(t)  = -1.0 * sin(10 * t)
    // Over the first full period (t = 0..0.63 s, 630 steps), TLM with dt = 1 ms tracks the
    // analytical oscillator closely.
    let omega = 10.0_f64;
    let x0 = 0.1_f64;
    let mut max_pos_err = 0.0_f64;
    for i in 0..=630 {
        let t = times[i];
        let expected_x = x0 * libm::cos(omega * t);
        let err = (positions[i] - expected_x).abs();
        if err > max_pos_err {
            max_pos_err = err;
        }
    }
    assert!(
        max_pos_err < 2.0e-3,
        "TLM spring-mass position error over first period too large: {max_pos_err}"
    );

    // Check quarter-period velocity peak around t = pi / 20 ~= 0.157 s (step 157):
    // v(0.157) ~= -1.0 m/s.
    assert!(
        (velocities[157] - (-1.0)).abs() < 2.0e-2,
        "unexpected velocity at quarter period: {}",
        velocities[157]
    );

    // Verify long-term stability over all 10 seconds (no blow-up / NaN / energy divergence).
    assert!(
        positions.iter().all(|x| x.is_finite()),
        "position series contains non-finite values"
    );
    let max_abs_x = positions
        .iter()
        .copied()
        .map(f64::abs)
        .fold(0.0_f64, f64::max);
    assert!(
        (max_abs_x - x0).abs() < 5.0e-3,
        "oscillator amplitude drifted over 10 s: max |x| = {max_abs_x}"
    );
}
