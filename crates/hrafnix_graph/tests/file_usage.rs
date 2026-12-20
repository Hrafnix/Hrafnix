//! Tests dependency discovery through the file cache.

#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_files::cache::FileCache;
use hrafnix_graph::model_file_loader::ModelFileLoader;
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::path::Path;
use hrafnix_shareable_string::SharedStringStore;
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
        "parameters": [],
        "variables": []
    });
    value["source"] = source;
    value
}

/// Minimal model document used as a fixture.
const MODEL: &str = include_str!("../../hrafnix_files/tests/data/minimal.hxm");
/// Minimal component document used as a fixture.
const COMPONENT: &str = include_str!("../../hrafnix_files/tests/data/minimal.hxc");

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
