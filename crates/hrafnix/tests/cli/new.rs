//! Integration tests for the `hrafnix new` subcommand.

use super::common::TempProject;
use std::fs;
use std::process::Command;

#[test]
fn localizes_new_subcommand_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .args(["new", "--help"])
        .env("LC_ALL", "de")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to get localized new help");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Erstellt ein neues Hrafnix-Projekt"));
    assert!(stdout.contains("Argumente:"));
    assert!(stdout.contains("Pfad, unter dem das neue Hrafnix-Projekt erstellt wird"));
    assert!(stdout.contains("Optionen:"));
    assert!(stdout.contains("Paketname für das Projekt"));
}

#[test]
fn new_creates_project_layout_and_passes_check() {
    let parent = TempProject::new();
    let project_dir = parent.root.join("my_oscillator");

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("new")
        .arg(&project_dir)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `new`");

    assert!(
        output.status.success(),
        "`new` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("'my_oscillator'"), "stdout was:\n{stdout}");

    assert!(project_dir.join("hrafnix.toml").is_file());
    assert!(project_dir.join("models").is_dir());
    assert!(project_dir.join("components").is_dir());
    assert!(project_dir.join("data").is_dir());

    let manifest = fs::read_to_string(project_dir.join("hrafnix.toml"))
        .expect("failed to read created hrafnix.toml");
    assert!(manifest.contains(r#"name = "my_oscillator""#));
    assert!(manifest.contains(r#"version = "0.1.0""#));

    let check = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("check")
        .arg(&project_dir)
        .output()
        .expect("failed to run `check` on new project");
    assert!(
        check.status.success(),
        "`check` failed on newly created project: {}",
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn new_accepts_explicit_scoped_package_name() {
    let parent = TempProject::new();
    let project_dir = parent.root.join("NotAValidKeyName");

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("new")
        .arg(&project_dir)
        .args(["--name", "@acme/hydraulics"])
        .output()
        .expect("failed to run `new --name`");

    assert!(
        output.status.success(),
        "`new --name` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let manifest = fs::read_to_string(project_dir.join("hrafnix.toml"))
        .expect("failed to read created hrafnix.toml");
    assert!(manifest.contains(r#"name = "@acme/hydraulics""#));
}

#[test]
fn new_rejects_existing_manifest_without_overwriting() {
    let project = TempProject::new();
    let original = "existing manifest content";
    project.write_file("hrafnix.toml", original);

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("new")
        .arg(&project.root)
        .args(["--name", "example"])
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `new` on existing project");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"), "stderr was:\n{stderr}");
    assert!(stderr.contains("hrafnix.toml"), "stderr was:\n{stderr}");
    assert_eq!(
        fs::read_to_string(project.root.join("hrafnix.toml")).expect("manifest should remain"),
        original
    );
}

#[test]
fn new_rejects_invalid_package_name_before_creating_directory() {
    let parent = TempProject::new();
    let project_dir = parent.root.join("BadName");

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("new")
        .arg(&project_dir)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `new` with invalid name");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"), "stderr was:\n{stderr}");
    assert!(stderr.contains("--name"), "stderr was:\n{stderr}");
    assert!(!project_dir.exists());
}

#[test]
fn new_infers_name_through_parent_directory_components() {
    let parent = TempProject::new();
    let project_dir = parent.root.join("parent_project");
    let nested = project_dir.join("nested");
    fs::create_dir_all(&nested).expect("failed to create nested directory");

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .arg("new")
        .arg("..")
        .current_dir(&nested)
        .output()
        .expect("failed to run `new ..`");

    assert!(
        output.status.success(),
        "`new ..` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest = fs::read_to_string(project_dir.join("hrafnix.toml"))
        .expect("failed to read created hrafnix.toml");
    assert!(manifest.contains(r#"name = "parent_project""#));
}

#[test]
fn new_rejects_parent_components_through_a_regular_file() {
    let parent = TempProject::new();
    parent.write_file("blocker", "not a directory");

    for path in ["blocker/../fresh", "blocker/child/../../fresh"] {
        let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
            .args(["new", path])
            .current_dir(&parent.root)
            .env("LC_ALL", "en")
            .env_remove("LANGUAGE")
            .env_remove("LANG")
            .output()
            .expect("failed to run `new` through a regular file");

        assert!(
            !output.status.success(),
            "`new {path}` unexpectedly succeeded"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("error:"), "stderr was:\n{stderr}");
        assert!(!parent.root.join("fresh").exists());
    }
}

#[cfg(unix)]
#[test]
fn new_resolves_symlinks_after_returning_from_a_missing_component() {
    let parent = TempProject::new();
    let base = parent.root.join("base");
    let other_child = parent.root.join("other").join("child");
    fs::create_dir_all(&base).expect("failed to create base");
    fs::create_dir_all(&other_child).expect("failed to create other/child");
    std::os::unix::fs::symlink(&other_child, base.join("link")).expect("failed to create link");

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .args(["new", "base/missing/../link/../demo"])
        .current_dir(&parent.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `new` through a symlink");

    assert!(
        output.status.success(),
        "`new` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        parent
            .root
            .join("other")
            .join("demo")
            .join("hrafnix.toml")
            .is_file()
    );
    assert!(!base.join("demo").exists());
}

#[cfg(unix)]
#[test]
fn new_rejects_parent_components_through_a_dangling_symlink() {
    let parent = TempProject::new();
    let base = parent.root.join("base");
    fs::create_dir_all(&base).expect("failed to create base");
    std::os::unix::fs::symlink("../other/missing", base.join("link"))
        .expect("failed to create dangling symlink");

    let output = Command::new(env!("CARGO_BIN_EXE_hrafnix"))
        .args(["new", "base/link/../demo"])
        .current_dir(&parent.root)
        .env("LC_ALL", "en")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .output()
        .expect("failed to run `new` through a dangling symlink");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"), "stderr was:\n{stderr}");
    assert!(!base.join("demo").exists());
    assert!(!parent.root.join("other").exists());
}
