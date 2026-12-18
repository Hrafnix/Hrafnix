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
    let mut value = json!({
        "id": id,
        "metadata": {
            "display-name": id, "description": "", "author": "",
            "minimum-version-major": 0, "minimum-version-minor": 1
        },
        "position": {"x": 0, "y": 0},
        "rotation": 0,
        "gui_metadata": {
            "dimensions": {"width": 100, "height": 50},
            "icon": {"type": "file", "path": "component.svg"}
        },
        "required_port_groups": [],
        "ports": [],
        "parameters": []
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
            .is_ok()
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
    let structure = files
        .validate_with_mode(FileValidationMode::Structure)
        .unwrap_err();
    assert_eq!(structure.len(), 2);
    for (actual, (original, path)) in structure.iter().zip([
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

    let expressions = files
        .validate_with_mode(FileValidationMode::Expression)
        .unwrap_err();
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
    let mut expected_full =
        hrafnix_message::message_collector::MessageCollector::from(structure.next().unwrap());
    expected_full.extend(expressions);
    expected_full.extend(structure);
    let full = files.validate().unwrap_err();
    assert!(full.iter().eq(expected_full.iter()));
    assert_eq!(
        files.validate_with_mode(FileValidationMode::Full),
        Err(full)
    );
}

#[test]
fn loads_nested_files_once_even_when_referenced_repeatedly_or_cyclically() {
    let directory = ProjectDir::new();
    let parent = json!({"type": "file", "path": "parent.hxc"});
    directory.write("models/test.hxm", "model", MODEL, json!([
        instance("parent", parent.clone()),
        instance("repeat", parent.clone()),
        instance("gain", json!({"type": "builtin", "plugin": "signal", "component_key": "gain", "version": 1}))
    ]));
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
        .build()
    );
}
