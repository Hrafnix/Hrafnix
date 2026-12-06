//! Tests for shared file snapshots, explicit validation, and invalidation.

use super::common::{self, TestDirectory};
use camino::{Utf8Component, Utf8Path, Utf8PathBuf};
use hrafnix_common::project::{PackageVersion, ProjectPackage};
use hrafnix_common::source::ComponentSource;
use hrafnix_files::cache::FileCache;
use hrafnix_files::formats::{component, model, project};
use hrafnix_keys::{ProjectKey, project_key};
use hrafnix_message::message::MessageLevel;
use serde_json::{Value, json};
use std::fs;
use std::sync::{Arc, Barrier};
use std::thread;

/// Copies a minimal model or component into the test directory.
fn copy_fixture(directory: &TestDirectory, name: &str) -> Utf8PathBuf {
    let path = directory.path.join(name);
    let fixture = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name);
    fs::copy(fixture, &path).unwrap();
    path
}

/// Writes a minimal project manifest.
fn write_project(path: &Utf8Path, version: &str) {
    fs::write(
        path,
        format!("file-version = \"1\"\n[package]\nname = \"example\"\nversion = \"{version}\"\n"),
    )
    .unwrap();
}

/// Creates package provenance for external component reads.
fn package(name: &str, patch: u16) -> ProjectPackage {
    ProjectPackage::new(
        ProjectKey::new(name.into()).unwrap(),
        PackageVersion::from_parts(1, 2, patch),
    )
}

#[test]
fn relative_paths_are_rejected_by_direct_and_cached_reads() {
    let cache = FileCache::new();
    let shared = cache.clone();
    for path in [
        "",
        "Cargo.toml",
        "./model.hxm",
        "../component.hxc",
        "missing/./model.hxm",
        "missing//component.hxc/",
    ] {
        let path = Utf8Path::new(path);
        let errors = [
            project::read_project_file(path).unwrap_err(),
            model::read_model_file(path).unwrap_err(),
            component::read_component_file(path, None).unwrap_err(),
            cache.read_project_file(path).unwrap_err(),
            cache.read_model_file(path).unwrap_err(),
            cache.read_component_file(path, None).unwrap_err(),
            shared.read_project_file(path).unwrap_err(),
            shared.read_model_file(path).unwrap_err(),
            shared
                .read_component_file(path, Some(&package("@example/components", 3)))
                .unwrap_err(),
        ];
        for error in errors {
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_io_path_not_absolute"
            );
            assert_eq!(
                error.translate_data().message_params()["path"].as_str(),
                path.as_str()
            );
            assert!(error.extra_detail().is_none());
        }
    }
}

#[test]
fn cache_hits_share_snapshots_without_accessing_disk() {
    let directory = TestDirectory::new();
    let project_path = directory.path.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let model_path = copy_fixture(&directory, "minimal.hxm");
    let component_path = copy_fixture(&directory, "minimal.hxc");
    let cache = FileCache::new();
    let shared = cache.clone();

    let project = cache.read_project_file(&project_path).unwrap();
    let model = cache.read_model_file(&model_path).unwrap();
    let component = cache.read_component_file(&component_path, None).unwrap();
    assert_eq!(
        project.file(),
        &project::read_project_file(&project_path).unwrap()
    );
    assert_eq!(model.file(), &model::read_model_file(&model_path).unwrap());
    assert_eq!(
        component.file(),
        &component::read_component_file(&component_path, None).unwrap()
    );
    assert!(model.file().validate().is_ok());
    assert!(component.file().validate().is_ok());
    assert!(project.is_current());
    assert!(model.is_current());
    assert!(component.is_current());

    fs::remove_file(&project_path).unwrap();
    fs::remove_file(&model_path).unwrap();
    fs::remove_file(&component_path).unwrap();
    assert!(project.is_current());
    assert!(model.is_current());
    assert!(component.is_current());
    assert!(Arc::ptr_eq(
        &project,
        &shared.read_project_file(&project_path).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &model,
        &shared.read_model_file(&model_path).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &component,
        &shared.read_component_file(&component_path, None).unwrap()
    ));
}

#[test]
fn changes_remain_cached_until_path_invalidation() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let other_path = directory.path.join("other.toml");
    write_project(&path, "1.2.3");
    write_project(&other_path, "1.2.3");
    let cache = FileCache::default();
    let shared = cache.clone();
    let original = cache.read_project_file(&path).unwrap();
    let original_clone = Arc::clone(&original);
    let other = cache.read_project_file(&other_path).unwrap();

    write_project(&path, "1.2.4");
    assert!(original.is_current());
    assert!(Arc::ptr_eq(
        &original,
        &cache.read_project_file(&path).unwrap()
    ));
    shared.invalidate(&path);
    assert!(!original.is_current());
    assert!(!original_clone.is_current());
    assert!(other.is_current());
    let updated = cache.read_project_file(&path).unwrap();
    assert!(!Arc::ptr_eq(&original, &updated));
    assert!(updated.is_current());
    assert!(!original.is_current());
    assert_eq!(original.file().package().version().patch(), 3);
    assert_eq!(updated.file().package().version().patch(), 4);
    assert!(Arc::ptr_eq(
        &other,
        &shared.read_project_file(&other_path).unwrap()
    ));
    shared.invalidate(&directory.path.join("not-cached"));
    assert!(other.is_current());
    assert!(updated.is_current());
    shared.invalidate(&path);
    assert!(!updated.is_current());
    let reloaded = cache.read_project_file(&path).unwrap();
    assert!(!Arc::ptr_eq(&updated, &reloaded));
    assert!(reloaded.is_current());
    assert!(!original.is_current());
    assert!(!updated.is_current());
}

#[test]
fn equivalent_path_spellings_share_entries_without_rewriting_read_paths() {
    let directory = TestDirectory::new();
    let model_path = copy_fixture(&directory, "minimal.hxm");
    let component_path = copy_fixture(&directory, "minimal.hxc");
    let project_path = directory.path.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let directory_string = directory.path.as_str();
    let aliases = |name: &str| {
        [
            Utf8PathBuf::from(format!("{directory_string}/./{name}")),
            Utf8PathBuf::from(format!("{directory_string}//{name}")),
            Utf8PathBuf::from(format!("{directory_string}/{name}/")),
        ]
    };
    let cache = FileCache::new();
    let project = cache.read_project_file(&project_path).unwrap();
    let model = cache.read_model_file(&model_path).unwrap();
    let component_alias = aliases("minimal.hxc")[0].clone();
    let component = cache.read_component_file(&component_alias, None).unwrap();
    let ComponentSource::File { path } = component.file().source() else {
        panic!("Expected a local component source");
    };
    assert_eq!(path.as_str(), component_alias.as_str());
    assert!(Arc::ptr_eq(
        &component,
        &cache.read_component_file(&component_path, None).unwrap()
    ));

    for alias in aliases("hrafnix.toml") {
        assert!(Arc::ptr_eq(
            &project,
            &cache.read_project_file(&alias).unwrap()
        ));
    }
    for alias in aliases("minimal.hxm") {
        assert!(Arc::ptr_eq(&model, &cache.read_model_file(&alias).unwrap()));
    }
    for alias in aliases("minimal.hxc") {
        assert!(Arc::ptr_eq(
            &component,
            &cache.read_component_file(&alias, None).unwrap()
        ));
    }

    cache.invalidate(&aliases("hrafnix.toml")[0]);
    cache.invalidate(&aliases("minimal.hxm")[1]);
    cache.invalidate(&aliases("minimal.hxc")[2]);
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
}

#[test]
fn parent_segments_do_not_alias_cached_files() {
    let directory = TestDirectory::new();
    copy_fixture(&directory, "minimal.hxm");
    copy_fixture(&directory, "minimal.hxc");
    write_project(&directory.path.join("hrafnix.toml"), "1.2.3");
    let directory_path = &directory.path;
    let cache = FileCache::new();
    let project = cache
        .read_project_file(&directory_path.join("hrafnix.toml"))
        .unwrap();
    let model = cache
        .read_model_file(&directory_path.join("minimal.hxm"))
        .unwrap();
    let component = cache
        .read_component_file(&directory_path.join("minimal.hxc"), None)
        .unwrap();
    let separator = std::path::MAIN_SEPARATOR;

    // On Unix, traversing through a nonexistent directory before `..` fails with ENOENT.
    // On Windows, Win32 lexically collapses non-verbatim `missing\..` before hitting disk.
    #[cfg(unix)]
    {
        let [project_alias, model_alias, component_alias] =
            ["hrafnix.toml", "minimal.hxm", "minimal.hxc"].map(|name| {
                Utf8PathBuf::from(format!(
                    "{directory_path}{separator}missing{separator}..{separator}{name}"
                ))
            });

        assert_eq!(
            cache.read_project_file(&project_alias).unwrap_err(),
            project::read_project_file(&project_alias).unwrap_err()
        );
        assert_eq!(
            cache.read_model_file(&model_alias).unwrap_err(),
            model::read_model_file(&model_alias).unwrap_err()
        );
        assert_eq!(
            cache
                .read_component_file(&component_alias, None)
                .unwrap_err(),
            component::read_component_file(&component_alias, None).unwrap_err()
        );

        cache.invalidate(&project_alias);
        cache.invalidate(&model_alias);
        cache.invalidate(&component_alias);
        assert!(project.is_current());
        assert!(model.is_current());
        assert!(component.is_current());
    }

    fs::create_dir(directory_path.join("existing")).unwrap();
    let [
        existing_project_alias,
        existing_model_alias,
        existing_component_alias,
    ] = ["hrafnix.toml", "minimal.hxm", "minimal.hxc"].map(|name| {
        Utf8PathBuf::from(format!(
            "{directory_path}{separator}existing{separator}..{separator}{name}"
        ))
    });

    let distinct_project = cache.read_project_file(&existing_project_alias).unwrap();
    let distinct_model = cache.read_model_file(&existing_model_alias).unwrap();
    let distinct_component = cache
        .read_component_file(&existing_component_alias, None)
        .unwrap();
    assert!(!Arc::ptr_eq(&project, &distinct_project));
    assert!(!Arc::ptr_eq(&model, &distinct_model));
    assert!(!Arc::ptr_eq(&component, &distinct_component));
    assert_eq!(project.file(), distinct_project.file());
    assert_eq!(model.file(), distinct_model.file());
    assert!(distinct_project.is_current());
    assert!(distinct_model.is_current());
    assert!(distinct_component.is_current());

    cache.invalidate(&existing_project_alias);
    cache.invalidate(&existing_model_alias);
    cache.invalidate(&existing_component_alias);
    assert!(!distinct_project.is_current());
    assert!(!distinct_model.is_current());
    assert!(!distinct_component.is_current());
    assert!(project.is_current());
    assert!(model.is_current());
    assert!(component.is_current());
}

#[test]
fn component_provenance_mismatch_replaces_cached_snapshot() {
    let directory = TestDirectory::new();
    let path = copy_fixture(&directory, "minimal.hxc");
    let cache = FileCache::new();
    let shared = cache.clone();
    let local = cache.read_component_file(&path, None).unwrap();
    assert_eq!(
        local.file().source(),
        &ComponentSource::File { path: path.clone() }
    );
    assert!(local.is_current());

    let mut previous = local;
    let packages = [
        package("@example/components", 3),
        package("@example/components", 4),
        package("@another/components", 3),
    ];
    for package in &packages {
        let external = cache.read_component_file(&path, Some(package)).unwrap();
        assert_eq!(
            external.file().source(),
            &ComponentSource::ExternalFile {
                path: path.clone(),
                package: package.clone(),
            }
        );
        assert!(Arc::ptr_eq(
            &external,
            &cache.read_component_file(&path, Some(package)).unwrap()
        ));
        assert!(external.is_current());
        assert!(!previous.is_current());
        assert_ne!(previous.file().file_hash(), external.file().file_hash());
        assert_ne!(
            previous.file().interface_hash(),
            external.file().interface_hash()
        );
        previous = external;
    }

    let last_package = &packages[2];
    fs::remove_file(&path).unwrap();
    assert!(Arc::ptr_eq(
        &previous,
        &cache
            .read_component_file(&path, Some(last_package))
            .unwrap()
    ));
    assert!(cache.read_component_file(&path, None).is_err());
    assert!(previous.is_current());

    shared.invalidate(&path);
    assert!(!previous.is_current());
    assert!(
        cache
            .read_component_file(&path, Some(last_package))
            .is_err()
    );
}

#[test]
fn component_path_invalidation_preserves_other_paths() {
    let directory = TestDirectory::new();
    let path = copy_fixture(&directory, "minimal.hxc");
    let other_path = directory.path.join("other.hxc");
    fs::copy(&path, &other_path).unwrap();
    let cache = FileCache::new();
    let shared = cache.clone();
    let provenance = package("@example/components", 3);
    let original = cache.read_component_file(&path, Some(&provenance)).unwrap();
    let other = cache
        .read_component_file(&other_path, Some(&provenance))
        .unwrap();
    fs::remove_file(&other_path).unwrap();

    shared.invalidate(&path);
    assert!(!original.is_current());
    assert!(other.is_current());
    assert!(Arc::ptr_eq(
        &other,
        &shared
            .read_component_file(&other_path, Some(&provenance))
            .unwrap()
    ));
    let reloaded = cache.read_component_file(&path, Some(&provenance)).unwrap();
    assert!(!Arc::ptr_eq(&original, &reloaded));
    assert!(reloaded.is_current());
    assert!(!original.is_current());
    assert_eq!(original.file(), reloaded.file());
    assert!(Arc::ptr_eq(
        &reloaded,
        &shared
            .read_component_file(&path, Some(&provenance))
            .unwrap()
    ));
}

#[test]
fn invalidation_removes_every_format_at_the_path() {
    let directory = TestDirectory::new();
    let path = directory.path.join("changing-format");
    let cache = FileCache::new();
    write_project(&path, "1.2.3");
    let project = cache.read_project_file(&path).unwrap();
    fs::write(
        &path,
        format!(
            "{{\"file-version\":\"1\",\"model\":{}}}",
            common::contents("model")
        ),
    )
    .unwrap();
    let model = cache.read_model_file(&path).unwrap();
    fs::write(
        &path,
        format!(
            "{{\"file-version\":\"1\",\"component\":{}}}",
            common::contents("component")
        ),
    )
    .unwrap();
    let component = cache.read_component_file(&path, None).unwrap();
    fs::remove_file(&path).unwrap();
    cache.invalidate(&path);
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert_eq!(project.file().package().version().patch(), 3);
    assert!(model.file().validate().is_ok());
    assert!(component.file().validate().is_ok());
    assert!(cache.read_project_file(&path).is_err());
    assert!(cache.read_model_file(&path).is_err());
    assert!(cache.read_component_file(&path, None).is_err());
}

#[test]
fn clear_removes_all_formats_and_paths_from_shared_handles() {
    let directory = TestDirectory::new();
    let project_path = directory.path.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let model_path = copy_fixture(&directory, "minimal.hxm");
    let component_path = copy_fixture(&directory, "minimal.hxc");
    let external_component_path = directory.path.join("external.hxc");
    fs::copy(&component_path, &external_component_path).unwrap();
    let cache = FileCache::new();
    let shared = cache.clone();
    let project = cache.read_project_file(&project_path).unwrap();
    let model = cache.read_model_file(&model_path).unwrap();
    let component = cache.read_component_file(&component_path, None).unwrap();
    let provenance = package("@example/components", 3);
    let external = cache
        .read_component_file(&external_component_path, Some(&provenance))
        .unwrap();

    shared.clear();
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert!(!external.is_current());
    let new_project = cache.read_project_file(&project_path).unwrap();
    let new_model = cache.read_model_file(&model_path).unwrap();
    let new_component = cache.read_component_file(&component_path, None).unwrap();
    let new_external = cache
        .read_component_file(&external_component_path, Some(&provenance))
        .unwrap();
    assert!(!Arc::ptr_eq(&project, &new_project));
    assert!(!Arc::ptr_eq(&model, &new_model));
    assert!(!Arc::ptr_eq(&component, &new_component));
    assert!(!Arc::ptr_eq(&external, &new_external));
    assert!(new_project.is_current());
    assert!(new_model.is_current());
    assert!(new_component.is_current());
    assert!(new_external.is_current());
    assert_eq!(project.file(), new_project.file());
    assert_eq!(model.file(), new_model.file());
    assert_eq!(component.file(), new_component.file());
    assert_eq!(external.file(), new_external.file());
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert!(!external.is_current());

    shared.clear();
    shared.clear();
    assert!(!new_project.is_current());
    assert!(!new_model.is_current());
    assert!(!new_component.is_current());
    assert!(!new_external.is_current());
}

#[test]
fn drain_removes_all_formats_and_paths_from_shared_handles() {
    let directory = TestDirectory::new();
    let project_path = directory.path.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let model_path = copy_fixture(&directory, "minimal.hxm");
    let component_path = copy_fixture(&directory, "minimal.hxc");
    let external_component_path = directory.path.join("external.hxc");
    fs::copy(&component_path, &external_component_path).unwrap();
    let cache = FileCache::new();
    let shared = cache.clone();
    let project = cache.read_project_file(&project_path).unwrap();
    let model = cache.read_model_file(&model_path).unwrap();
    let component = cache.read_component_file(&component_path, None).unwrap();
    let provenance = package("@example/components", 3);
    let external = cache
        .read_component_file(&external_component_path, Some(&provenance))
        .unwrap();

    shared.drain();
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert!(!external.is_current());
    let new_project = cache.read_project_file(&project_path).unwrap();
    let new_model = cache.read_model_file(&model_path).unwrap();
    let new_component = cache.read_component_file(&component_path, None).unwrap();
    let new_external = cache
        .read_component_file(&external_component_path, Some(&provenance))
        .unwrap();
    assert!(!Arc::ptr_eq(&project, &new_project));
    assert!(!Arc::ptr_eq(&model, &new_model));
    assert!(!Arc::ptr_eq(&component, &new_component));
    assert!(!Arc::ptr_eq(&external, &new_external));
    assert!(new_project.is_current());
    assert!(new_model.is_current());
    assert!(new_component.is_current());
    assert!(new_external.is_current());
    assert_eq!(project.file(), new_project.file());
    assert_eq!(model.file(), new_model.file());
    assert_eq!(component.file(), new_component.file());
    assert_eq!(external.file(), new_external.file());

    shared.drain();
    shared.drain();
    assert!(!new_project.is_current());
    assert!(!new_model.is_current());
    assert!(!new_component.is_current());
    assert!(!new_external.is_current());
}

#[test]
fn failed_reads_are_not_cached() {
    let directory = TestDirectory::new();
    let path = directory.path.join("repaired-file");
    let cache = FileCache::new();
    assert!(cache.read_project_file(&path).is_err());
    assert!(cache.read_model_file(&path).is_err());
    assert!(cache.read_component_file(&path, None).is_err());

    fs::write(&path, "invalid file content").unwrap();
    assert_eq!(
        cache.read_project_file(&path).unwrap_err(),
        project::read_project_file(&path).unwrap_err()
    );
    assert_eq!(
        cache.read_model_file(&path).unwrap_err(),
        model::read_model_file(&path).unwrap_err()
    );
    assert_eq!(
        cache.read_component_file(&path, None).unwrap_err(),
        component::read_component_file(&path, None).unwrap_err()
    );

    write_project(&path, "1.2.3");
    cache.read_project_file(&path).unwrap();
    for root in ["model", "component"] {
        fs::write(
            &path,
            format!(
                "{{\"file-version\":\"1\",\"{root}\":{}}}",
                common::contents(root)
            ),
        )
        .unwrap();
        if root == "model" {
            cache.read_model_file(&path).unwrap();
        } else {
            cache.read_component_file(&path, None).unwrap();
        }
    }
}

#[test]
fn invalid_snapshots_are_cached_for_explicit_validation() {
    let directory = TestDirectory::new();
    let cache = FileCache::new();
    for root in ["model", "component"] {
        let path = directory.path.join(format!("invalid-{root}.json"));
        let mut contents: Value = serde_json::from_str(&common::contents(root)).unwrap();
        contents["connections"] = json!([{
            "from_component": "missing", "from_port": "output",
            "to_component": "missing", "to_port": "input",
            "line": {"midpoints": [{"x": -10, "y": -10}, {"x": -20, "y": -20}, {"x": -10, "y": -10}]}
        }]);
        fs::write(
            &path,
            format!("{{\"file-version\":\"1\",\"{root}\":{contents}}}"),
        )
        .unwrap();

        let mut diagnostics = if root == "model" {
            cache
                .read_model_file(&path)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        } else {
            cache
                .read_component_file(&path, None)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        };
        let expected = if root == "model" {
            model::read_model_file(&path)
                .unwrap()
                .validate()
                .unwrap_err()
        } else {
            component::read_component_file(&path, None)
                .unwrap()
                .validate()
                .unwrap_err()
        };
        assert_eq!(diagnostics, expected);
        assert_ne!(diagnostics, []);
        assert!(
            diagnostics
                .iter()
                .all(|error| error.level() == MessageLevel::Error)
        );
        diagnostics[0].override_occurrence_count(99);
        diagnostics.clear();
        fs::remove_file(&path).unwrap();
        let cached = if root == "model" {
            cache
                .read_model_file(&path)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        } else {
            cache
                .read_component_file(&path, None)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        };
        assert_eq!(cached, expected);
    }
}

#[test]
fn concurrent_misses_share_one_snapshot_for_each_format() {
    let directory = TestDirectory::new();
    let project_path = directory.path.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let model_path = copy_fixture(&directory, "minimal.hxm");
    let component_path = copy_fixture(&directory, "minimal.hxc");
    let cache = FileCache::new();
    let barrier = Arc::new(Barrier::new(8));
    let provenance = ProjectPackage::new(
        project_key!("@example/components").into(),
        PackageVersion::new(),
    );

    thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let cache = cache.clone();
                let barrier = Arc::clone(&barrier);
                let project_path = &project_path;
                let model_path = &model_path;
                let component_path = &component_path;
                let provenance = &provenance;
                scope.spawn(move || {
                    barrier.wait();
                    let project = cache.read_project_file(project_path).unwrap();
                    barrier.wait();
                    let model = cache.read_model_file(model_path).unwrap();
                    barrier.wait();
                    let component = cache
                        .read_component_file(component_path, Some(provenance))
                        .unwrap();
                    (project, model, component)
                })
            })
            .collect();
        let snapshots: Vec<_> = handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect();
        for (project, model, component) in &snapshots {
            assert!(Arc::ptr_eq(project, &snapshots[0].0));
            assert!(Arc::ptr_eq(model, &snapshots[0].1));
            assert!(Arc::ptr_eq(component, &snapshots[0].2));
            assert!(project.is_current());
            assert!(model.is_current());
            assert!(component.is_current());
        }
    });
}

#[test]
fn invalidation_is_visible_across_threads() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    write_project(&path, "1.2.3");
    let cache = FileCache::new();
    let shared = cache.clone();
    let snapshot = cache.read_project_file(&path).unwrap();
    let barrier = Barrier::new(2);

    thread::scope(|scope| {
        scope.spawn(|| {
            let handle = shared.read_project_file(&path).unwrap();
            assert!(Arc::ptr_eq(&snapshot, &handle));
            assert!(handle.is_current());
            barrier.wait();
            barrier.wait();
            assert!(!handle.is_current());
            assert_eq!(handle.file().package().version().patch(), 3);
        });
        barrier.wait();
        cache.invalidate(&path);
        barrier.wait();
    });
    assert!(!snapshot.is_current());
}

#[test]
fn invalidation_does_not_affect_independent_caches() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    write_project(&path, "1.2.3");
    let cache = FileCache::new();
    let other_cache = FileCache::new();
    let snapshot = cache.read_project_file(&path).unwrap();
    let other_snapshot = other_cache.read_project_file(&path).unwrap();

    cache.invalidate(&path);
    assert!(!snapshot.is_current());
    assert!(other_snapshot.is_current());
    cache.clear();
    assert!(other_snapshot.is_current());
    assert!(Arc::ptr_eq(
        &other_snapshot,
        &other_cache.read_project_file(&path).unwrap()
    ));
}

#[test]
fn invalidate_prefix_removes_matching_subtree_without_touching_siblings() {
    let directory = TestDirectory::new();
    let target_dir = directory.path.join("pkg");
    let nested_dir = target_dir.join("sub");
    let sibling_dir = directory.path.join("pkg-other");
    fs::create_dir_all(&nested_dir).unwrap();
    fs::create_dir_all(&sibling_dir).unwrap();

    let fixture_dir = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let target_project_path = target_dir.join("hrafnix.toml");
    write_project(&target_project_path, "1.0.0");
    let target_model_path = nested_dir.join("minimal.hxm");
    fs::copy(fixture_dir.join("minimal.hxm"), &target_model_path).unwrap();
    let target_component_path = nested_dir.join("minimal.hxc");
    fs::copy(fixture_dir.join("minimal.hxc"), &target_component_path).unwrap();
    let target_external_path = nested_dir.join("external.hxc");
    fs::copy(fixture_dir.join("minimal.hxc"), &target_external_path).unwrap();

    let sibling_project_path = sibling_dir.join("hrafnix.toml");
    write_project(&sibling_project_path, "2.0.0");
    let sibling_model_path = sibling_dir.join("minimal.hxm");
    fs::copy(fixture_dir.join("minimal.hxm"), &sibling_model_path).unwrap();
    let sibling_component_path = sibling_dir.join("minimal.hxc");
    fs::copy(fixture_dir.join("minimal.hxc"), &sibling_component_path).unwrap();
    let sibling_external_path = sibling_dir.join("external.hxc");
    fs::copy(fixture_dir.join("minimal.hxc"), &sibling_external_path).unwrap();

    let cache = FileCache::new();
    let shared = cache.clone();
    let provenance = package("@example/components", 1);

    let target_project = cache.read_project_file(&target_project_path).unwrap();
    let target_model = cache.read_model_file(&target_model_path).unwrap();
    let target_local = cache
        .read_component_file(&target_component_path, None)
        .unwrap();
    let target_external = cache
        .read_component_file(&target_external_path, Some(&provenance))
        .unwrap();

    let sibling_project = cache.read_project_file(&sibling_project_path).unwrap();
    let sibling_model = cache.read_model_file(&sibling_model_path).unwrap();
    let sibling_local = cache
        .read_component_file(&sibling_component_path, None)
        .unwrap();
    let sibling_external = cache
        .read_component_file(&sibling_external_path, Some(&provenance))
        .unwrap();

    fs::remove_dir_all(&target_dir).unwrap();
    fs::remove_dir_all(&sibling_dir).unwrap();

    shared.invalidate_prefix(&target_dir);

    assert!(!target_project.is_current());
    assert!(!target_model.is_current());
    assert!(!target_local.is_current());
    assert!(!target_external.is_current());
    assert!(cache.read_project_file(&target_project_path).is_err());
    assert!(cache.read_model_file(&target_model_path).is_err());
    assert!(
        cache
            .read_component_file(&target_component_path, None)
            .is_err()
    );
    assert!(
        cache
            .read_component_file(&target_external_path, Some(&provenance))
            .is_err()
    );

    assert!(sibling_project.is_current());
    assert!(sibling_model.is_current());
    assert!(sibling_local.is_current());
    assert!(sibling_external.is_current());
    assert!(Arc::ptr_eq(
        &sibling_project,
        &cache.read_project_file(&sibling_project_path).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &sibling_model,
        &cache.read_model_file(&sibling_model_path).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &sibling_local,
        &cache
            .read_component_file(&sibling_component_path, None)
            .unwrap()
    ));
    assert!(Arc::ptr_eq(
        &sibling_external,
        &cache
            .read_component_file(&sibling_external_path, Some(&provenance))
            .unwrap()
    ));
}

#[test]
fn invalidate_prefix_ignores_non_absolute_prefixes() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    write_project(&path, "1.2.3");
    let cache = FileCache::new();
    let snapshot = cache.read_project_file(&path).unwrap();
    let relative: Utf8PathBuf = path
        .components()
        .filter(|component| matches!(component, Utf8Component::Normal(_)))
        .collect();

    for prefix in [Utf8Path::new(""), Utf8Path::new("."), &relative] {
        cache.invalidate_prefix(prefix);
        assert!(snapshot.is_current());
        assert!(Arc::ptr_eq(
            &snapshot,
            &cache.read_project_file(&path).unwrap()
        ));
    }
}

#[test]
fn invalidate_prefix_matches_exact_file_path_without_touching_siblings() {
    let directory = TestDirectory::new();
    let target_path = copy_fixture(&directory, "minimal.hxc");
    let sibling_prefix_path = directory.path.join("minimal.hxc.other");
    fs::copy(&target_path, &sibling_prefix_path).unwrap();
    let other_path = copy_fixture(&directory, "minimal.hxm");

    let cache = FileCache::new();
    let shared = cache.clone();
    let target = cache.read_component_file(&target_path, None).unwrap();
    let sibling = cache
        .read_component_file(&sibling_prefix_path, None)
        .unwrap();
    let other = cache.read_model_file(&other_path).unwrap();

    fs::remove_file(&target_path).unwrap();
    fs::remove_file(&sibling_prefix_path).unwrap();
    fs::remove_file(&other_path).unwrap();

    shared.invalidate_prefix(&target_path);

    assert!(!target.is_current());
    assert!(cache.read_component_file(&target_path, None).is_err());
    assert!(sibling.is_current());
    assert!(other.is_current());
    assert!(Arc::ptr_eq(
        &sibling,
        &cache
            .read_component_file(&sibling_prefix_path, None)
            .unwrap()
    ));
    assert!(Arc::ptr_eq(
        &other,
        &cache.read_model_file(&other_path).unwrap()
    ));
}
