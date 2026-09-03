//! Private dummy definitions included in the main registry only for unit tests.

/// Version ten, intentionally discovered before versions two and one.
#[path = "version_a/definition.rs"]
pub(crate) mod version_a;
/// Version two of the dummy component.
#[path = "version_b/definition.rs"]
pub(crate) mod version_b;
/// Version one of the dummy component.
#[path = "version_c/definition.rs"]
pub(crate) mod version_c;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry;
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};

    #[test]
    fn versions_are_sorted_numerically_despite_out_of_order_source_paths() {
        let key: BuiltinComponentKey = builtin_component_key!("registry_test", "dummy", 1).into();
        let versions = registry::versions(key.plugin(), key.component_key()).unwrap();
        assert_eq!(versions.collect::<Vec<_>>(), vec![1, 2, 10]);
        assert_eq!(
            registry::definitions()
                .filter(|definition| definition.key().plugin().as_str() == key.plugin().as_str())
                .map(|definition| definition.key().version())
                .collect::<Vec<_>>(),
            vec![1, 2, 10]
        );
    }

    #[test]
    fn latest_resolves_the_highest_numeric_version() {
        let key: BuiltinComponentKey = builtin_component_key!("registry_test", "dummy", 1).into();
        let latest = registry::latest(key.plugin(), key.component_key()).unwrap();
        assert_eq!(latest.key().version(), 10);
        assert!(std::ptr::eq(latest, &raw const version_a::DEFINITION));
    }

    #[test]
    fn exact_lookup_distinguishes_versions_and_rejects_missing_versions() {
        for (key, definition) in [
            (
                builtin_component_key!("registry_test", "dummy", 10),
                &version_a::DEFINITION,
            ),
            (
                builtin_component_key!("registry_test", "dummy", 2),
                &version_b::DEFINITION,
            ),
            (
                builtin_component_key!("registry_test", "dummy", 1),
                &version_c::DEFINITION,
            ),
        ] {
            assert!(std::ptr::eq(
                registry::get(&key.into()).unwrap(),
                definition
            ));
        }
        let missing: BuiltinComponentKey =
            builtin_component_key!("registry_test", "dummy", 3).into();
        assert!(registry::get(&missing).is_none());
    }
}
