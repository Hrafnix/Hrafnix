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
    assert_eq!(components.len(), 34);
    assert_eq!(
        components.rev().collect::<Vec<_>>(),
        vec![
            "worm_drive",
            "velocity_source",
            "torsional_spring",
            "torque_source",
            "torque_sensor",
            "theta_source",
            "spring_with_slack",
            "speed_sensor",
            "rotational_shaft",
            "rotational_inertia_with_gear_ratio",
            "rotational_inertia_with_coulomb_friction",
            "rotational_inertia_multi_port",
            "rotational_inertia",
            "rack_and_pinion",
            "pulley",
            "position_sensor",
            "motor",
            "mass_with_lever",
            "mass_with_coulomb_friction",
            "mass_multi_port",
            "mass",
            "lossless_connector",
            "linear_spring",
            "gear_shaft",
            "gear_clutch",
            "free_length_wall",
            "force_source",
            "force_sensor",
            "fixed_support_multi_port",
            "fixed_support",
            "ball_screw",
            "angular_velocity_source",
            "angular_velocity_sensor",
            "angle_sensor",
        ]
    );
    assert_eq!(versions.len(), 1);
    assert_eq!(versions.rev().collect::<Vec<_>>(), vec![1]);
    let definitions = registry::definitions();
    assert_eq!(definitions.len(), 35);
    assert_eq!(
        definitions
            .rev()
            .map(BuiltInComponentDefinition::key)
            .collect::<Vec<_>>(),
        vec![
            builtin_component_key!("signal", "gain", 1),
            builtin_component_key!("mechanical", "worm_drive", 1),
            builtin_component_key!("mechanical", "velocity_source", 1),
            builtin_component_key!("mechanical", "torsional_spring", 1),
            builtin_component_key!("mechanical", "torque_source", 1),
            builtin_component_key!("mechanical", "torque_sensor", 1),
            builtin_component_key!("mechanical", "theta_source", 1),
            builtin_component_key!("mechanical", "spring_with_slack", 1),
            builtin_component_key!("mechanical", "speed_sensor", 1),
            builtin_component_key!("mechanical", "rotational_shaft", 1),
            builtin_component_key!("mechanical", "rotational_inertia_with_gear_ratio", 1),
            builtin_component_key!("mechanical", "rotational_inertia_with_coulomb_friction", 1),
            builtin_component_key!("mechanical", "rotational_inertia_multi_port", 1),
            builtin_component_key!("mechanical", "rotational_inertia", 1),
            builtin_component_key!("mechanical", "rack_and_pinion", 1),
            builtin_component_key!("mechanical", "pulley", 1),
            builtin_component_key!("mechanical", "position_sensor", 1),
            builtin_component_key!("mechanical", "motor", 1),
            builtin_component_key!("mechanical", "mass_with_lever", 1),
            builtin_component_key!("mechanical", "mass_with_coulomb_friction", 1),
            builtin_component_key!("mechanical", "mass_multi_port", 1),
            builtin_component_key!("mechanical", "mass", 1),
            builtin_component_key!("mechanical", "lossless_connector", 1),
            builtin_component_key!("mechanical", "linear_spring", 1),
            builtin_component_key!("mechanical", "gear_shaft", 1),
            builtin_component_key!("mechanical", "gear_clutch", 1),
            builtin_component_key!("mechanical", "free_length_wall", 1),
            builtin_component_key!("mechanical", "force_source", 1),
            builtin_component_key!("mechanical", "force_sensor", 1),
            builtin_component_key!("mechanical", "fixed_support_multi_port", 1),
            builtin_component_key!("mechanical", "fixed_support", 1),
            builtin_component_key!("mechanical", "ball_screw", 1),
            builtin_component_key!("mechanical", "angular_velocity_source", 1),
            builtin_component_key!("mechanical", "angular_velocity_sensor", 1),
            builtin_component_key!("mechanical", "angle_sensor", 1),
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
