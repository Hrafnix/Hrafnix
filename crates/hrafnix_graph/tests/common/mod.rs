//! Shared fixtures for `hrafnix_graph` integration tests.

#![allow(clippy::unwrap_used)]

use camino::Utf8PathBuf;
use serde_json::{Value, json};
use std::{
    fs, process,
    sync::atomic::{AtomicU64, Ordering},
    time::SystemTime,
};

/// Minimal model document used as a fixture.
pub(crate) const MODEL: &str = include_str!("../../../hrafnix_files/tests/data/minimal.hxm");
/// Minimal component document used as a fixture.
pub(crate) const COMPONENT: &str = include_str!("../../../hrafnix_files/tests/data/minimal.hxc");

/// Temporary project containing a model and its component files.
pub(crate) struct ProjectDir(pub(crate) Utf8PathBuf);

impl ProjectDir {
    /// Creates the directory layout needed by the file readers.
    pub(crate) fn new() -> Self {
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
        fs::write(
            directory.0.join("hrafnix.toml"),
            "file-version = \"1\"\n\n[package]\nname = \"graph_test\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        directory
    }

    /// Inserts instances into an otherwise minimal document.
    pub(crate) fn write(&self, file: &str, root: &str, template: &str, instances: Value) {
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
pub(crate) fn instance(id: &str, source: Value) -> Value {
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
