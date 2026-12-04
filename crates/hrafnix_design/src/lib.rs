//! Design objects for authoring Hrafnix models, components, and systems.
//!
//! [`project::Project`] creates and opens [`model::Model`] and
//! [`user_component::UserComponent`] documents. Edits use owned design values,
//! not mutable file data. Drafts may be semantically invalid for repair;
//! validation and saving use the same rules as the file readers and writers.
//! Datastore expressions remain frozen until explicitly thawed and merged back.
//! This is an authoring-library prototype, not a graphical editor, dependency
//! resolver, or undo/redo system.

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

/// Shared editable drawing contents.
pub mod canvas;
/// Editable component instances and frozen parameter snapshots.
pub mod component_instance;
/// Shared document persistence helpers.
mod document;

/// Model authoring and persistence.
pub mod model;
/// Project context and directory layout shared across open design objects.
pub mod project;
#[cfg(test)]
mod tests;
/// Editable metadata, graphics, ports, wires, and decorations.
pub mod types;
/// User component authoring and persistence.
pub mod user_component;
