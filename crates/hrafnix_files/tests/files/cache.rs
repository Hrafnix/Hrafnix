//! Tests for shared file snapshots, explicit validation, and invalidation.

use super::common::{self, TestDirectory};
use camino::{Utf8Component, Utf8Path, Utf8PathBuf};
use hrafnix_domain::project::{PackageVersion, ProjectPackage};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::cache::{CachedFile, FileCache};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::model::ModelFile;
use hrafnix_files::data::project::ProjectFile;
use hrafnix_files::formats::{component, model, project};
use hrafnix_keys::{ProjectKey, project_key};
use hrafnix_message::message::MessageLevel;
use hrafnix_shareable_string::SharedStringStore;
use serde_json::{Value, json};
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Barrier};
use std::thread;

/// Copies a minimal model or component into the given subdirectory of the test directory.
fn copy_fixture(directory: &TestDirectory, subdir: &str, name: &str) -> Utf8PathBuf {
    let dir = directory.create_subdir(subdir);
    let path = dir.join(name);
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
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let model_name = Utf8Path::new("model.hxm");
    let component_name = Utf8Path::new("component.hxc");
    for root in [
        "",
        "Cargo.toml",
        "./project",
        "../project",
        "missing/./project",
        "missing//project/",
    ] {
        let root = Utf8Path::new(root);
        let errors = [
            project::read_project_file(root).unwrap_err(),
            model::read_model_file(root, model_name).unwrap_err(),
            component::read_component_file(root, component_name, None).unwrap_err(),
            cache.read_project_file(root).unwrap_err(),
            cache.read_model_file(root, model_name).unwrap_err(),
            cache
                .read_component_file(root, component_name, None)
                .unwrap_err(),
            shared.read_project_file(root).unwrap_err(),
            shared.read_model_file(root, model_name).unwrap_err(),
            shared
                .read_component_file(
                    root,
                    component_name,
                    Some(&package("@example/components", 3)),
                )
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
                root.as_str()
            );
            assert!(error.extra_detail().is_none());
        }
    }

    let directory = TestDirectory::new();
    for invalid_name in ["", ".", "../escape.hxc", "/abs.hxc"] {
        let invalid_name = Utf8Path::new(invalid_name);
        let errors = [
            (
                model::read_model_file(&directory.path, invalid_name).unwrap_err(),
                "hxm",
            ),
            (
                component::read_component_file(&directory.path, invalid_name, None).unwrap_err(),
                "hxc",
            ),
            (
                cache
                    .read_model_file(&directory.path, invalid_name)
                    .unwrap_err(),
                "hxm",
            ),
            (
                cache
                    .read_component_file(&directory.path, invalid_name, None)
                    .unwrap_err(),
                "hxc",
            ),
        ];
        for (error, extension) in errors {
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_invalid_file_name"
            );
            assert_eq!(
                error.translate_data().message_params()["path"].as_str(),
                invalid_name.as_str()
            );
            assert_eq!(
                error.translate_data().message_params()["extension"].as_str(),
                extension
            );
            assert!(error.extra_detail().is_none());
        }
    }
}

#[test]
fn component_reads_and_writes_require_direct_file_names() {
    let directory = TestDirectory::new();
    let path = copy_fixture(&directory, "components", "minimal.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let file_name = Utf8Path::new("minimal.hxc");
    let cached = cache
        .read_component_file(&directory.path, file_name, None)
        .unwrap();
    let provenance = package("@example/components", 1);
    let invalid_names = [
        "",
        ".",
        "..",
        "/minimal.hxc",
        "../minimal.hxc",
        "./minimal.hxc",
        "sub/minimal.hxc",
        "sub/../minimal.hxc",
        "components/minimal.hxc",
        "minimal.hxc/",
        "minimal.hxc/.",
        "fifo/minimal.hxc",
        r"sub\minimal.hxc",
        r".\minimal.hxc",
        r"C:\minimal.hxc",
        "C:minimal.hxc",
        "Minimal.hxc",
        "my-component.hxc",
        "minimal.hxm",
        "minimal.HXC",
        "minimal",
        "con.hxc",
    ];
    for name in invalid_names {
        let name = Utf8Path::new(name);
        let errors = [
            component::read_component_file(&directory.path, name, None).unwrap_err(),
            component::read_component_file(&directory.path, name, Some(&provenance)).unwrap_err(),
            cache
                .read_component_file(&directory.path, name, None)
                .unwrap_err(),
            shared
                .read_component_file(&directory.path, name, Some(&provenance))
                .unwrap_err(),
            component::write_component_file(&cached.file().clone(), &directory.path, name)
                .unwrap_err()
                .into_iter()
                .next()
                .unwrap(),
            shared
                .write_component_file(cached.file().clone(), &directory.path, name)
                .unwrap_err()
                .into_iter()
                .next()
                .unwrap(),
        ];
        for error in errors {
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_invalid_file_name"
            );
            assert_eq!(
                error.translate_data().message_params()["path"].as_str(),
                name.as_str()
            );
            assert_eq!(
                error.translate_data().message_params()["extension"].as_str(),
                "hxc"
            );
            assert!(error.extra_detail().is_none());
        }
        assert!(cached.is_current());
        assert!(Arc::ptr_eq(
            &cached,
            &shared
                .read_component_file(&directory.path, file_name, None)
                .unwrap()
        ));
    }
    assert_eq!(
        common::entries_in(&directory.path.join("components")),
        ["minimal.hxc"]
    );
    assert!(path.is_file());
}

#[test]
fn component_cache_cannot_alias_between_roots() {
    let directory = TestDirectory::new();
    let nested_root = directory.create_subdir("components");
    fs::create_dir(nested_root.join("components")).unwrap();
    fs::copy(
        Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/minimal.hxc"),
        nested_root.join("components/minimal.hxc"),
    )
    .unwrap();
    let cache = FileCache::new(SharedStringStore::new());
    let file_name = Utf8Path::new("minimal.hxc");
    let cached = cache
        .read_component_file(&nested_root, file_name, None)
        .unwrap();
    let invalid_name = Utf8Path::new("components/minimal.hxc");
    let error = cache
        .read_component_file(&directory.path, invalid_name, None)
        .unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_invalid_file_name"
    );
    assert!(cached.is_current());
    assert_eq!(
        cached.file(),
        &component::read_component_file(&nested_root, file_name, None).unwrap()
    );
    assert_eq!(
        cached.file().source(),
        &ComponentSource::File {
            path: "minimal.hxc".into()
        }
    );
}

#[test]
fn model_reads_and_writes_require_direct_file_names() {
    let directory = TestDirectory::new();
    let source = copy_fixture(&directory, "models", "minimal.hxm");
    let nested = directory.create_subdir("models/sub");
    fs::copy(&source, nested.join("minimal.hxm")).unwrap();
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let file_name = Utf8Path::new("minimal.hxm");
    let cached = cache.read_model_file(&directory.path, file_name).unwrap();
    let invalid_names = [
        "",
        ".",
        "..",
        "/minimal.hxm",
        "../minimal.hxm",
        "./minimal.hxm",
        "sub/minimal.hxm",
        "sub/../minimal.hxm",
        "models/minimal.hxm",
        "minimal.hxm/",
        "minimal.hxm/.",
        "fifo/minimal.hxm",
        r"sub\minimal.hxm",
        r".\minimal.hxm",
        r"C:\minimal.hxm",
        "C:minimal.hxm",
        "Minimal.hxm",
        "my-model.hxm",
        "minimal.hxc",
        "minimal.HXM",
        "minimal",
        "con.hxm",
    ];
    for name in invalid_names {
        let name = Utf8Path::new(name);
        let errors = [
            model::read_model_file(&directory.path, name).unwrap_err(),
            shared.read_model_file(&directory.path, name).unwrap_err(),
            model::write_model_file(&cached.file().clone(), &directory.path, name)
                .unwrap_err()
                .into_iter()
                .next()
                .unwrap(),
            shared
                .write_model_file(cached.file().clone(), &directory.path, name)
                .unwrap_err()
                .into_iter()
                .next()
                .unwrap(),
        ];
        for error in errors {
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_invalid_file_name"
            );
            assert_eq!(
                error.translate_data().message_params()["path"].as_str(),
                name.as_str()
            );
            assert_eq!(
                error.translate_data().message_params()["extension"].as_str(),
                "hxm"
            );
            assert!(error.extra_detail().is_none());
        }
        assert!(cached.is_current());
        assert!(Arc::ptr_eq(
            &cached,
            &shared.read_model_file(&directory.path, file_name).unwrap()
        ));
    }
    assert_eq!(
        cached.file(),
        &model::read_model_file(&directory.path, file_name).unwrap()
    );
    assert_eq!(
        common::entries_in(&directory.path.join("models")),
        ["minimal.hxm", "sub"]
    );
    assert!(source.is_file());
}

#[test]
fn cache_hits_share_snapshots_without_accessing_disk() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let model_path = copy_fixture(&directory, "models", "minimal.hxm");
    let component_path = copy_fixture(&directory, "components", "minimal.hxc");
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();

    let project = cache.read_project_file(root).unwrap();
    let model = cache.read_model_file(root, model_name).unwrap();
    let component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    assert_eq!(project.file(), &project::read_project_file(root).unwrap());
    assert_eq!(
        model.file(),
        &model::read_model_file(root, model_name).unwrap()
    );
    assert_eq!(
        component.file(),
        &component::read_component_file(root, component_name, None).unwrap()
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
        &shared.read_project_file(root).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &model,
        &shared.read_model_file(root, model_name).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &component,
        &shared
            .read_component_file(root, component_name, None)
            .unwrap()
    ));
}

#[test]
fn changes_remain_cached_until_path_invalidation() {
    let directory = TestDirectory::new();
    let root = directory.create_subdir("first");
    let other_root = directory.create_subdir("second");
    let path = root.join("hrafnix.toml");
    let other_path = other_root.join("hrafnix.toml");
    write_project(&path, "1.2.3");
    write_project(&other_path, "1.2.3");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let original = cache.read_project_file(&root).unwrap();
    let original_clone = Arc::clone(&original);
    let other = cache.read_project_file(&other_root).unwrap();

    write_project(&path, "1.2.4");
    assert!(original.is_current());
    assert!(Arc::ptr_eq(
        &original,
        &cache.read_project_file(&root).unwrap()
    ));
    shared.invalidate_project(&root);
    assert!(!original.is_current());
    assert!(!original_clone.is_current());
    assert!(other.is_current());
    let updated = cache.read_project_file(&root).unwrap();
    assert!(!Arc::ptr_eq(&original, &updated));
    assert!(updated.is_current());
    assert!(!original.is_current());
    assert_eq!(original.file().package().version().patch(), 3);
    assert_eq!(updated.file().package().version().patch(), 4);
    assert!(Arc::ptr_eq(
        &other,
        &shared.read_project_file(&other_root).unwrap()
    ));
    shared.invalidate_project(&directory.path.join("not-cached"));
    assert!(other.is_current());
    assert!(updated.is_current());
    shared.invalidate_project(&root);
    assert!(!updated.is_current());
    let reloaded = cache.read_project_file(&root).unwrap();
    assert!(!Arc::ptr_eq(&updated, &reloaded));
    assert!(reloaded.is_current());
    assert!(!original.is_current());
    assert!(!updated.is_current());
}

#[test]
fn equivalent_path_spellings_share_entries_without_rewriting_read_paths() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    copy_fixture(&directory, "models", "minimal.hxm");
    copy_fixture(&directory, "components", "minimal.hxc");
    write_project(&root.join("hrafnix.toml"), "1.2.3");
    let root_string = root.as_str();
    let root_aliases = [
        Utf8PathBuf::from(format!("{root_string}/.")),
        Utf8PathBuf::from(format!("{root_string}//")),
        Utf8PathBuf::from(format!("{root_string}/")),
    ];
    let cache = FileCache::new(SharedStringStore::new());
    let project = cache.read_project_file(root).unwrap();
    let model = cache
        .read_model_file(root, Utf8Path::new("minimal.hxm"))
        .unwrap();
    let component = cache
        .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
        .unwrap();
    let ComponentSource::File { path } = component.file().source() else {
        panic!("Expected a local component source");
    };
    assert_eq!(path.as_str(), "minimal.hxc");
    assert!(Arc::ptr_eq(
        &component,
        &cache
            .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
            .unwrap()
    ));

    for alias in &root_aliases {
        assert!(Arc::ptr_eq(
            &project,
            &cache.read_project_file(alias).unwrap()
        ));
        assert!(Arc::ptr_eq(
            &model,
            &cache
                .read_model_file(alias, Utf8Path::new("minimal.hxm"))
                .unwrap()
        ));
        assert!(Arc::ptr_eq(
            &component,
            &cache
                .read_component_file(alias, Utf8Path::new("minimal.hxc"), None)
                .unwrap()
        ));
    }

    cache.invalidate_project(&root_aliases[0]);
    cache.invalidate_model(&root_aliases[1], Utf8Path::new("minimal.hxm"));
    cache.invalidate_component(&root_aliases[2], Utf8Path::new("minimal.hxc"));
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
}

#[test]
fn parent_segments_do_not_alias_cached_files() {
    let directory = TestDirectory::new();
    copy_fixture(&directory, "models", "minimal.hxm");
    copy_fixture(&directory, "components", "minimal.hxc");
    write_project(&directory.path.join("hrafnix.toml"), "1.2.3");
    let directory_path = &directory.path;
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let project = cache.read_project_file(directory_path).unwrap();
    let model = cache.read_model_file(directory_path, model_name).unwrap();
    let component = cache
        .read_component_file(directory_path, component_name, None)
        .unwrap();
    let separator = std::path::MAIN_SEPARATOR;

    // On Unix, traversing through a nonexistent directory before `..` fails with ENOENT.
    // On Windows, Win32 lexically collapses non-verbatim `missing\..` before hitting disk.
    #[cfg(unix)]
    {
        let missing_root =
            Utf8PathBuf::from(format!("{directory_path}{separator}missing{separator}.."));

        assert_eq!(
            cache.read_project_file(&missing_root).unwrap_err(),
            project::read_project_file(&missing_root).unwrap_err()
        );
        assert_eq!(
            cache
                .read_model_file(&missing_root, model_name)
                .unwrap_err(),
            model::read_model_file(&missing_root, model_name).unwrap_err()
        );
        assert_eq!(
            cache
                .read_component_file(&missing_root, component_name, None)
                .unwrap_err(),
            component::read_component_file(&missing_root, component_name, None).unwrap_err()
        );

        cache.invalidate_project(&missing_root);
        cache.invalidate_model(&missing_root, model_name);
        cache.invalidate_component(&missing_root, component_name);
        assert!(project.is_current());
        assert!(model.is_current());
        assert!(component.is_current());
    }

    fs::create_dir(directory_path.join("existing")).unwrap();
    let existing_root =
        Utf8PathBuf::from(format!("{directory_path}{separator}existing{separator}.."));

    let distinct_project = cache.read_project_file(&existing_root).unwrap();
    let distinct_model = cache.read_model_file(&existing_root, model_name).unwrap();
    let distinct_component = cache
        .read_component_file(&existing_root, component_name, None)
        .unwrap();
    assert!(!Arc::ptr_eq(&project, &distinct_project));
    assert!(!Arc::ptr_eq(&model, &distinct_model));
    assert!(!Arc::ptr_eq(&component, &distinct_component));
    assert_eq!(project.file(), distinct_project.file());
    assert_eq!(model.file(), distinct_model.file());
    assert_eq!(component.file(), distinct_component.file());
    assert!(distinct_project.is_current());
    assert!(distinct_model.is_current());
    assert!(distinct_component.is_current());

    cache.invalidate_project(&existing_root);
    cache.invalidate_model(&existing_root, model_name);
    cache.invalidate_component(&existing_root, component_name);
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
    let root = &directory.path;
    let path = copy_fixture(&directory, "components", "minimal.hxc");
    let file_name = Utf8Path::new("minimal.hxc");
    let source_path = Utf8PathBuf::from("minimal.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let local = cache.read_component_file(root, file_name, None).unwrap();
    assert_eq!(
        local.file().source(),
        &ComponentSource::File {
            path: source_path.clone()
        }
    );
    assert!(local.is_current());

    let mut previous = local;
    let packages = [
        package("@example/components", 3),
        package("@example/components", 4),
        package("@another/components", 3),
    ];
    for package in &packages {
        let external = cache
            .read_component_file(root, file_name, Some(package))
            .unwrap();
        assert_eq!(
            external.file().source(),
            &ComponentSource::ExternalFile {
                path: source_path.clone(),
                package: package.clone(),
            }
        );
        assert!(Arc::ptr_eq(
            &external,
            &cache
                .read_component_file(root, file_name, Some(package))
                .unwrap()
        ));
        assert!(external.is_current());
        assert!(!previous.is_current());
        assert_ne!(previous.file().file_hash(), external.file().file_hash());
        assert_eq!(
            previous.file().interface_hash(),
            external.file().interface_hash(),
            "provenance is excluded from the shared interface hash"
        );
        previous = external;
    }

    let last_package = &packages[2];
    fs::remove_file(&path).unwrap();
    assert!(Arc::ptr_eq(
        &previous,
        &cache
            .read_component_file(root, file_name, Some(last_package))
            .unwrap()
    ));
    assert!(cache.read_component_file(root, file_name, None).is_err());
    assert!(previous.is_current());

    shared.invalidate_component(root, file_name);
    assert!(!previous.is_current());
    assert!(
        cache
            .read_component_file(root, file_name, Some(last_package))
            .is_err()
    );
}

#[test]
fn component_path_invalidation_preserves_other_paths() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let path = copy_fixture(&directory, "components", "minimal.hxc");
    let other_path = directory.path.join("components/other.hxc");
    fs::copy(&path, &other_path).unwrap();
    let file_name = Utf8Path::new("minimal.hxc");
    let other_name = Utf8Path::new("other.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let provenance = package("@example/components", 3);
    let original = cache
        .read_component_file(root, file_name, Some(&provenance))
        .unwrap();
    let other = cache
        .read_component_file(root, other_name, Some(&provenance))
        .unwrap();
    fs::remove_file(&other_path).unwrap();

    shared.invalidate_component(root, file_name);
    assert!(!original.is_current());
    assert!(other.is_current());
    assert!(Arc::ptr_eq(
        &other,
        &shared
            .read_component_file(root, other_name, Some(&provenance))
            .unwrap()
    ));
    let reloaded = cache
        .read_component_file(root, file_name, Some(&provenance))
        .unwrap();
    assert!(!Arc::ptr_eq(&original, &reloaded));
    assert!(reloaded.is_current());
    assert!(!original.is_current());
    assert_eq!(original.file(), reloaded.file());
    assert!(Arc::ptr_eq(
        &reloaded,
        &shared
            .read_component_file(root, file_name, Some(&provenance))
            .unwrap()
    ));
}

#[test]
fn invalidation_removes_project_model_and_component_paths() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    let model_name = Utf8Path::new("model.hxm");
    let component_name = Utf8Path::new("component.hxc");
    let model_path = directory.create_subdir("models").join(model_name);
    let component_path = directory.create_subdir("components").join(component_name);
    let cache = FileCache::new(SharedStringStore::new());
    write_project(&project_path, "1.2.3");
    let project = cache.read_project_file(root).unwrap();
    fs::write(
        &model_path,
        format!(
            "{{\"file-version\":\"1\",\"model\":{}}}",
            common::contents("model")
        ),
    )
    .unwrap();
    let model = cache.read_model_file(root, model_name).unwrap();
    fs::write(
        &component_path,
        format!(
            "{{\"file-version\":\"1\",\"component\":{}}}",
            common::contents("component")
        ),
    )
    .unwrap();
    let component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    fs::remove_file(&project_path).unwrap();
    fs::remove_file(&model_path).unwrap();
    fs::remove_file(&component_path).unwrap();
    cache.invalidate_project(root);
    cache.invalidate_model(root, model_name);
    cache.invalidate_component(root, component_name);
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert_eq!(project.file().package().version().patch(), 3);
    assert!(model.file().validate().is_ok());
    assert!(component.file().validate().is_ok());
    assert!(cache.read_project_file(root).is_err());
    assert!(cache.read_model_file(root, model_name).is_err());
    assert!(
        cache
            .read_component_file(root, component_name, None)
            .is_err()
    );
}

#[test]
fn clear_removes_all_formats_and_paths_from_shared_handles() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    copy_fixture(&directory, "models", "minimal.hxm");
    let component_path = copy_fixture(&directory, "components", "minimal.hxc");
    let external_component_path = root.join("components/external.hxc");
    fs::copy(&component_path, &external_component_path).unwrap();
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");
    let external_name = Utf8Path::new("external.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let project = cache.read_project_file(root).unwrap();
    let model = cache.read_model_file(root, model_name).unwrap();
    let component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    let provenance = package("@example/components", 3);
    let external = cache
        .read_component_file(root, external_name, Some(&provenance))
        .unwrap();

    shared.clear();
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert!(!external.is_current());
    let new_project = cache.read_project_file(root).unwrap();
    let new_model = cache.read_model_file(root, model_name).unwrap();
    let new_component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    let new_external = cache
        .read_component_file(root, external_name, Some(&provenance))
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
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    copy_fixture(&directory, "models", "minimal.hxm");
    let component_path = copy_fixture(&directory, "components", "minimal.hxc");
    let external_component_path = root.join("components/external.hxc");
    fs::copy(&component_path, &external_component_path).unwrap();
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");
    let external_name = Utf8Path::new("external.hxc");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let project = cache.read_project_file(root).unwrap();
    let model = cache.read_model_file(root, model_name).unwrap();
    let component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    let provenance = package("@example/components", 3);
    let external = cache
        .read_component_file(root, external_name, Some(&provenance))
        .unwrap();

    shared.drain();
    assert!(!project.is_current());
    assert!(!model.is_current());
    assert!(!component.is_current());
    assert!(!external.is_current());
    let new_project = cache.read_project_file(root).unwrap();
    let new_model = cache.read_model_file(root, model_name).unwrap();
    let new_component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    let new_external = cache
        .read_component_file(root, external_name, Some(&provenance))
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
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    let model_name = Utf8Path::new("repaired.hxm");
    let component_name = Utf8Path::new("repaired.hxc");
    let model_path = directory.create_subdir("models").join(model_name);
    let component_path = directory.create_subdir("components").join(component_name);
    let cache = FileCache::new(SharedStringStore::new());
    assert!(cache.read_project_file(root).is_err());
    assert!(cache.read_model_file(root, model_name).is_err());
    assert!(
        cache
            .read_component_file(root, component_name, None)
            .is_err()
    );

    fs::write(&project_path, "invalid file content").unwrap();
    fs::write(&model_path, "invalid file content").unwrap();
    fs::write(&component_path, "invalid file content").unwrap();
    assert_eq!(
        cache.read_project_file(root).unwrap_err(),
        project::read_project_file(root).unwrap_err()
    );
    assert_eq!(
        cache.read_model_file(root, model_name).unwrap_err(),
        model::read_model_file(root, model_name).unwrap_err()
    );
    assert_eq!(
        cache
            .read_component_file(root, component_name, None)
            .unwrap_err(),
        component::read_component_file(root, component_name, None).unwrap_err()
    );

    write_project(&project_path, "1.2.3");
    cache.read_project_file(root).unwrap();
    fs::write(
        &model_path,
        format!(
            "{{\"file-version\":\"1\",\"model\":{}}}",
            common::contents("model")
        ),
    )
    .unwrap();
    cache.read_model_file(root, model_name).unwrap();
    fs::write(
        &component_path,
        format!(
            "{{\"file-version\":\"1\",\"component\":{}}}",
            common::contents("component")
        ),
    )
    .unwrap();
    cache
        .read_component_file(root, component_name, None)
        .unwrap();
}

#[test]
fn invalid_snapshots_are_cached_for_explicit_validation() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let cache = FileCache::new(SharedStringStore::new());
    for kind in ["model", "component"] {
        let file_name_string = format!("invalid_{kind}.{}", common::format_extension(kind));
        let file_name = Utf8Path::new(&file_name_string);
        let path = directory
            .create_subdir(common::format_subdir(kind))
            .join(file_name);
        let mut contents: Value = serde_json::from_str(&common::contents(kind)).unwrap();
        contents["connections"] = json!([{
            "from_component": "missing", "from_port": "output",
            "to_component": "missing", "to_port": "input",
            "line": {"midpoints": [{"x": -10, "y": -10}, {"x": -20, "y": -20}, {"x": -10, "y": -10}]}
        }]);
        fs::write(
            &path,
            format!("{{\"file-version\":\"1\",\"{kind}\":{contents}}}"),
        )
        .unwrap();

        let diagnostics = if kind == "model" {
            cache
                .read_model_file(root, file_name)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        } else {
            cache
                .read_component_file(root, file_name, None)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        };
        let expected = if kind == "model" {
            model::read_model_file(root, file_name)
                .unwrap()
                .validate()
                .unwrap_err()
        } else {
            component::read_component_file(root, file_name, None)
                .unwrap()
                .validate()
                .unwrap_err()
        };
        assert_eq!(diagnostics, expected);
        assert!(!diagnostics.is_empty());
        assert!(
            diagnostics
                .iter()
                .all(|error| error.level() == MessageLevel::Error)
        );
        let mut diagnostic = diagnostics.into_iter().next().unwrap();
        diagnostic.override_occurrence_count(99);
        fs::remove_file(&path).unwrap();
        let cached = if kind == "model" {
            cache
                .read_model_file(root, file_name)
                .unwrap()
                .file()
                .validate()
                .unwrap_err()
        } else {
            cache
                .read_component_file(root, file_name, None)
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
    let root = &directory.path;
    write_project(&root.join("hrafnix.toml"), "1.2.3");
    copy_fixture(&directory, "models", "minimal.hxm");
    copy_fixture(&directory, "components", "minimal.hxc");
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");
    let cache = FileCache::new(SharedStringStore::new());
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
                let provenance = &provenance;
                scope.spawn(move || {
                    barrier.wait();
                    let project = cache.read_project_file(root).unwrap();
                    barrier.wait();
                    let model = cache.read_model_file(root, model_name).unwrap();
                    barrier.wait();
                    let component = cache
                        .read_component_file(root, component_name, Some(provenance))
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
    let root = &directory.path;
    let path = root.join("hrafnix.toml");
    write_project(&path, "1.2.3");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let snapshot = cache.read_project_file(root).unwrap();
    let barrier = Barrier::new(2);

    thread::scope(|scope| {
        scope.spawn(|| {
            let handle = shared.read_project_file(root).unwrap();
            assert!(Arc::ptr_eq(&snapshot, &handle));
            assert!(handle.is_current());
            barrier.wait();
            barrier.wait();
            assert!(!handle.is_current());
            assert_eq!(handle.file().package().version().patch(), 3);
        });
        barrier.wait();
        cache.invalidate_project(root);
        barrier.wait();
    });
    assert!(!snapshot.is_current());
}

#[test]
fn invalidation_does_not_affect_independent_caches() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let path = root.join("hrafnix.toml");
    write_project(&path, "1.2.3");
    let cache = FileCache::new(SharedStringStore::new());
    let other_cache = FileCache::new(SharedStringStore::new());
    let snapshot = cache.read_project_file(root).unwrap();
    let other_snapshot = other_cache.read_project_file(root).unwrap();

    cache.invalidate_project(root);
    assert!(!snapshot.is_current());
    assert!(other_snapshot.is_current());
    cache.clear();
    assert!(other_snapshot.is_current());
    assert!(Arc::ptr_eq(
        &other_snapshot,
        &other_cache.read_project_file(root).unwrap()
    ));
}

/// Seeds `root` with a manifest, a model, and local and external components.
fn seed_root(root: &Utf8Path, version: &str) {
    let fixture_dir = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    fs::create_dir_all(root.join("models")).unwrap();
    fs::create_dir_all(root.join("components")).unwrap();
    write_project(&root.join("hrafnix.toml"), version);
    fs::copy(
        fixture_dir.join("minimal.hxm"),
        root.join("models/minimal.hxm"),
    )
    .unwrap();
    for name in ["minimal.hxc", "external.hxc"] {
        fs::copy(
            fixture_dir.join("minimal.hxc"),
            root.join("components").join(name),
        )
        .unwrap();
    }
}

/// Cached handles for every file seeded by [`seed_root`].
struct RootSnapshots {
    project: Arc<CachedFile<ProjectFile>>,
    model: Arc<CachedFile<ModelFile>>,
    local: Arc<CachedFile<ComponentFile>>,
    external: Arc<CachedFile<ComponentFile>>,
}

impl RootSnapshots {
    /// Reads every file seeded by [`seed_root`] through `cache`.
    fn read(cache: &FileCache, root: &Utf8Path, provenance: &ProjectPackage) -> Self {
        Self {
            project: cache.read_project_file(root).unwrap(),
            model: cache
                .read_model_file(root, Utf8Path::new("minimal.hxm"))
                .unwrap(),
            local: cache
                .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
                .unwrap(),
            external: cache
                .read_component_file(root, Utf8Path::new("external.hxc"), Some(provenance))
                .unwrap(),
        }
    }

    /// Returns whether each handle is current: project, model, local, and external component.
    fn current(&self) -> [bool; 4] {
        [
            self.project.is_current(),
            self.model.is_current(),
            self.local.is_current(),
            self.external.is_current(),
        ]
    }

    /// Asserts that current handles are still returned by `cache` as cache hits.
    fn assert_current_hits(&self, cache: &FileCache, root: &Utf8Path, provenance: &ProjectPackage) {
        if self.project.is_current() {
            assert!(Arc::ptr_eq(
                &self.project,
                &cache.read_project_file(root).unwrap()
            ));
        }
        if self.model.is_current() {
            assert!(Arc::ptr_eq(
                &self.model,
                &cache
                    .read_model_file(root, Utf8Path::new("minimal.hxm"))
                    .unwrap()
            ));
        }
        if self.local.is_current() {
            assert!(Arc::ptr_eq(
                &self.local,
                &cache
                    .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
                    .unwrap()
            ));
        }
        if self.external.is_current() {
            assert!(Arc::ptr_eq(
                &self.external,
                &cache
                    .read_component_file(root, Utf8Path::new("external.hxc"), Some(provenance))
                    .unwrap()
            ));
        }
    }
}

#[test]
fn root_invalidation_is_scoped_to_one_root_and_format() {
    type Invalidate = fn(&FileCache, &Utf8Path);
    let cases: [(Invalidate, [bool; 4]); 3] = [
        (FileCache::invalidate_root, [false, false, false, false]),
        (FileCache::invalidate_models, [true, false, true, true]),
        (FileCache::invalidate_components, [true, true, false, false]),
    ];
    let provenance = package("@example/components", 1);
    for (invalidate, expected) in cases {
        let directory = TestDirectory::new();
        let target = directory.path.join("pkg");
        // `pkg-other` shares a string prefix and `pkg/nested` is a nested root.
        let sibling = directory.path.join("pkg-other");
        let nested = target.join("nested");
        seed_root(&target, "1.0.0");
        seed_root(&sibling, "2.0.0");
        seed_root(&nested, "3.0.0");

        let cache = FileCache::new(SharedStringStore::new());
        let shared = cache.clone();
        let target_snapshots = RootSnapshots::read(&cache, &target, &provenance);
        let sibling_snapshots = RootSnapshots::read(&cache, &sibling, &provenance);
        let nested_snapshots = RootSnapshots::read(&cache, &nested, &provenance);

        invalidate(&shared, &target);

        assert_eq!(target_snapshots.current(), expected);
        assert_eq!(sibling_snapshots.current(), [true; 4]);
        assert_eq!(nested_snapshots.current(), [true; 4]);
        // Remove the disk files so that hits prove the remaining entries are still cached.
        fs::remove_dir_all(&target).unwrap();
        fs::remove_dir_all(&sibling).unwrap();
        target_snapshots.assert_current_hits(&cache, &target, &provenance);
        sibling_snapshots.assert_current_hits(&cache, &sibling, &provenance);
        nested_snapshots.assert_current_hits(&cache, &nested, &provenance);
        assert_eq!(cache.read_project_file(&target).is_ok(), expected[0]);
        assert_eq!(
            cache
                .read_model_file(&target, Utf8Path::new("minimal.hxm"))
                .is_ok(),
            expected[1]
        );
        assert_eq!(
            cache
                .read_component_file(&target, Utf8Path::new("minimal.hxc"), None)
                .is_ok(),
            expected[2]
        );
    }
}

#[test]
fn root_invalidation_rejects_non_absolute_roots() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    seed_root(root, "1.2.3");
    let provenance = package("@example/components", 1);
    let cache = FileCache::new(SharedStringStore::new());
    let snapshots = RootSnapshots::read(&cache, root, &provenance);
    let relative: Utf8PathBuf = root
        .components()
        .filter(|component| matches!(component, Utf8Component::Normal(_)))
        .collect();

    let methods: [fn(&FileCache, &Utf8Path); 3] = [
        FileCache::invalidate_root,
        FileCache::invalidate_models,
        FileCache::invalidate_components,
    ];
    for invalidate in methods {
        for root in [Utf8Path::new(""), Utf8Path::new("."), &relative] {
            let result = panic::catch_unwind(AssertUnwindSafe(|| invalidate(&cache, root)));
            // Debug builds surface caller bugs; release builds ignore the request.
            assert_eq!(result.is_err(), cfg!(debug_assertions), "{root}");
            assert_eq!(snapshots.current(), [true; 4]);
        }
    }
    snapshots.assert_current_hits(&cache, root, &provenance);
}

#[test]
fn write_through_caches_written_snapshots_and_invalidates_previous_handles() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    let model_path = copy_fixture(&directory, "models", "minimal.hxm");
    let component_path = copy_fixture(&directory, "components", "minimal.hxc");
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");

    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let original_project = cache.read_project_file(root).unwrap();
    let original_model = cache.read_model_file(root, model_name).unwrap();
    let original_component = cache
        .read_component_file(root, component_name, None)
        .unwrap();

    let updated_project_file = hrafnix_files::data::project::ProjectFile::new(
        package("example", 4),
        std::collections::BTreeMap::new(),
    );
    shared
        .write_project_file(updated_project_file, root)
        .unwrap();
    shared
        .write_model_file(original_model.file().clone(), root, model_name)
        .unwrap();
    shared
        .write_component_file(original_component.file().clone(), root, component_name)
        .unwrap();

    assert!(!original_project.is_current());
    assert!(!original_model.is_current());
    assert!(!original_component.is_current());
    let disk_project = project::read_project_file(root).unwrap();
    let disk_model = model::read_model_file(root, model_name).unwrap();
    let disk_component = component::read_component_file(root, component_name, None).unwrap();

    fs::remove_file(&project_path).unwrap();
    fs::remove_file(&model_path).unwrap();
    fs::remove_file(&component_path).unwrap();
    let cached_project = cache.read_project_file(root).unwrap();
    let cached_model = cache.read_model_file(root, model_name).unwrap();
    let cached_component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    assert!(cached_project.is_current());
    assert!(cached_model.is_current());
    assert!(cached_component.is_current());
    assert_eq!(cached_project.file(), &disk_project);
    assert_eq!(cached_model.file(), &disk_model);
    assert_eq!(cached_component.file(), &disk_component);
}

#[test]
fn project_replacements_cannot_alias_model_or_component_snapshots() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let model_path = copy_fixture(&directory, "models", "minimal.hxm");
    let component_path = copy_fixture(&directory, "components", "minimal.hxc");
    write_project(&root.join("hrafnix.toml"), "1.0.0");
    let model_root = root.join("models");
    let component_root = root.join("components");
    let file_name = Utf8Path::new("hrafnix.toml");
    fs::copy(&model_path, model_root.join(file_name)).unwrap();
    fs::copy(&component_path, component_root.join(file_name)).unwrap();
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let sibling_project = cache.read_project_file(root).unwrap();
    let sibling_model = cache
        .read_model_file(root, Utf8Path::new("minimal.hxm"))
        .unwrap();
    let sibling_component = cache
        .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
        .unwrap();
    let errors = [
        (cache.read_model_file(root, file_name).unwrap_err(), "hxm"),
        (
            cache
                .read_component_file(root, file_name, None)
                .unwrap_err(),
            "hxc",
        ),
    ];
    for (error, extension) in errors {
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_invalid_file_name"
        );
        assert_eq!(
            error.translate_data().message_params()["path"].as_str(),
            file_name.as_str()
        );
        assert_eq!(
            error.translate_data().message_params()["extension"].as_str(),
            extension
        );
    }
    let replacement = hrafnix_files::data::project::ProjectFile::new(
        package("example", 4),
        std::collections::BTreeMap::new(),
    );

    for project_root in [&model_root, &component_root] {
        shared
            .write_project_file(replacement.clone(), project_root)
            .unwrap();
    }
    assert!(sibling_project.is_current());
    assert!(sibling_model.is_current());
    assert!(sibling_component.is_current());

    fs::remove_file(model_root.join(file_name)).unwrap();
    fs::remove_file(component_root.join(file_name)).unwrap();
    for project_root in [&model_root, &component_root] {
        let cached = cache.read_project_file(project_root).unwrap();
        assert!(cached.is_current());
        assert_eq!(cached.file(), &replacement);
    }
}

#[test]
fn model_and_component_writes_cannot_alias_project_snapshots() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    copy_fixture(&directory, "models", "minimal.hxm");
    copy_fixture(&directory, "components", "minimal.hxc");
    let model_root = root.join("models");
    let component_root = root.join("components");
    let file_name = Utf8Path::new("hrafnix.toml");
    write_project(&model_root.join(file_name), "1.0.0");
    write_project(&component_root.join(file_name), "1.0.0");
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let model_project = cache.read_project_file(&model_root).unwrap();
    let component_project = cache.read_project_file(&component_root).unwrap();
    let source_model = cache
        .read_model_file(root, Utf8Path::new("minimal.hxm"))
        .unwrap();
    let source_component = cache
        .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
        .unwrap();

    let errors = [
        (
            shared
                .write_model_file(source_model.file().clone(), root, file_name)
                .unwrap_err()
                .into_iter()
                .next()
                .unwrap(),
            "hxm",
        ),
        (
            shared
                .write_component_file(source_component.file().clone(), root, file_name)
                .unwrap_err()
                .into_iter()
                .next()
                .unwrap(),
            "hxc",
        ),
    ];
    for (error, extension) in errors {
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_invalid_file_name"
        );
        assert_eq!(
            error.translate_data().message_params()["path"].as_str(),
            file_name.as_str()
        );
        assert_eq!(
            error.translate_data().message_params()["extension"].as_str(),
            extension
        );
    }
    assert!(source_model.is_current());
    assert!(source_component.is_current());
    for (project_root, cached) in [
        (&model_root, &model_project),
        (&component_root, &component_project),
    ] {
        assert!(cached.is_current());
        assert!(Arc::ptr_eq(
            cached,
            &cache.read_project_file(project_root).unwrap()
        ));
        assert_eq!(
            cached.file(),
            &project::read_project_file(project_root).unwrap()
        );
    }
}

#[test]
fn write_component_file_rejects_mismatched_sources_without_touching_disk_or_cache() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let source_path = copy_fixture(&directory, "components", "minimal.hxc");
    let file_name = Utf8Path::new("saved.hxc");
    let destination_path = root.join("components").join(file_name);
    fs::write(&destination_path, "original contents").unwrap();
    let cache = FileCache::new(SharedStringStore::new());
    let shared = cache.clone();
    let source = cache
        .read_component_file(root, Utf8Path::new("minimal.hxc"), None)
        .unwrap();
    fs::copy(&source_path, &destination_path).unwrap();
    let previous_destination = cache.read_component_file(root, file_name, None).unwrap();
    fs::write(&destination_path, "original contents").unwrap();

    let errors = shared
        .write_component_file(source.file().clone(), root, file_name)
        .unwrap_err();
    assert_eq!(
        errors,
        component::write_component_file(source.file(), root, file_name).unwrap_err()
    );
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();
    assert_eq!(error.level(), MessageLevel::Error);
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_component_source_mismatch"
    );
    let params = error.translate_data().message_params();
    assert_eq!(params["path"], destination_path.as_str());
    assert_eq!(params["expected"], "saved.hxc");

    assert_eq!(
        fs::read_to_string(&destination_path).unwrap(),
        "original contents"
    );
    assert_eq!(
        common::entries_in(&root.join("components")),
        ["minimal.hxc", "saved.hxc"]
    );
    assert!(source.is_current());
    assert!(previous_destination.is_current());
    assert!(Arc::ptr_eq(
        &previous_destination,
        &cache.read_component_file(root, file_name, None).unwrap()
    ));
}

#[test]
fn write_through_rejects_relative_roots_invalid_file_names_and_preserves_cache_on_failure() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    copy_fixture(&directory, "models", "minimal.hxm");
    copy_fixture(&directory, "components", "minimal.hxc");
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");

    let cache = FileCache::new(SharedStringStore::new());
    let project = cache.read_project_file(root).unwrap();
    let model = cache.read_model_file(root, model_name).unwrap();
    let component = cache
        .read_component_file(root, component_name, None)
        .unwrap();

    let relative_root = Utf8Path::new("relative-root");
    let project_error = cache
        .write_project_file(project.file().clone(), relative_root)
        .unwrap_err();
    let model_errors = cache
        .write_model_file(model.file().clone(), relative_root, model_name)
        .unwrap_err();
    let component_errors = cache
        .write_component_file(component.file().clone(), relative_root, component_name)
        .unwrap_err();
    for error in [
        project_error,
        model_errors.into_iter().next().unwrap(),
        component_errors.into_iter().next().unwrap(),
    ] {
        assert_eq!(error.level(), MessageLevel::Error);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_io_path_not_absolute"
        );
        assert_eq!(
            error.translate_data().message_params()["path"].as_str(),
            relative_root.as_str()
        );
    }

    for invalid_name in ["", ".", "../escape.hxc", "/abs.hxc"] {
        let invalid_name = Utf8Path::new(invalid_name);
        let model_error = cache
            .write_model_file(model.file().clone(), root, invalid_name)
            .unwrap_err()
            .into_iter()
            .next()
            .unwrap();
        let component_error = cache
            .write_component_file(component.file().clone(), root, invalid_name)
            .unwrap_err()
            .into_iter()
            .next()
            .unwrap();
        for (error, extension) in [(model_error, "hxm"), (component_error, "hxc")] {
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_invalid_file_name"
            );
            assert_eq!(
                error.translate_data().message_params()["path"].as_str(),
                invalid_name.as_str()
            );
            assert_eq!(
                error.translate_data().message_params()["extension"].as_str(),
                extension
            );
        }
    }

    // Invalid model/component snapshots fail validation and leave existing cached entries intact.
    let invalid_model_name = Utf8Path::new("invalid.hxm");
    let invalid_component_name = Utf8Path::new("invalid.hxc");
    let invalid_model_path = root.join("models").join(invalid_model_name);
    let invalid_component_path = root.join("components").join(invalid_component_name);
    for (kind, path) in [
        ("model", &invalid_model_path),
        ("component", &invalid_component_path),
    ] {
        let mut contents: Value = serde_json::from_str(&common::contents(kind)).unwrap();
        contents["connections"] = json!([{
            "from_component": "missing", "from_port": "output",
            "to_component": "missing", "to_port": "input",
            "line": {"midpoints": []}
        }]);
        fs::write(
            path,
            format!("{{\"file-version\":\"1\",\"{kind}\":{contents}}}"),
        )
        .unwrap();
    }
    let invalid_model = model::read_model_file(root, invalid_model_name).unwrap();
    let invalid_component =
        component::read_component_file(root, invalid_component_name, None).unwrap();

    assert!(
        cache
            .write_model_file(invalid_model, root, model_name)
            .is_err()
    );
    assert!(
        cache
            .write_component_file(invalid_component, root, component_name)
            .is_err()
    );
    assert!(model.is_current());
    assert!(component.is_current());
    assert!(Arc::ptr_eq(
        &model,
        &cache.read_model_file(root, model_name).unwrap()
    ));
    assert!(Arc::ptr_eq(
        &component,
        &cache
            .read_component_file(root, component_name, None)
            .unwrap()
    ));

    // Write I/O failure also leaves existing cached entries intact.
    fs::remove_file(&project_path).unwrap();
    fs::create_dir(&project_path).unwrap();
    assert!(
        cache
            .write_project_file(project.file().clone(), root)
            .is_err()
    );
    assert!(project.is_current());
    assert!(Arc::ptr_eq(
        &project,
        &cache.read_project_file(root).unwrap()
    ));
}

#[test]
fn cache_updates_launder_snapshots_into_shared_string_store() {
    let directory = TestDirectory::new();
    let root = &directory.path;
    let project_path = root.join("hrafnix.toml");
    write_project(&project_path, "1.2.3");
    copy_fixture(&directory, "models", "minimal.hxm");
    copy_fixture(&directory, "components", "minimal.hxc");
    let model_name = Utf8Path::new("minimal.hxm");
    let component_name = Utf8Path::new("minimal.hxc");

    let store = SharedStringStore::new();
    let cache = FileCache::new(store.clone());

    let project_handle = cache.read_project_file(root).unwrap();
    let model_handle = cache.read_model_file(root, model_name).unwrap();
    let component_handle = cache
        .read_component_file(root, component_name, None)
        .unwrap();

    assert!(
        project_handle
            .file()
            .package()
            .name()
            .as_shareable_string()
            .ptr_eq(&store.get("example"))
    );
    assert!(
        model_handle
            .file()
            .metadata()
            .display_name()
            .ptr_eq(&store.get(model_handle.file().metadata().display_name().as_str()))
    );
    assert!(
        component_handle
            .file()
            .metadata()
            .display_name()
            .ptr_eq(&store.get(component_handle.file().metadata().display_name().as_str()))
    );

    // Write-through updates also launder fresh uninterned snapshots into the cache's store.
    let updated_project = hrafnix_files::data::project::ProjectFile::new(
        ProjectPackage::new(
            project_key!("@scope/updated-project").into(),
            PackageVersion::from_parts(2, 0, 0),
        ),
        std::collections::BTreeMap::new(),
    );
    assert!(!store.contains("@scope/updated-project"));
    cache.write_project_file(updated_project, root).unwrap();
    let cached_project = cache.read_project_file(root).unwrap();
    assert!(
        cached_project
            .file()
            .package()
            .name()
            .as_shareable_string()
            .ptr_eq(&store.get("@scope/updated-project"))
    );

    let fresh_model = model::read_model_file(root, model_name).unwrap();
    cache
        .write_model_file(fresh_model, root, model_name)
        .unwrap();
    let cached_model = cache.read_model_file(root, model_name).unwrap();
    assert!(
        cached_model
            .file()
            .metadata()
            .display_name()
            .ptr_eq(&store.get(cached_model.file().metadata().display_name().as_str()))
    );

    let fresh_component = component::read_component_file(root, component_name, None).unwrap();
    cache
        .write_component_file(fresh_component, root, component_name)
        .unwrap();
    let cached_component = cache
        .read_component_file(root, component_name, None)
        .unwrap();
    assert!(
        cached_component
            .file()
            .metadata()
            .display_name()
            .ptr_eq(&store.get(cached_component.file().metadata().display_name().as_str()))
    );
}
