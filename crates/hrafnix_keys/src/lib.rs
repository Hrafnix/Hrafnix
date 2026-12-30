//! Keys and associated traits.
//!
//! Runtime key strings are private; use their accessors or conversions to read them.
//! Runtime keys can be interned in place with `key.launder(&store)` without
//! changing their validated contents or hashes.
//! Project keys are names or scoped `@scope/name` identifiers. Each segment has
//! 1-64 characters, starts with a lowercase ASCII letter, and contains only
//! lowercase ASCII letters, digits, underscores, and hyphens. Windows reserved
//! device names are rejected on every platform. Unlike store keys, they allow
//! all prefixes and the words `true` and `false`.
//! File name keys follow the same single-segment rules as project keys for
//! portable filesystem names.
//! Plugin keys are standalone types with the same validation rules as component keys.
//! Built-in component keys combine a plugin key, a component key, and an
//! unsigned 32-bit version.
//! Palette category keys combine a plugin key and a category identifier, without a version.
//! Component paths combine one or more validated component keys joined with `/`.
//! Use `file_name_key!`, `plugin_key!`, `builtin_component_key!`, `palette_category_key!`, and `component_path!` for compile-time identifiers.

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

/// Keys for project batch cases.
pub mod batch_case_key;
/// Composite keys for built-in components.
pub mod builtin_component_key;
/// Common utilities for keys.
pub(crate) mod common;
/// Keys for components.
pub mod component_key;
/// Hierarchical paths of component keys.
pub mod component_path;
/// Keys for portable file names.
pub mod file_name_key;
/// Keys for global objects.
pub mod global_key;
/// Composite keys for palette categories.
pub mod palette_category_key;
/// Keys for parameters.
pub mod parameter_key;
/// Keys for plugins.
pub mod plugin_key;
/// Keys for ports.
pub mod port_key;
/// Keys for projects.
pub mod project_key;
/// Keys for store objects.
pub mod store_key;
/// Keys for project test cases.
pub mod test_case_key;
/// Keys for units.
pub mod unit_key;
/// Keys for variables.
pub mod variable_key;

pub use batch_case_key::*;
pub use builtin_component_key::*;
pub use component_key::*;
pub use component_path::*;
pub use file_name_key::*;
pub use global_key::*;
pub use palette_category_key::*;
pub use parameter_key::*;
pub use plugin_key::*;
pub use port_key::*;
pub use project_key::*;
pub use store_key::*;
pub use test_case_key::*;
pub use unit_key::*;
pub use variable_key::*;

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_shareable_string::SharedStringStore;

    #[test]
    fn laundering_keys_preserves_contents_and_hashes() {
        let store = SharedStringStore::new();
        macro_rules! check {
            ($type:ty, $text:literal) => {{
                let interned = store.get($text);
                let mut key = <$type>::new($text.into()).unwrap();
                let original = key.clone();
                let hash = key.current_blake3_hash();
                assert!(!key.as_shareable_string().ptr_eq(&interned));
                key.launder(&store);
                assert_eq!(key, original);
                assert_eq!(key.current_blake3_hash(), hash);
                assert!(key.as_shareable_string().ptr_eq(&interned));
                assert!(!original.as_shareable_string().ptr_eq(&interned));
                key.launder(&store);
                assert!(key.as_shareable_string().ptr_eq(&interned));
            }};
        }
        check!(ComponentKey, "component");
        check!(FileNameKey, "nominal-case");
        check!(GlobalKey, "g_setting");
        check!(ParameterKey, "p_parameter");
        check!(PluginKey, "builtin");
        check!(PortKey, "port");
        check!(ProjectKey, "p_project");
        check!(ProjectKey, "@ne-test-org/hello-world");
        check!(StoreKey, "value");
        check!(UnitKey, "u_unit");
        check!(VariableKey, "v_variable");
    }
}
