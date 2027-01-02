//! Golden baseline regression tests for every project under `examples/`.
//!
//! Each example project is registered via [`example_project_tests!`] so `cargo-nextest`
//! discovers and schedules each example as an independent parallel test, while
//! [`all_example_projects_are_registered`] ensures no project under `examples/` is omitted.

use crate::common::TempProject;
use camino::Utf8PathBuf;
use hrafnix::check::check_project;
use hrafnix::test::{TestArgs, test_project};
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the `<repo>/examples` directory path.
fn examples_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// Discovers sorted directory names under `<repo>/examples/` that contain `hrafnix.toml`.
fn discover_example_project_names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(examples_root())
        .expect("failed to read examples/ directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && path.join("hrafnix.toml").is_file())
        .filter_map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(ToOwned::to_owned)
        })
        .collect();
    names.sort();
    names
}

/// Recursively copies `src` into `dst`, skipping any local `results/` output directory.
fn copy_project_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("failed to create destination directory");
    for entry in fs::read_dir(src).expect("failed to read source directory") {
        let entry = entry.expect("failed to read directory entry");
        let name = entry.file_name();
        if name == "results" {
            continue;
        }
        let src_path = entry.path();
        let dst_path = dst.join(&name);
        if entry.file_type().expect("file type").is_dir() {
            copy_project_tree(&src_path, &dst_path);
        } else {
            fs::copy(&src_path, &dst_path).expect("failed to copy project file");
        }
    }
}

/// Copies `examples/<name>` into an isolated temp directory and runs `check_project` and
/// `test_project` against its committed baselines.
fn run_example_project_test(name: &str) {
    let project_dir = examples_root().join(name);
    assert!(
        project_dir.join("hrafnix.toml").is_file(),
        "example project '{name}' not found at {}",
        project_dir.display()
    );

    let temp = TempProject::new();
    copy_project_tree(&project_dir, &temp.root);
    let root = Utf8PathBuf::try_from(temp.root.clone()).expect("UTF-8 temp path");

    let check_diags = check_project(&root);
    assert!(
        !check_diags.has_errors(),
        "hrafnix check failed for example '{name}': {check_diags:?}"
    );

    let args = TestArgs {
        path: Some(temp.root.clone()),
        test: None,
        case: None,
        threads: 0,
        update: false,
        keep_results: false,
    };
    let (results, test_diags) = test_project(&root, &args);
    assert!(
        !test_diags.has_errors(),
        "hrafnix test reported errors for example '{name}': {test_diags:?}"
    );
    assert!(
        !results.is_empty(),
        "expected at least one baseline test case in example '{name}'"
    );
    assert!(
        results.iter().all(|r| r.passed),
        "baseline test failed for example '{name}': {results:?}"
    );
}

/// Generates one `#[test]` per listed example project and records the list for completeness checks.
macro_rules! example_project_tests {
    ($($name:ident),+ $(,)?) => {
        /// Example project directory names registered as individual tests.
        const REGISTERED_EXAMPLES: &[&str] = &[$(stringify!($name)),+];

        $(
            #[test]
            fn $name() {
                run_example_project_test(stringify!($name));
            }
        )+
    };
}

example_project_tests!(
    spring_mass,
    signal_filters_and_control,
    signal_logic,
    signal_math,
    signal_monitoring,
    signal_shaping,
    signal_sources,
    signal_timing_and_routing,
);

#[test]
fn all_example_projects_are_registered() {
    let discovered = discover_example_project_names();
    let mut registered: Vec<String> = REGISTERED_EXAMPLES
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    registered.sort();
    assert_eq!(
        discovered, registered,
        "examples/ projects must match example_project_tests!(...) in crates/hrafnix/tests/examples/mod.rs"
    );
}
