//! Shared Hrafnix domain value types.
//!
//! Includes port types and compatibility rules, component sources, package metadata
//! and versions, minimum Hrafnix version requirements, and drawing values.
//!
//! [`constant`] contains immutable domain values with private fields and getters.
//! [`editable`] contains their distinct, mutable counterparts. Both sets have public
//! constructors and implement [`From`] in both directions for editable value types.
//! Whole-document [`constant::Model`] and [`constant::Component`] snapshots are
//! read-only aggregates assembled by the authoring layer.
//! Stored document state and
//! file-data conversions use constant snapshots; editable copies must convert back
//! before being applied. File-data conversions are implemented by `hrafnix_files`.
//! Component instances keep parameter objects frozen; edit a thawed copy and merge
//! its frozen values back into the editable instance before converting to constant.
//! Connection lines own their midpoints and remove consecutive duplicate points
//! on construction and edits.
//! String-bearing values expose value-preserving `launder` methods for interning.
//! Paths are stored as supplied, without resolution or filesystem access.
//!
//! File schemas, whole-model connectivity validation, and validation diagnostics
//! belong to their callers.
//!
//! ```
//! use hrafnix_domain::{constant, editable};
//!
//! let original = constant::Position::new(10, 20);
//! let mut edited = editable::Position::from(original);
//! edited.set_x(30);
//! let updated = constant::Position::from(edited);
//! assert_eq!(original.x(), 10);
//! assert_eq!(updated.x(), 30);
//! ```
//!
//! Constant values do not expose value-changing setters:
//!
//! ```compile_fail
//! use hrafnix_domain::constant::Position;
//!
//! let mut position = Position::new(10, 20);
//! position.set_x(30);
//! ```
//!
//! The sets are distinct types; conversions must be explicit:
//!
//! ```compile_fail
//! use hrafnix_domain::{constant, editable};
//!
//! let position: constant::Position = editable::Position::new(10, 20);
//! ```

/// Minimum width and height of a component in drawing coordinates.
pub const MINIMUM_COMPONENT_SIZE: u16 = 10;

/// Basic port-type compatibility checks.
pub mod connections;
/// Immutable domain values, drawing geometry, GUI metadata, and decorations.
pub mod constant;
/// Editable domain values, drawing geometry, GUI metadata, and decorations.
pub mod editable;
/// File and built-in icon references.
pub mod icon;
/// Minimum Hrafnix version requirements shared by files and component definitions.
pub mod minimum_version;
/// Resolved model-tree snapshots with nested built-in and user components.
pub mod model_tree;
/// Flattened model snapshots containing evaluated built-in components and shared simulation nodes.
pub mod model_tree_flattened;
/// Connection types with role-specific node domains.
pub mod port;
/// Shared project package metadata and versions.
pub mod project;
/// Shared component source types.
pub mod source;

pub use icon::Icon;
