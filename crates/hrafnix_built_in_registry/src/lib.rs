//! Registry of the application's built-in components.
//!
//! Each `src/components/**/definition.rs` declares a `KEY` constant initialized
//! with `builtin_component_key!(plugin, component, version)` and a `DEFINITION`
//! static that uses `KEY`. The component module re-exports both names, such as
//! `mechanical::fixed_support_v1::{KEY, DEFINITION}`. Build-time discovery uses
//! directory paths only to generate references to the statics; it never reads
//! or parses Rust source. Keys come directly from the compiled definitions, so
//! versions support arbitrary `u32` const expressions.
//! Each definition provides an English display name and description, used as
//! translation keys by the built-in translation catalog.
//! Its [`ConstPaletteCategoryKey`](hrafnix_keys::ConstPaletteCategoryKey) is declared separately for browsing and search;
//! it is not used for component lookup or saved references.
//!
//! Nested ordered maps are initialized once on first access with
//! [`std::sync::LazyLock`]. Browsing is ordered by plugin, component identifier,
//! and numeric version. Duplicate keys and version zero are rejected at compile
//! time.
//!
//! Every definition also declares a shared
//! [`MinimumVersion`](hrafnix_domain::minimum_version::MinimumVersion) for the
//! Hrafnix release it requires, independently of its registry key's version.
//! Current built-ins require Hrafnix 0.1. Saved instances include this requirement
//! so containing model and component files can inherit it.
//!
//! Private dummy definitions under `src/components/test/` are included in the main
//! registry only for internal unit tests via `#[cfg(test)]`. Normal library builds,
//! including those used by integration tests, cannot access or look up these fixtures.
//!
//! ```compile_fail
//! use hrafnix_built_in_registry::components::test;
//! ```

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

/// Registry of built-in component definitions.
pub mod components;
/// Shared cross-parameter constraint validators for built-in components.
pub(crate) mod constraints;
/// Component definitions.
pub mod definitions;
/// Convenience imports for built-in components and definitions.
pub mod prelude;
/// Built-in definitions and typed lookups.
pub mod registry;
/// Localized search over the built-in component palette.
pub mod search;
