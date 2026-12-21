//! Tests for versioned project TOML manifests and public file APIs.

use super::common::{self, TestDirectory};
use hrafnix_domain::project::PackageVersion;
use hrafnix_files::data::project::{ProjectFile, ProjectPackage};
use hrafnix_files::formats::project::{
    initialize_project, project_file_exists, read_project_file, write_project_file,
};
use hrafnix_keys::ProjectKey;
use hrafnix_message::message::{MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use hrafnix_translation::generate_translation_map;
use std::{collections::BTreeMap, fs};

/// A minimal version 1 project manifest.
const MANIFEST: &str =
    "file-version = \"1\"\n\n[package]\nname = \"example\"\nversion = \"3.2.1\"\n";

#[test]
fn initialize_project_scaffolds_layout_and_rejects_existing_manifest() {
    let directory = TestDirectory::new();
    let root = directory.path.join("oscillator");
    let project = ProjectFile::new(
        ProjectPackage::new(
            ProjectKey::new("oscillator".into()).unwrap(),
            PackageVersion::new(),
        ),
        BTreeMap::new(),
    );

    assert_eq!(project_file_exists(&root), Ok(false));
    initialize_project(&project, &root).unwrap();
    assert_eq!(project_file_exists(&root), Ok(true));
    assert!(root.join("models").is_dir());
    assert!(root.join("components").is_dir());
    assert!(root.join("data").is_dir());
    assert_eq!(read_project_file(&root), Ok(project.clone()));

    let error = initialize_project(&project, &root).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_already_exists"
    );
}

#[test]
fn initialize_project_can_be_retried_after_layout_failure() {
    let directory = TestDirectory::new();
    let root = directory.path.join("blocked");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("data"), "not a directory").unwrap();
    let project = ProjectFile::new(
        ProjectPackage::new(
            ProjectKey::new("blocked".into()).unwrap(),
            PackageVersion::new(),
        ),
        BTreeMap::new(),
    );

    assert!(initialize_project(&project, &root).is_err());
    assert_eq!(project_file_exists(&root), Ok(false));

    fs::remove_file(root.join("data")).unwrap();
    initialize_project(&project, &root).unwrap();
    assert!(root.join("models").is_dir());
    assert!(root.join("components").is_dir());
    assert!(root.join("data").is_dir());
    assert_eq!(read_project_file(&root), Ok(project));
}

#[test]
fn concurrent_initialize_project_never_overwrites_winner() {
    let directory = TestDirectory::new();
    let root = directory.path.join("raced_project");
    let barrier = std::sync::Barrier::new(2);
    let alpha = ProjectFile::new(
        ProjectPackage::new(
            ProjectKey::new("alpha".into()).unwrap(),
            PackageVersion::new(),
        ),
        BTreeMap::new(),
    );
    let beta = ProjectFile::new(
        ProjectPackage::new(
            ProjectKey::new("beta".into()).unwrap(),
            PackageVersion::new(),
        ),
        BTreeMap::new(),
    );

    let (first, second) = std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            barrier.wait();
            initialize_project(&alpha, &root)
        });
        barrier.wait();
        let second = initialize_project(&beta, &root);
        let first = handle.join().unwrap();
        (first, second)
    });

    match (first, second) {
        (Ok(()), Err(error)) => {
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_io_already_exists"
            );
            assert_eq!(read_project_file(&root), Ok(alpha));
        }
        (Err(error), Ok(())) => {
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_io_already_exists"
            );
            assert_eq!(read_project_file(&root), Ok(beta));
        }
        (first, second) => panic!("expected exactly one winner, got ({first:?}, {second:?})"),
    }
    assert!(root.join("models").is_dir());
    assert!(root.join("components").is_dir());
    assert!(root.join("data").is_dir());
}

#[test]
fn validate_accepts_constructed_projects_without_changing_file_data() {
    for version in [
        PackageVersion::from_parts(0, 0, 0),
        PackageVersion::from_parts(u16::MAX, u16::MAX, u16::MAX),
    ] {
        for include_other in [false, true] {
            let name = ProjectKey::new("@scope/example".into()).unwrap();
            let mut dependencies = BTreeMap::from([(name.clone(), version)]);
            if include_other {
                dependencies.insert(ProjectKey::new("unresolved".into()).unwrap(), version);
            }
            let project =
                ProjectFile::new(ProjectPackage::new(name.clone(), version), dependencies);
            let original = project.clone();

            assert_eq!(project.validate(), Ok(()));
            assert_eq!(project, original);
            assert!(!project.dependencies().contains_key(&name));
            assert_eq!(project.dependencies().len(), usize::from(include_other));
        }
    }
}

#[test]
fn validate_accepts_loaded_projects_without_accessing_disk() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    fs::write(&path, MANIFEST).unwrap();
    let project = read_project_file(&directory.path).unwrap();
    let original = project.clone();
    fs::remove_file(&path).unwrap();

    assert_eq!(project.validate(), Ok(()));
    assert_eq!(project, original);
}

#[test]
fn reading_accepts_toml_layout_variants() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for contents in [
        MANIFEST.to_owned(),
        format!("\u{feff}{MANIFEST}"),
        MANIFEST.replace('\n', "\r\n"),
        "# Project\nfile-version = '1' # Schema\npackage = { name = 'example', version = '3.2.1' }\n".to_owned(),
        "package = { name = 'example', version = '3.2.1' }\nfile-version = '1'\n".to_owned(),
    ] {
        fs::write(&path, contents).unwrap();
        let project = read_project_file(&directory.path).unwrap();
        assert_eq!(project.package().name().as_str(), "example");
        assert_eq!(project.package().version(), PackageVersion::from_parts(3, 2, 1));
    }
}

#[test]
fn writing_emits_the_current_schema_and_round_trips_names() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let max_name = "a".repeat(64);
    let max_scoped_name = format!("@{max_name}/{max_name}");
    for name in [
        "a",
        "example",
        "p_project",
        "true",
        "false",
        "hello-world",
        "@ne-test-org/hello-world",
        "@a/b",
        max_name.as_str(),
        max_scoped_name.as_str(),
    ] {
        let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
        document["package"]["name"] = toml::Value::String(name.to_owned());
        fs::write(&path, toml::to_string(&document).unwrap()).unwrap();
        let mut project = read_project_file(&directory.path).unwrap();
        let package: &ProjectPackage = project.package();
        let key: &ProjectKey = package.name();
        assert_eq!(key.as_str(), name);
        let hash = key.current_blake3_hash();
        let original = project.clone();
        let store = SharedStringStore::new();
        let interned = store.get(name);
        project.launder(&store);
        assert_eq!(project, original);
        assert_eq!(project.package().name().current_blake3_hash(), hash);
        assert!(
            project
                .package()
                .name()
                .as_shareable_string()
                .ptr_eq(&interned)
        );
        write_project_file(&project, &directory.path).unwrap();

        let output = fs::read_to_string(&path).unwrap();
        assert!(output.starts_with("file-version = \"1\"\n"));
        assert!(output.contains("\n[package]\n"));
        let written: toml::Value = toml::from_str(&output).unwrap();
        assert_eq!(written, document);
        assert_eq!(read_project_file(&directory.path).unwrap(), original);
        assert_eq!(directory.entries(), ["hrafnix.toml"]);
    }
}

#[test]
fn omitted_and_empty_dependencies_are_equivalent() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    fs::write(&path, MANIFEST).unwrap();
    let original = read_project_file(&directory.path).unwrap();
    for contents in [
        MANIFEST.to_owned(),
        format!("{MANIFEST}\n[dependencies]\n"),
        format!("dependencies = {{}}\n{MANIFEST}"),
    ] {
        fs::write(&path, contents).unwrap();
        let project = read_project_file(&directory.path).unwrap();
        assert!(project.dependencies().is_empty());
        assert_eq!(project, original);
        write_project_file(&project, &directory.path).unwrap();
        let written: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, toml::from_str::<toml::Value>(MANIFEST).unwrap());
    }
}

#[test]
fn exact_dependencies_round_trip_and_launder_in_key_order() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for contents in [
        format!(
            "{MANIFEST}\n[dependencies]\nz-last = \"65535.65535.65535\"\n\"@ne-test-org/hello-world\" = \"3.2.1\"\na = \"0.0.0\"\n"
        ),
        format!(
            "dependencies = {{ z-last = '65535.65535.65535', '@ne-test-org/hello-world' = '3.2.1', a = '0.0.0' }}\n{MANIFEST}"
        ),
    ] {
        fs::write(&path, &contents).unwrap();
        let mut project = read_project_file(&directory.path).unwrap();
        assert_eq!(
            project
                .dependencies()
                .iter()
                .map(|(name, version)| (name.as_str(), *version))
                .collect::<Vec<_>>(),
            [
                (
                    "@ne-test-org/hello-world",
                    PackageVersion::from_parts(3, 2, 1)
                ),
                ("a", PackageVersion::from_parts(0, 0, 0)),
                (
                    "z-last",
                    PackageVersion::from_parts(u16::MAX, u16::MAX, u16::MAX)
                ),
            ]
        );
        let original = project.clone();
        let store = SharedStringStore::new();
        let interned = original
            .dependencies()
            .keys()
            .map(|name| store.get(name.as_str()))
            .collect::<Vec<_>>();
        project.launder(&store);
        assert_eq!(project, original);
        for ((name, original_name), interned) in project
            .dependencies()
            .keys()
            .zip(original.dependencies().keys())
            .zip(&interned)
        {
            assert!(name.as_shareable_string().ptr_eq(interned));
            assert_eq!(
                name.current_blake3_hash(),
                original_name.current_blake3_hash()
            );
        }
        write_project_file(&project, &directory.path).unwrap();
        let output = fs::read_to_string(&path).unwrap();
        assert!(output.contains("\n[dependencies]\n"));
        assert!(output.find("\"@ne-test-org/hello-world\"").unwrap() < output.find("a =").unwrap());
        assert!(output.find("a =").unwrap() < output.find("z-last =").unwrap());
        assert_eq!(
            toml::from_str::<toml::Value>(&output).unwrap(),
            toml::from_str::<toml::Value>(&contents).unwrap()
        );
        assert_eq!(read_project_file(&directory.path).unwrap(), original);
        assert_eq!(directory.entries(), ["hrafnix.toml"]);
    }
}

#[test]
fn dependency_names_use_project_key_validation() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let max_name = "a".repeat(64);
    let max_scoped_name = format!("@{max_name}/{max_name}");
    let too_long = "a".repeat(65);
    let long_scope = format!("@{too_long}/name");
    let long_name = format!("@scope/{too_long}");
    for name in [
        "true",
        "false",
        "hello-world",
        "@a/b",
        max_name.as_str(),
        max_scoped_name.as_str(),
        "",
        "Name",
        "1name",
        "-name",
        "with space",
        "with.dot",
        "con",
        "nul",
        "com1",
        "lpt9",
        "@con/name",
        "@scope/nul",
        "scope/name",
        "@scope/",
        "@/name",
        "@scope/name/extra",
        "@scope//name",
        too_long.as_str(),
        long_scope.as_str(),
        long_name.as_str(),
    ] {
        let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
        document.as_table_mut().unwrap().insert(
            "dependencies".to_owned(),
            toml::Value::Table(
                [(name.to_owned(), toml::Value::String("1.2.3".to_owned()))]
                    .into_iter()
                    .collect(),
            ),
        );
        fs::write(&path, toml::to_string(&document).unwrap()).unwrap();
        match ProjectKey::new(name.into()) {
            Ok(key) => {
                let project = read_project_file(&directory.path).unwrap();
                assert_eq!(
                    project.dependencies().get(&key),
                    Some(&PackageVersion::from_parts(1, 2, 3))
                );
                write_project_file(&project, &directory.path).unwrap();
                let written: toml::Value =
                    toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
                assert_eq!(written, document);
            }
            Err(expected) => {
                assert_eq!(
                    read_project_file(&directory.path).unwrap_err(),
                    expected,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn dependency_versions_require_exact_package_versions() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let translations = generate_translation_map(&SharedStringStore::new());
    for version in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "1..3",
        "+1.2.3",
        "-1.2.3",
        "01.2.3",
        "1.02.3",
        "1.2.03",
        "65536.2.3",
        "1.65536.3",
        "1.2.65536",
        "1.2.3-alpha",
        "1.2.3+build",
        " 1.2.3",
        "1.2.3 ",
        "*",
        "^1.2.3",
        "~1.2.3",
        ">=1.2.3",
        "1.2.*",
        ">=1.0.0, <2.0.0",
    ] {
        let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
        document.as_table_mut().unwrap().insert(
            "dependencies".to_owned(),
            toml::Value::Table(
                [(
                    "sensors".to_owned(),
                    toml::Value::String(version.to_owned()),
                )]
                .into_iter()
                .collect(),
            ),
        );
        fs::write(&path, toml::to_string(&document).unwrap()).unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        assert_eq!(error.category(), MessageCategory::Project);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_project_version_invalid_format",
            "{version}"
        );
        assert_eq!(error.translate_data().message_params()["version"], version);
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            let translated = error.translated_message(&translations, language).unwrap();
            assert!(!translated.as_str().contains("%{"), "{version}: {language}");
        }
    }
}

#[test]
fn reading_drops_self_dependencies() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for name in ["example", "@scope/example"] {
        for include_other in [false, true] {
            let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
            document["package"]["name"] = toml::Value::String(name.to_owned());
            let mut dependencies = toml::Table::from_iter([(
                name.to_owned(),
                toml::Value::String("0.1.0".to_owned()),
            )]);
            if include_other {
                dependencies.insert(
                    "sensors".to_owned(),
                    toml::Value::String("1.2.3".to_owned()),
                );
            }
            document
                .as_table_mut()
                .unwrap()
                .insert("dependencies".to_owned(), toml::Value::Table(dependencies));
            let contents = toml::to_string(&document).unwrap();
            fs::write(&path, &contents).unwrap();
            let project = read_project_file(&directory.path).unwrap();
            let expected_dependencies = if include_other {
                BTreeMap::from([(
                    ProjectKey::new("sensors".into()).unwrap(),
                    PackageVersion::from_parts(1, 2, 3),
                )])
            } else {
                BTreeMap::new()
            };
            assert_eq!(project.dependencies(), &expected_dependencies);
            assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        }
    }
}

#[test]
fn self_dependency_versions_are_validated_before_dropping() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for version in ["1.2", "01.2.3", "^1.2.3"] {
        fs::write(
            &path,
            format!("{MANIFEST}\n[dependencies]\nexample = '{version}'\n"),
        )
        .unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_project_version_invalid_format"
        );
        assert_eq!(error.translate_data().message_params()["version"], version);
    }
}

#[test]
fn constructing_and_writing_project_file_drops_self_dependencies() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for name in ["example", "@scope/example"] {
        for include_other in [false, true] {
            let expected_dependencies = if include_other {
                BTreeMap::from([(
                    ProjectKey::new("sensors".into()).unwrap(),
                    PackageVersion::from_parts(1, 2, 3),
                )])
            } else {
                BTreeMap::new()
            };
            let key = ProjectKey::new(name.into()).unwrap();
            let mut dependencies = expected_dependencies.clone();
            dependencies.insert(key.clone(), PackageVersion::new());
            let package = ProjectPackage::new(key, PackageVersion::from_parts(3, 2, 1));
            let project = ProjectFile::new(package, dependencies);
            assert_eq!(project.dependencies(), &expected_dependencies);

            write_project_file(&project, &directory.path).unwrap();
            let written = fs::read_to_string(&path).unwrap();
            let document: toml::Value = toml::from_str(&written).unwrap();
            if include_other {
                let table = document["dependencies"].as_table().unwrap();
                assert_eq!(table.len(), 1);
                assert_eq!(table["sensors"].as_str(), Some("1.2.3"));
            } else {
                assert!(document.get("dependencies").is_none());
            }
            let reread = read_project_file(&directory.path).unwrap();
            assert_eq!(reread.dependencies(), &expected_dependencies);
        }
    }
}

#[test]
fn dependency_structure_and_duplicate_keys_are_rejected() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for contents in [
        format!("dependencies = []\n{MANIFEST}"),
        format!("dependencies = [['sensors', '1.2.3']]\n{MANIFEST}"),
        format!("dependencies = '1.2.3'\n{MANIFEST}"),
        format!("dependencies = false\n{MANIFEST}"),
        format!("{MANIFEST}\n[dependencies]\nsensors = 123\n"),
        format!("{MANIFEST}\n[dependencies]\nsensors = false\n"),
        format!("{MANIFEST}\n[dependencies]\nexample = false\n"),
        format!("{MANIFEST}\n[dependencies]\nsensors = ['1.2.3']\n"),
        format!("{MANIFEST}\n[dependencies]\nsensors = {{ version = '1.2.3' }}\n"),
        format!("{MANIFEST}\n[dependencies]\nsensors = {{ path = '../sensors' }}\n"),
        format!(
            "{MANIFEST}\n[dependencies]\nsensors = {{ git = 'https://example.com/sensors' }}\n"
        ),
        format!("{MANIFEST}\n[dependencies.sensors]\nversion = '1.2.3'\n"),
        format!("{MANIFEST}\n[[dependencies]]\nsensors = '1.2.3'\n"),
        format!("{MANIFEST}\n[dependencies]\nsensors = '1.2.3'\nsensors = '2.0.0'\n"),
        format!("{MANIFEST}\n[dependencies]\nexample = '1.2.3'\nexample = '2.0.0'\n"),
        format!("{MANIFEST}\n[dependencies]\nsensors = '1.2.3'\n'sensors' = '2.0.0'\n"),
        format!("dependencies = {{}}\ndependencies = {{}}\n{MANIFEST}"),
        format!("{MANIFEST}\ndependencies = {{ sensors = '1.2.3' }}\n"),
    ] {
        fs::write(&path, &contents).unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        assert_eq!(error.category(), MessageCategory::File, "{contents}");
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_toml_parse",
            "{contents}"
        );
        assert_eq!(
            error.translate_data().message_params()["path"],
            path.as_str()
        );
        assert_ne!(error.extra_detail().unwrap().as_str(), "");
        assert_eq!(fs::read_to_string(&path).unwrap(), contents);
    }
}

#[test]
fn invalid_project_names_return_localized_key_errors() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let map = generate_translation_map(&SharedStringStore::new());
    let too_long = "a".repeat(65);
    let long_scope = format!("@{too_long}/name");
    let long_name = format!("@scope/{too_long}");
    for name in [
        "",
        "Example",
        "  project  ",
        "project name",
        "project.name",
        "1project",
        "_project",
        "-project",
        "project\u{1f680}",
        "@scope/",
        "@/name",
        "@scope/name/extra",
        "@scope//name",
        "scope/name",
        "con",
        "nul",
        "com1",
        "lpt9",
        "@con/project",
        "@scope/nul",
        too_long.as_str(),
        long_scope.as_str(),
        long_name.as_str(),
    ] {
        let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
        document["package"]["name"] = toml::Value::String(name.to_owned());
        fs::write(&path, toml::to_string(&document).unwrap()).unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        assert_eq!(error, ProjectKey::new(name.into()).unwrap_err(), "{name}");
        assert_eq!(error.level(), MessageLevel::Error);
        assert_eq!(error.category(), MessageCategory::Project);
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            let translated = error.translated_message(&map, language).unwrap();
            assert!(!translated.as_str().contains("%{"), "{name}: {language}");
        }
    }
}

#[test]
fn package_versions_are_parsed_and_written_as_strings() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for (version, (major, minor, patch)) in [
        ("3.2.1", (3, 2, 1)),
        ("0.0.0", (0, 0, 0)),
        ("65535.65535.65535", (u16::MAX, u16::MAX, u16::MAX)),
        ("65535.2.1", (u16::MAX, 2, 1)),
        ("3.65535.1", (3, u16::MAX, 1)),
        ("3.2.65535", (3, 2, u16::MAX)),
    ] {
        let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
        document["package"]["version"] = toml::Value::String(version.to_owned());
        fs::write(&path, toml::to_string(&document).unwrap()).unwrap();
        let project = read_project_file(&directory.path).unwrap();
        assert_eq!(project.package().version().major(), major);
        assert_eq!(project.package().version().minor(), minor);
        assert_eq!(project.package().version().patch(), patch);
        let original = project.clone();
        write_project_file(&project, &directory.path).unwrap();
        let written: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, document);
        assert_eq!(read_project_file(&directory.path).unwrap(), original);
    }
}

#[test]
fn invalid_package_versions_return_localized_errors() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let map = generate_translation_map(&SharedStringStore::new());
    for version in [
        "",
        "3",
        "3.2",
        "3.2.1.0",
        "3..1",
        "3.2.",
        ".2.1",
        "-1.2.3",
        "3.-2.1",
        "3.2.-1",
        "+3.2.1",
        "3.+2.1",
        "3.2.+1",
        "03.2.1",
        "3.02.1",
        "3.2.01",
        "3.2.1-alpha",
        "3.2.1+build",
        " 3.2.1",
        "3.2.1 ",
        "3 .2.1",
        "x.2.1",
        "3.2.\u{661}",
        "65536.2.1",
        "3.65536.1",
        "3.2.65536",
        "999999999999999999999.1.2",
    ] {
        let mut document: toml::Value = toml::from_str(MANIFEST).unwrap();
        document["package"]["version"] = toml::Value::String(version.to_owned());
        fs::write(&path, toml::to_string(&document).unwrap()).unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        assert_eq!(error.level(), MessageLevel::Error);
        assert_eq!(error.category(), MessageCategory::Project);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "design_project_version_invalid_format",
            "{version}"
        );
        assert_eq!(error.translate_data().message_params()["version"], version);
        assert_eq!(
            error.translated_message(&map, "en").unwrap().as_str(),
            format!(
                "Invalid package version: '{version}'. Use major.minor.patch with integers from 0 to 65535 and no leading zeros"
            )
        );
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            let translated = error.translated_message(&map, language).unwrap();
            assert!(!translated.as_str().contains("%{"), "{version}: {language}");
        }
    }
}

#[test]
fn schema_and_syntax_errors_are_rejected_with_file_context() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for contents in [
        "",
        "[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"",
        "file-version = \"1\"\n[package]",
        "file-version = \"1\"\n[package]\nname = \"example\"",
        "file-version = \"1\"\n[package]\nversion = \"3.2.1\"",
        "file-version = \"2\"\n[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = 1\n[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = true\n[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = [\"1\"]\n[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\n[project]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\npackage = [\"example\", \"3.2.1\"]",
        "file-version = \"1\"\n[[package]]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\nunknown = 1\n[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\n[package]\nname = \"example\"\nversion = \"3.2.1\"\nunknown = 1",
        "file-version = \"1\"\n[package]\nname = 1\nversion = \"3.2.1\"",
        "file-version = \"1\"\n[package]\nname = \"example\"\nversion = 3",
        "file-version = \"1\"\n[package]\nname = \"example\"\nversion = [3, 2, 1]",
        "file-version = \"1\"\n[package]\nname = \"example\"\nversion = { major = 3, minor = 2, patch = 1 }",
        "file-version = \"1\"\nfile-version = \"1\"\n[package]\nname = \"example\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\n[package]\nname = \"example\"\nname = \"other\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\n[package]\nname = \"example\"\nversion = \"3.2.1\"\nversion = \"3.2.1\"",
        "file-version = \"1\"\n[package]\nname = [",
        "file-version = \"1\"\n[package]\nname = \"example\"\nversion = \"3.2.1\"\ntrailing garbage",
        "[package]\nname = \"example\"\nversion = \"3.2.1\"\nfile-version = \"1\"",
        "[package]\nname = \"example\"\nversion = \"3.2.1\"\n[\"file-version\"]",
    ] {
        fs::write(&path, contents).unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        assert_eq!(error.level(), MessageLevel::Error, "{contents}");
        assert_eq!(error.category(), MessageCategory::File, "{contents}");
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_toml_parse",
            "{contents}"
        );
        assert_eq!(
            error.translate_data().message_params()["path"].as_str(),
            path.as_str()
        );
        assert_ne!(error.extra_detail().unwrap().as_str(), "");
    }
}

#[test]
fn project_reads_reuse_utf8_and_size_validation() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    for (suffix, key, position, length) in [
        (
            b"\xff".as_slice(),
            "files_invalid_utf8",
            MANIFEST.len().to_string(),
            Some("1"),
        ),
        (
            b"\xe2\x82".as_slice(),
            "files_incomplete_utf8",
            MANIFEST.len().to_string(),
            None,
        ),
    ] {
        fs::write(&path, [MANIFEST.as_bytes(), suffix].concat()).unwrap();
        let error = read_project_file(&directory.path).unwrap_err();
        let params = error.translate_data().message_params();
        assert_eq!(error.translate_data().message_key().as_str(), key);
        assert_eq!(params["path"].as_str(), path.as_str());
        assert_eq!(params["position"].as_str(), position);
        assert_eq!(params.get("length").map(ShareableString::as_str), length);
    }
    common::assert_oversized_file_rejected("hrafnix.toml", |root| {
        read_project_file(root).map(|_| ())
    });
}

#[test]
fn project_file_io_errors_are_localized() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let error = read_project_file(&directory.path).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_found"
    );
    fs::write(&path, MANIFEST).unwrap();
    let project = read_project_file(&directory.path).unwrap();
    let error = write_project_file(&project, &directory.path.join("missing")).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_found"
    );
}

#[test]
fn read_only_project_file_is_not_replaced() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    fs::write(&path, MANIFEST).unwrap();
    let project = read_project_file(&directory.path).unwrap();
    common::assert_read_only_file_preserved("hrafnix.toml", |root| {
        write_project_file(&project.clone(), root)
    });
}
