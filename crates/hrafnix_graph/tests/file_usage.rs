//! Tests dependency discovery and validation through the file cache.

#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_files::cache::FileCache;
use hrafnix_graph::model_file_loader::ModelFileLoader;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::path::Path;
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_validation::file_level_validation::FileValidationMode;
use serde_json::{Value, json};
use std::{
    fs, process,
    sync::atomic::{AtomicU64, Ordering},
    time::SystemTime,
};

/// Temporary project containing a model and its component files.
struct ProjectDir(Utf8PathBuf);

impl ProjectDir {
    /// Creates the directory layout needed by the file readers.
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Utf8PathBuf::from_path_buf(std::env::temp_dir()).unwrap();
        let directory = Self(root.join(format!("hrafnix-graph-{}-{nonce}-{id}", process::id())));
        fs::create_dir(&directory.0).unwrap();
        fs::create_dir(directory.0.join("models")).unwrap();
        fs::create_dir(directory.0.join("components")).unwrap();
        directory
    }

    /// Inserts instances into an otherwise minimal document.
    fn write(&self, file: &str, root: &str, template: &str, instances: Value) {
        let mut document: Value = serde_json::from_str(template).unwrap();
        document[root]["components"] = instances;
        let path = file
            .split('/')
            .fold(self.0.clone(), |acc, part| acc.join(part));
        fs::write(path, document.to_string()).unwrap();
    }
}

impl Drop for ProjectDir {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

/// A saved instance whose source can be local, external, or built-in.
fn instance(id: &str, source: Value) -> Value {
    let mut definition: Value = serde_json::from_str(COMPONENT).unwrap();
    let mut value = json!({
        "id": id,
        "metadata": definition["component"]["metadata"].take(),
        "position": {"x": 0, "y": 0},
        "rotation": 0,
        "gui_metadata": {
            "dimensions": {"width": 100, "height": 50},
            "icon": {"type": "file", "path": "component.svg"}
        },
        "required_port_groups": [],
        "ports": [],
        "parameters": [],
        "variables": [],
        "constraints": []
    });
    value["source"] = source;
    value
}

/// Minimal model document used as a fixture.
const MODEL: &str = include_str!("../../hrafnix_files/tests/data/minimal.hxm");
/// Minimal component document used as a fixture.
const COMPONENT: &str = include_str!("../../hrafnix_files/tests/data/minimal.hxc");

#[test]
fn validates_both_model_and_component_snapshots() {
    let directory = ProjectDir::new();
    let parent = instance("parent", json!({"type": "file", "path": "parent.hxc"}));
    directory.write("models/valid.hxm", "model", MODEL, json!([parent]));
    directory.write("components/parent.hxc", "component", COMPONENT, json!([]));
    let cache = FileCache::new(SharedStringStore::new());
    let loader = ModelFileLoader::new(cache.clone());
    assert!(
        loader
            .load_model(&directory.0, "valid.hxm".into())
            .unwrap()
            .validate()
            .is_empty()
    );

    let mut bad_parent = parent;
    bad_parent["gui_metadata"]["dimensions"]["width"] = json!(9);
    directory.write("models/invalid.hxm", "model", MODEL, json!([bad_parent]));
    let mut bad_child = instance("parent", json!({"type": "file", "path": "child.hxc"}));
    bad_child["gui_metadata"]["dimensions"]["width"] = json!(9);
    directory.write(
        "components/parent.hxc",
        "component",
        COMPONENT,
        json!([bad_child]),
    );
    let mut child: Value = serde_json::from_str(COMPONENT).unwrap();
    child["component"]["variable_definition"] = json!([
        {
            "key": "v_invalid", "type": "number", "description": "Invalid", "default": "1 / 0",
            "constraint": {"type": "max", "max": 2.5, "inclusive": false}
        }
    ]);
    directory.write(
        "components/child.hxc",
        "component",
        &child.to_string(),
        json!([]),
    );
    cache.invalidate_component(&directory.0, "parent.hxc".into());

    let files = loader
        .load_model(&directory.0, "invalid.hxm".into())
        .unwrap();
    assert_eq!(files.root_path(), directory.0.as_path());
    assert_eq!(
        files.model_relative_path(),
        Utf8Path::new("models/invalid.hxm")
    );
    let model_errors = files.model_file().file().validate().unwrap_err();
    let parent = files
        .component_files()
        .get(Utf8Path::new("components/parent.hxc"))
        .unwrap();
    let parent_errors = parent.file().validate().unwrap_err();
    assert!(model_errors.iter().eq(parent_errors.iter()));
    assert_eq!(
        model_errors.first().unwrap().object_path(),
        Some(&Path::new("parent"))
    );
    let structure = files.validate_with_mode(FileValidationMode::Structure);
    assert!(structure.has_errors());
    assert_eq!(structure.len(), 4);
    for (actual, (original, path)) in structure.iter().step_by(2).zip([
        (model_errors.first().unwrap(), "models/invalid.hxm"),
        (parent_errors.first().unwrap(), "components/parent.hxc"),
    ]) {
        let expected = original
            .clone()
            .into_builder()
            .with_file_path(Some(Path::new(path)))
            .build();
        assert_eq!(actual, &expected);
    }

    let expressions = files.validate_with_mode(FileValidationMode::Expression);
    assert!(expressions.has_errors());
    assert_eq!(expressions.len(), 1);
    let expression = expressions.first().unwrap();
    assert_eq!(
        expression.translate_data().message_key(),
        "expression_engine_evaluation_division_by_zero"
    );
    assert_eq!(
        expression.file_path(),
        Some(&Path::new("components/child.hxc"))
    );
    assert!(expression.object_path().is_none());

    let mut structure = structure.into_iter();
    let mut expected_full = hrafnix_message::message_collector::MessageCollector::new();
    expected_full.extend(structure.by_ref().take(2));
    expected_full.extend(expressions);
    expected_full.extend(structure);
    let full = files.validate();
    assert!(full.has_errors());
    assert!(full.iter().eq(expected_full.iter()));
    assert_eq!(files.validate_with_mode(FileValidationMode::Full), full);
}

#[test]
fn reports_stale_local_interfaces_at_each_referencing_instance() {
    let directory = ProjectDir::new();
    let mut direct = instance("direct", json!({"type": "file", "path": "child.hxc"}));
    direct["ports"] = json!([{
        "id": "signal_out", "display_name": "Signal", "required": false,
        "type": "output", "kind": "signal",
        "gui_metadata": {"location": {"x": 100, "y": 25}}
    }]);
    let mut nested = direct.clone();
    nested["id"] = json!("nested");
    let mut parent = instance("parent", json!({"type": "file", "path": "parent.hxc"}));
    parent["position"]["x"] = json!(200);
    let mut child: Value = serde_json::from_str(COMPONENT).unwrap();
    child["component"]["ports"] = direct["ports"].clone();
    directory.write("models/test.hxm", "model", MODEL, json!([direct, parent]));
    directory.write(
        "components/parent.hxc",
        "component",
        COMPONENT,
        json!([nested]),
    );
    directory.write(
        "components/child.hxc",
        "component",
        &child.to_string(),
        json!([]),
    );

    let cache = FileCache::new(SharedStringStore::new());
    let loader = ModelFileLoader::new(cache.clone());
    let matching = loader.load_model(&directory.0, "test.hxm".into()).unwrap();
    assert!(matching.validate().is_empty());

    directory.write("components/child.hxc", "component", COMPONENT, json!([]));
    cache.invalidate_component(&directory.0, "child.hxc".into());
    let stale = loader.load_model(&directory.0, "test.hxm".into()).unwrap();
    assert!(matching.validate().is_empty());
    for mode in [FileValidationMode::Save, FileValidationMode::Expression] {
        assert!(stale.validate_with_mode(mode).is_empty());
    }
    for mode in [FileValidationMode::Structure, FileValidationMode::Full] {
        let errors = stale.validate_with_mode(mode);
        assert!(errors.has_errors());
        assert_eq!(errors.len(), 2);
        for (actual, (file, instance)) in errors.iter().zip([
            ("models/test.hxm", "direct"),
            ("components/parent.hxc", "nested"),
        ]) {
            assert_eq!(
                actual,
                &MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "design_instance_source_stale",
                )
                .with_param("source", "child.hxc")
                .with_file_path(Some(Path::new(file)))
                .with_object_path(Path::new(instance))
                .build()
            );
        }
    }
}

#[test]
fn reports_missing_builtin_sources_at_each_referencing_instance() {
    let directory = ProjectDir::new();
    let known = instance(
        "constant",
        json!({"type": "builtin", "plugin": "signal", "component_key": "constant", "version": 1}),
    );
    directory.write("models/valid.hxm", "model", MODEL, json!([known]));

    let missing_source =
        json!({"type": "builtin", "plugin": "signal", "component_key": "missing", "version": 1});
    let mut parent = instance("parent", json!({"type": "file", "path": "parent.hxc"}));
    parent["position"]["x"] = json!(200);
    directory.write(
        "models/missing.hxm",
        "model",
        MODEL,
        json!([instance("direct", missing_source.clone()), parent]),
    );
    directory.write(
        "components/parent.hxc",
        "component",
        COMPONENT,
        json!([instance("nested", missing_source)]),
    );

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    assert!(
        loader
            .load_model(&directory.0, "valid.hxm".into())
            .unwrap()
            .validate()
            .is_empty()
    );

    let files = loader
        .load_model(&directory.0, "missing.hxm".into())
        .unwrap();
    for mode in [FileValidationMode::Save, FileValidationMode::Expression] {
        assert!(files.validate_with_mode(mode).is_empty());
    }
    for mode in [FileValidationMode::Structure, FileValidationMode::Full] {
        let errors = files.validate_with_mode(mode);
        assert!(errors.has_errors());
        assert_eq!(errors.len(), 2);
        for (actual, (file, instance)) in errors.iter().zip([
            ("models/missing.hxm", "direct"),
            ("components/parent.hxc", "nested"),
        ]) {
            assert_eq!(
                actual,
                &MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "design_instance_builtin_source_missing",
                )
                .with_param("source", "signal.missing@1")
                .with_file_path(Some(Path::new(file)))
                .with_object_path(Path::new(instance))
                .build()
            );
        }
    }
}

#[test]
fn loads_nested_files_once_even_when_referenced_repeatedly_or_cyclically() {
    let directory = ProjectDir::new();
    let parent = json!({"type": "file", "path": "parent.hxc"});
    let mut repeat = instance("repeat", parent.clone());
    repeat["position"]["x"] = json!(200);
    let mut constant = instance(
        "constant",
        json!({"type": "builtin", "plugin": "signal", "component_key": "constant", "version": 1}),
    );
    constant["position"]["x"] = json!(400);
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([instance("parent", parent.clone()), repeat, constant]),
    );
    directory.write(
        "components/parent.hxc",
        "component",
        COMPONENT,
        json!([instance(
            "child",
            json!({"type": "file", "path": "child.hxc"})
        )]),
    );
    directory.write(
        "components/child.hxc",
        "component",
        COMPONENT,
        json!([instance("parent", parent)]),
    );

    let cache = FileCache::new(SharedStringStore::new());
    let loader = ModelFileLoader::new(cache.clone());
    let file_usage = loader.load_model(&directory.0, "test.hxm".into()).unwrap();
    assert_eq!(file_usage.model_file().file().components().len(), 3);
    assert_eq!(file_usage.component_files().len(), 2);
    for name in ["parent.hxc", "child.hxc"] {
        let cached = cache
            .read_component_file(&directory.0, name.into(), None)
            .unwrap();
        let snapshot = file_usage
            .component_files()
            .get(Utf8Path::new(&format!("components/{name}")))
            .unwrap();
        assert!(std::sync::Arc::ptr_eq(snapshot, &cached));
    }
    for mode in [FileValidationMode::Save, FileValidationMode::Expression] {
        assert!(file_usage.validate_with_mode(mode).is_empty());
    }
    for mode in [FileValidationMode::Structure, FileValidationMode::Full] {
        let errors = file_usage.validate_with_mode(mode);
        assert!(errors.has_errors());
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(
            errors.first().unwrap(),
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "design_instance_source_cycle",
            )
            .with_param("source", "child.hxc")
            .with_file_path(Some(Path::new("components/parent.hxc")))
            .with_object_path(Path::new("child"))
            .build()
        );
    }
}

#[test]
fn reports_an_unresolved_external_reference_in_a_nested_component() {
    let directory = ProjectDir::new();
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([instance(
            "parent",
            json!({"type": "file", "path": "parent.hxc"})
        )]),
    );
    directory.write("components/parent.hxc", "component", COMPONENT, json!([
        instance("external", json!({
            "type": "external_file", "path": "sensor.hxc",
            "package": {"name": "@hrafnix/sensors", "version": {"major": 1, "minor": 2, "patch": 3}}
        }))
    ]));

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let error = loader
        .load_model(&directory.0, "test.hxm".into())
        .unwrap_err();
    assert_eq!(
        error,
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "design_instance_external_source_unresolved"
        )
        .with_param("source", "@hrafnix/sensors@1.2.3: sensor.hxc")
        .with_file_path(Some(Path::new("components/parent.hxc")))
        .build()
    );
}

#[test]
fn reports_a_missing_local_dependency_by_file_path() {
    let directory = ProjectDir::new();
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([instance(
            "controller",
            json!({"type": "file", "path": "controller.hxc"})
        )]),
    );
    directory.write(
        "components/controller.hxc",
        "component",
        COMPONENT,
        json!([instance(
            "sensor",
            json!({"type": "file", "path": "sensor.hxc"})
        )]),
    );

    let cache = FileCache::new(SharedStringStore::new());
    let expected = cache
        .read_component_file(&directory.0, "sensor.hxc".into(), None)
        .unwrap_err();
    assert_eq!(
        expected.translate_data().message_key(),
        "files_io_not_found"
    );
    let expected = expected
        .into_builder()
        .with_file_path(Some(Path::new("components/sensor.hxc")))
        .build();

    let loader = ModelFileLoader::new(cache);
    assert_eq!(
        loader
            .load_model(&directory.0, "test.hxm".into())
            .unwrap_err(),
        expected
    );
}

#[test]
fn validates_component_filenames_before_deduplicating_paths() {
    let directory = ProjectDir::new();
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([
            instance("first", json!({"type": "file", "path": "parent.hxc"})),
            instance("second", json!({"type": "file", "path": "./parent.hxc"}))
        ]),
    );
    directory.write("components/parent.hxc", "component", COMPONENT, json!([]));

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let error = loader
        .load_model(&directory.0, "test.hxm".into())
        .unwrap_err();
    assert_eq!(error.file_path(), Some(&Path::new("models/test.hxm")));
    assert!(error.object_path().is_none());
}

#[test]
fn attaches_dependency_file_path_to_conversion_diagnostics() {
    let directory = ProjectDir::new();
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([instance(
            "parent",
            json!({"type": "file", "path": "parent.hxc"})
        )]),
    );
    directory.write(
        "components/parent.hxc",
        "component",
        COMPONENT,
        json!([instance("", json!({"type": "file", "path": "child.hxc"}))]),
    );

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let error = loader
        .load_model(&directory.0, "test.hxm".into())
        .unwrap_err();
    assert_eq!(
        error.translate_data().message_key(),
        "keys_identifier_empty"
    );
    assert_eq!(error.file_path(), Some(&Path::new("components/parent.hxc")));
}

#[test]
fn does_not_attribute_relative_root_path_errors_to_model_file() {
    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let error = loader
        .load_model(Utf8Path::new("relative/project"), "test.hxm".into())
        .unwrap_err();
    assert_eq!(
        error.translate_data().message_key(),
        "files_io_path_not_absolute"
    );
    assert!(error.file_path().is_none());
}

#[test]
fn traverses_nested_component_dependencies_in_document_order() {
    let directory = ProjectDir::new();
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([
            instance("first", json!({"type": "file", "path": "first.hxc"})),
            instance("second", json!({"type": "file", "path": "second.hxc"}))
        ]),
    );
    directory.write(
        "components/first.hxc",
        "component",
        COMPONENT,
        json!([instance(
            "missing_first",
            json!({"type": "file", "path": "missing_first.hxc"})
        )]),
    );
    directory.write(
        "components/second.hxc",
        "component",
        COMPONENT,
        json!([instance(
            "missing_second",
            json!({"type": "file", "path": "missing_second.hxc"})
        )]),
    );

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let error = loader
        .load_model(&directory.0, "test.hxm".into())
        .unwrap_err();
    assert_eq!(error.translate_data().message_key(), "files_io_not_found");
    assert_eq!(
        error.file_path(),
        Some(&Path::new("components/missing_first.hxc"))
    );
}

#[test]
fn allows_shared_diamond_dependencies_without_reporting_a_cycle() {
    let directory = ProjectDir::new();
    let mut c = instance("c", json!({"type": "file", "path": "c.hxc"}));
    c["position"]["x"] = json!(200);
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([instance("a", json!({"type": "file", "path": "a.hxc"}))]),
    );
    directory.write(
        "components/a.hxc",
        "component",
        COMPONENT,
        json!([instance("b", json!({"type": "file", "path": "b.hxc"})), c]),
    );
    let leaf = json!({"type": "file", "path": "z.hxc"});
    directory.write(
        "components/b.hxc",
        "component",
        COMPONENT,
        json!([instance("leaf", leaf.clone())]),
    );
    directory.write(
        "components/c.hxc",
        "component",
        COMPONENT,
        json!([instance("leaf", leaf)]),
    );
    directory.write("components/z.hxc", "component", COMPONENT, json!([]));

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let files = loader.load_model(&directory.0, "test.hxm".into()).unwrap();
    assert_eq!(files.component_files().len(), 4);
    assert!(files.validate().is_empty());
}

#[test]
fn reports_a_self_referential_component_cycle() {
    let directory = ProjectDir::new();
    let self_ref = json!({"type": "file", "path": "recursive.hxc"});
    directory.write(
        "models/test.hxm",
        "model",
        MODEL,
        json!([instance("root", self_ref.clone())]),
    );
    directory.write(
        "components/recursive.hxc",
        "component",
        COMPONENT,
        json!([instance("self_child", self_ref)]),
    );

    let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
    let files = loader.load_model(&directory.0, "test.hxm".into()).unwrap();
    assert_eq!(files.component_files().len(), 1);
    let errors = files.validate();
    assert!(errors.has_errors());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors.first().unwrap(),
        &MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "design_instance_source_cycle",
        )
        .with_param("source", "recursive.hxc")
        .with_file_path(Some(Path::new("components/recursive.hxc")))
        .with_object_path(Path::new("self_child"))
        .build()
    );
}
