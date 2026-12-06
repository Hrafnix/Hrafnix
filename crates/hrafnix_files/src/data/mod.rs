//! In-memory file data, independent of versioned JSON and TOML representations.
//!
//! File-data constructors are crate-private except for [`crate::data::project::ProjectFile::new`],
//! which supports creating project manifests. Callers otherwise obtain data through
//! the readers and inspect it through public getter accessors.
//! [`hrafnix_common::project::PackageVersion::from_parts`] remains public for reader input.
//! Package metadata for component reader input can be cloned from
//! [`crate::data::project::ProjectFile::package`].
//!
//! String-bearing file-data types expose `launder(&mut self, store)` to intern
//! their strings recursively in place, preserving values, ordering, paths, and hashes.
//!
//! Model and component readers compute `file_hash` from all loaded data using
//! field-by-field BLAKE3 encoding, not from JSON bytes. Whitespace, object key order, and a
//! leading BOM do not affect these hashes; ordered arrays retain their order.
//! Component hashes include the loaded source provenance, like `interface_hash`.
//! Hashes are read-time snapshots and are not serialized.

/// Component definitions and their data hashes.
pub mod component;
/// Saved component instances and their unresolved source references.
pub mod component_instance;
/// Connections between component ports and their drawing paths.
pub mod connection;
/// Shapes drawn behind model and component contents.
pub mod decoration_background;
/// Text and images drawn in front of model and component contents.
pub mod decoration_foreground;
/// Geometry and styling values shared by graphical elements.
pub mod graphics;
/// Internal connection points for exposed component ports.
pub mod interface_component;
/// Metadata shared by model and component files.
pub mod metadata_general;
/// Drawing dimensions, rotation, and icons associated with components.
pub mod metadata_gui;
/// Simulation model definitions and their data hashes.
pub mod model;
/// Functional component ports and their per-port drawing metadata.
pub mod port;
/// Project manifest information.
pub mod project;
/// Source languages and translated text shared by model and component files.
pub mod translations;
