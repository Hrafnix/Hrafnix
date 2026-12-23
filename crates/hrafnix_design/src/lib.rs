//! Design objects for authoring Hrafnix models, components, and systems.

// Test code favors clarity and brevity over the strictness we require of library code:
// panicking helpers (`unwrap`/`expect`/indexing/`panic!`) and approximate float comparisons
// are idiomatic and expected in tests.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::float_cmp,
        clippy::as_conversions,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        clippy::unreadable_literal,
        clippy::unnecessary_wraps,
        clippy::similar_names,
        clippy::arithmetic_side_effects
    )
)]

/// Helpers shared by model and component data objects.
mod common;
/// User-component authoring.
pub mod component;
/// Conflict-aware edits to detached document values.
pub mod edit;
/// Shared built-in placement and numeric parameter edits.
mod instance_edit;
/// Helpers for refreshing instances from their source definitions.
mod instance_refresh;
/// Independently lockable state of open simulation models.
pub mod model;
/// Convenience re-exports for common design types.
pub mod prelude;
/// Project context and directory layout shared across open design objects.
pub mod project;
/// Read-only resolution and comparison of component sources.
mod source_checks;
