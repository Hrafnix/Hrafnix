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
/// Snapshot-scoped connection selection.
mod connection;
pub use connection::ConnectionSelection;
/// Bounded editing history and frontend-visible document revisions.
mod history;
pub use history::{DocumentHistory, DocumentStatus, HISTORY_LIMIT, HistoryEntry, HistoryStateId};
/// User-component authoring.
pub mod component;
/// Independently lockable state of open simulation models.
pub mod model;
/// Project context and directory layout shared across open design objects.
pub mod project;
/// Expression verification shared by model and component snapshots.
mod verification;
