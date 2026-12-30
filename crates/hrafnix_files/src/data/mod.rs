//! In-memory file data, independent of versioned JSON and TOML representations.
//!
//! File-data constructors are crate-private except for [`crate::data::project::ProjectFile::new`],
//! which supports creating project manifests. Callers otherwise obtain data through
//! readers or conversions from constant domain values and inspect it through getters.
//! [`hrafnix_domain::project::PackageVersion::from_parts`] remains public for reader input.
//! Package metadata for component reader input can be cloned from
//! [`crate::data::project::ProjectFile::package`].
//! Shared geometry, GUI metadata, and decorations use [`hrafnix_domain::constant`].
//! They have public constructors and convert to and from the distinct types in
//! [`hrafnix_domain::editable`].
//! Metadata, ports, connections, translations, component instances, and interface components convert
//! between borrowed file data and constant domain values in either direction. Edits must first
//! convert from [`hrafnix_domain::editable`] back to [`hrafnix_domain::constant`].
//! Component-instance conversions recompute hashes and rebuild known built-ins from
//! their registry definitions, just like reads.
//! Whole-document [`hrafnix_domain::constant::Model`] and
//! [`hrafnix_domain::constant::Component`] snapshots also convert to and from file
//! data. Model conversion derives minimum versions and hashes. Component conversion
//! is fallible because it derives current required-port flags/groups before hashing.
//! Conversions do not perform full semantic/canvas validation; call `validate`
//! explicitly, or use writers for write-scope validation.
//!
//! Editable values cannot convert directly to file data:
//!
//! ```compile_fail
//! use hrafnix_domain::editable::Metadata;
//! use hrafnix_files::data::metadata_general::MetadataFile;
//!
//! fn snapshot(metadata: Metadata) -> MetadataFile {
//!     metadata.into()
//! }
//! ```
//!
//! ```compile_fail
//! use hrafnix_domain::editable::Translations;
//! use hrafnix_files::data::translations::TranslationsFile;
//!
//! fn snapshot(translations: Translations) -> TranslationsFile {
//!     translations.into()
//! }
//! ```
//!
//! ```compile_fail
//! use hrafnix_domain::editable;
//! use hrafnix_files::data::port::Port;
//!
//! fn snapshot(port: editable::Port) -> Port {
//!     port.into()
//! }
//! ```
//!
//! ```compile_fail
//! use hrafnix_domain::editable;
//! use hrafnix_files::data::connection::Connection;
//!
//! fn snapshot(connection: editable::Connection) -> Connection {
//!     connection.into()
//! }
//! ```
//!
//! ```compile_fail
//! use hrafnix_domain::editable;
//! use hrafnix_files::data::component_instance::ComponentInstance;
//!
//! fn snapshot(instance: editable::ComponentInstance) -> ComponentInstance {
//!     instance.into()
//! }
//! ```
//!
//! ```compile_fail
//! use hrafnix_domain::editable;
//! use hrafnix_files::data::interface_component::InterfaceComponent;
//!
//! fn snapshot(interface: editable::InterfaceComponent) -> InterfaceComponent {
//!     interface.into()
//! }
//! ```
//!
//! String-bearing file-data types expose `launder(&mut self, store)` to intern
//! their strings recursively in place, preserving values, ordering, paths, and hashes.
//!
//! Model and component readers compute `file_hash` from all loaded data using
//! field-by-field BLAKE3 encoding, not from JSON bytes. Whitespace, object key order, and a
//! leading BOM do not affect these hashes; ordered arrays retain their order.
//! Component file hashes include the loaded source provenance; `interface_hash`
//! excludes it so matching instance snapshots share the same interface hash.
//! Hashes are read-time snapshots and are not serialized.

/// Component definitions and their data hashes.
pub mod component;
/// Saved component instances and their unresolved source references.
pub mod component_instance;
/// Connections between component ports and their drawing paths.
pub mod connection;
/// Conversions between file snapshots and constant domain values.
mod domain;
/// Internal connection points for exposed component ports.
pub mod interface_component;
/// Metadata shared by model and component files.
pub mod metadata_general;
/// Simulation model definitions and their data hashes.
pub mod model;
/// Project Monte Carlo specifications.
pub mod monte_carlo;
/// Sparse model-parameter override values shared across TOML project specs.
pub mod parameter_override;
/// Functional component ports and their per-port drawing metadata.
pub mod port;
/// Project manifest information.
pub mod project;
/// Project test specifications.
pub mod test;
/// Source languages and translated text shared by model and component files.
pub mod translations;
