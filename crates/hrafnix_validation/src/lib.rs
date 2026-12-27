//! Validation of Hrafnix model and component snapshots.

/// Reusable expression and constraint evaluation for model, component, and child instances.
pub mod expression_validation;
/// Save-time, structural, and expression checks for individual snapshots.
pub mod file_level_validation;
