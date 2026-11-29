//! Tests for versioned project TOML manifests and public file APIs.

use super::common::{self, TestDirectory};
use hrafnix_files::data::project::ProjectPackage;
use hrafnix_files::data::source::PackageVersion;
use hrafnix_files::formats::project::{read_project_file, write_project_file};
use hrafnix_keys::ProjectKey;
use hrafnix_message::message::{MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use hrafnix_translation::generate_translation_map;
use std::fs;

/// A minimal version 1 project manifest.
const MANIFEST: &str =
    "file-version = \"1\"\n\n[package]\nname = \"example\"\nversion = \"3.2.1\"\n";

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
        let project = read_project_file(&path).unwrap();
        assert_eq!(project.package().name().as_str(), "example");
        assert_eq!(project.package().version(), PackageVersion::new(3, 2, 1));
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
        let mut project = read_project_file(&path).unwrap();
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
        write_project_file(project, &path).unwrap();

        let output = fs::read_to_string(&path).unwrap();
        assert!(output.starts_with("file-version = \"1\"\n"));
        assert!(output.contains("\n[package]\n"));
        let written: toml::Value = toml::from_str(&output).unwrap();
        assert_eq!(written, document);
        assert_eq!(read_project_file(&path).unwrap(), original);
        assert_eq!(directory.entries(), ["hrafnix.toml"]);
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
        let error = read_project_file(&path).unwrap_err();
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
        let project = read_project_file(&path).unwrap();
        assert_eq!(project.package().version().major(), major);
        assert_eq!(project.package().version().minor(), minor);
        assert_eq!(project.package().version().patch(), patch);
        let original = project.clone();
        write_project_file(project, &path).unwrap();
        let written: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, document);
        assert_eq!(read_project_file(&path).unwrap(), original);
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
        let error = read_project_file(&path).unwrap_err();
        assert_eq!(error.level(), MessageLevel::Error);
        assert_eq!(error.category(), MessageCategory::Project);
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "project_version_invalid_format",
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
        let error = read_project_file(&path).unwrap_err();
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
        let error = read_project_file(&path).unwrap_err();
        let params = error.translate_data().message_params();
        assert_eq!(error.translate_data().message_key().as_str(), key);
        assert_eq!(params["path"].as_str(), path.as_str());
        assert_eq!(params["position"].as_str(), position);
        assert_eq!(params.get("length").map(ShareableString::as_str), length);
    }
    common::assert_oversized_file_rejected(|path| read_project_file(path).map(|_| ()));
}

#[test]
fn project_file_io_errors_are_localized() {
    let directory = TestDirectory::new();
    let path = directory.path.join("hrafnix.toml");
    let error = read_project_file(&path).unwrap_err();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "files_io_not_found"
    );
    fs::write(&path, MANIFEST).unwrap();
    let project = read_project_file(&path).unwrap();
    let error =
        write_project_file(project, &directory.path.join("missing/hrafnix.toml")).unwrap_err();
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
    let project = read_project_file(&path).unwrap();
    common::assert_read_only_file_preserved(|path| write_project_file(project.clone(), path));
}
