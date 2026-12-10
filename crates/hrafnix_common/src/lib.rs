//! Shared utilities used across the workspace.

/// Basic port-type compatibility checks.
pub mod connections;
/// Floating-point utility functions.
pub mod math;
/// Minimum Hrafnix version requirements shared by files and component definitions.
pub mod minimum_version;
/// Project path utilities.
pub mod paths;
/// Connection types with role-specific node domains.
pub mod port;
/// Shared project package metadata and versions.
pub mod project;
/// Shared component source types.
pub mod source;
