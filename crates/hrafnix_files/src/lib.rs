//! File I/O for Hrafnix TOML projects and JSON models and components.
//!
//! Public read and write functions and the file-format rules live in [`formats`],
//! in-memory file snapshots in [`data`], and versioned readers and writers in [`scheme`].
//!
//! Readers report I/O, parsing, and conversion errors without running semantic
//! or canvas validation. Call [`data::component::ComponentFile::validate`] or
//! [`data::model::ModelFile::validate`] explicitly to collect those diagnostics.
//! Writers validate models and components before atomically replacing the destination.
//!
//! Reads and writes require an absolute project or package root path. Models and
//! components require single file names directly within `models/` and `components/`,
//! respectively, without nested paths or `.`/`..` segments. File names must also be
//! portable to Windows: forbidden characters, trailing dots or spaces, and reserved
//! device names are rejected on every platform.
//! Invalid paths are rejected before filesystem access. Paths are not canonicalized.
//! Reads and writes are limited to 256 MiB.
//!
//! Use [`cache::FileCache`] for shared snapshots with explicit invalidation.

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

/// Shared file snapshots with explicit invalidation.
pub mod cache;
/// Shared file I/O and localized diagnostics.
mod common;
/// In-memory project, model, component, and nested file-data types.
pub mod data;
/// Public file-format reading and writing.
pub mod formats;
/// Versioned TOML project and JSON model and component schemas.
pub mod scheme;
