//! Exercises definition discovery without deriving component keys.

#![allow(clippy::unwrap_used)]

#[path = "../build.rs"]
mod generation;

#[test]
fn public_browsing_iterators_support_reverse_order_and_outlive_lookup_keys() {
    use hrafnix_built_in_registry::{BuiltInComponentDefinition, registry};
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};

    let (components, versions) = {
        let key: BuiltinComponentKey = builtin_component_key!("mechanical", "mass", 1).into();
        (
            registry::components(key.plugin()).unwrap(),
            registry::versions(key.plugin(), key.component_key()).unwrap(),
        )
    };
    assert_eq!(registry::plugins().len(), 2);
    assert_eq!(
        registry::plugins().rev().collect::<Vec<_>>(),
        vec!["signal", "mechanical"]
    );
    assert_eq!(components.len(), 3);
    assert_eq!(
        components.rev().collect::<Vec<_>>(),
        vec!["mass", "linear_spring", "fixed_support"]
    );
    assert_eq!(versions.len(), 1);
    assert_eq!(versions.rev().collect::<Vec<_>>(), vec![1]);
    let definitions = registry::definitions();
    assert_eq!(definitions.len(), 4);
    assert_eq!(
        definitions
            .rev()
            .map(BuiltInComponentDefinition::key)
            .collect::<Vec<_>>(),
        vec![
            builtin_component_key!("signal", "gain", 1),
            builtin_component_key!("mechanical", "mass", 1),
            builtin_component_key!("mechanical", "linear_spring", 1),
            builtin_component_key!("mechanical", "fixed_support", 1),
        ]
    );
}

#[test]
fn internal_dummy_components_cannot_be_looked_up_by_consumers() {
    use hrafnix_built_in_registry::registry;
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};

    for key in [
        builtin_component_key!("registry_test", "dummy", 1),
        builtin_component_key!("registry_test", "dummy", 2),
        builtin_component_key!("registry_test", "dummy", 10),
    ] {
        let key: BuiltinComponentKey = key.into();
        assert!(registry::get(&key).is_none(), "{key} must remain internal");
        assert!(registry::latest(key.plugin(), key.component_key()).is_none());
        assert!(registry::components(key.plugin()).is_none());
        assert!(registry::versions(key.plugin(), key.component_key()).is_none());
    }
    assert!(!registry::plugins().any(|plugin| plugin == "registry_test"));
    assert!(
        registry::definitions()
            .all(|definition| definition.key().plugin().as_str() != "registry_test")
    );
}
