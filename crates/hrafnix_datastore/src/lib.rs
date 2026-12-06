//! Structured, hashable storage for unevaluated values and their definitions.
//!
//! [`definition`] describes data schemas; [`compile_time`] provides static construction
//! macros. [`frozen`] holds immutable, hashed snapshots, while [`editable`] supports
//! changes through `thaw()` and `freeze()`.
//!
//! Values remain expression strings, including malformed or out-of-range values.
//! Evaluation, type checking, and constraint enforcement belong to the expression engine.
//!
//! String-bearing types support `launder(&SharedStringStore)` to intern their text.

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
        clippy::arithmetic_side_effects,
        clippy::wildcard_enum_match_arm
    )
)]

/// Compile time implements for compile-time checks and validations of definitions and data structures.
pub mod compile_time;
/// Data structure definitions.
pub mod definition;
/// Editable data implementation.
pub mod editable;
/// Immutable, hashed snapshots of definitions and their unevaluated values.
pub mod frozen;
/// Convenience re-exports of the most common types and macros.
pub mod prelude;
/// Traits used throughout the datastore.
pub mod traits;
