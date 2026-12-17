//! Exercises definition discovery without deriving component keys.

#![allow(clippy::unwrap_used)]

#[path = "../build.rs"]
mod generation;

#[test]
fn palette_categories_are_ordered_and_cover_every_current_component_once() {
    use hrafnix_built_in_registry::prelude::BuiltInComponentDefinition;
    use hrafnix_built_in_registry::registry;
    use hrafnix_keys::palette_category_key;
    use std::collections::BTreeSet;

    let categories = registry::categories().collect::<Vec<_>>();
    assert!(
        categories
            .windows(2)
            .all(|pair| matches!(pair, [a, b] if a < b))
    );
    assert!(categories.contains(&palette_category_key!("electric", "sources")));
    assert!(categories.contains(&palette_category_key!("signal", "sources")));
    assert!(
        registry::definitions_in_category(&palette_category_key!("electric", "logic").into())
            .is_none()
    );

    let mut found = BTreeSet::new();
    for category in categories {
        let definitions = registry::definitions_in_category(&category.into()).unwrap();
        assert_ne!(definitions.len(), 0);
        let mut previous = None;
        for definition in definitions {
            let key = definition.key();
            assert_eq!(definition.category_key(), category);
            assert!(previous.is_none_or(|previous| previous < key));
            assert!(found.insert(key), "duplicate palette entry: {key}");
            previous = Some(key);
        }
    }
    assert_eq!(
        found,
        registry::definitions()
            .filter(|definition| {
                let key: hrafnix_keys::BuiltinComponentKey = definition.key().into();
                registry::latest(key.plugin(), key.component_key())
                    .is_some_and(|latest| std::ptr::eq(latest, *definition))
            })
            .map(BuiltInComponentDefinition::key)
            .collect()
    );
}

#[test]
fn palette_categories_are_available_through_unchanged_lookup_keys() {
    use hrafnix_built_in_registry::registry;
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key, palette_category_key};

    for (key, category) in [
        (
            builtin_component_key!("electric", "resistor", 1),
            palette_category_key!("electric", "passive_elements"),
        ),
        (
            builtin_component_key!("hydraulic", "check_valve", 1),
            palette_category_key!("hydraulic", "valves"),
        ),
        (
            builtin_component_key!("mechanical", "mass", 1),
            palette_category_key!("mechanical", "inertia"),
        ),
        (
            builtin_component_key!("petri_net", "fork", 1),
            palette_category_key!("petri_net", "routing"),
        ),
        (
            builtin_component_key!("pneumatic", "pressure_sensor", 1),
            palette_category_key!("pneumatic", "sensors"),
        ),
        (
            builtin_component_key!("signal", "not", 1),
            palette_category_key!("signal", "logic"),
        ),
    ] {
        let lookup_key: BuiltinComponentKey = key.into();
        let definition = registry::get(&lookup_key).unwrap();
        assert_eq!(definition.key(), key);
        assert_eq!(definition.category_key(), category);
    }
}

#[test]
fn converted_interfaces_preserve_legacy_control_and_monitoring_ports() {
    use hrafnix_built_in_registry::components::{hydraulic, petri_net, pneumatic, signal};
    use hrafnix_datastore::compile_time::ItemCompileTime;
    use hrafnix_domain::port::{PortType, SignalKind};

    let input = PortType::Input(SignalKind::Scalar);
    let output = PortType::Output(SignalKind::Scalar);
    for (definition, thresholds) in [
        (
            &signal::dual_route_v1::DEFINITION,
            &[("p_limit", "0.5")][..],
        ),
        (
            &signal::triple_route_v1::DEFINITION,
            &[("p_limit_12", "0.5"), ("p_limit_23", "1.5")][..],
        ),
        (
            &signal::quad_route_v1::DEFINITION,
            &[
                ("p_limit_12", "0.5"),
                ("p_limit_23", "1.5"),
                ("p_limit_34", "2.5"),
            ][..],
        ),
    ] {
        assert_eq!(
            definition
                .ports()
                .iter()
                .filter(|port| port.port_type() == output)
                .count(),
            1
        );
        assert!(
            definition
                .ports()
                .iter()
                .any(|port| port.id() == "route" && port.port_type() == input)
        );
        let parameters = definition.parameters();
        for &(key, expected) in thresholds {
            let Some(ItemCompileTime::Number(value)) = parameters.get(key) else {
                panic!("missing numeric threshold {key}");
            };
            assert_eq!(value.default_value(), expected);
        }
    }

    for (definition, id, port_type) in [
        (&petri_net::merge_v1::DEFINITION, "event_1", input),
        (&petri_net::merge_v1::DEFINITION, "event_2", input),
        (
            &hydraulic::variable_displacement_pump_v1::DEFINITION,
            "displacement_command",
            input,
        ),
        (&pneumatic::volume_v1::DEFINITION, "mass", output),
        (&signal::jk_latch_v1::DEFINITION, "inverted_output", output),
        (&signal::acos_v1::DEFINITION, "error", output),
        (&signal::asin_v1::DEFINITION, "error", output),
        (&signal::log_v1::DEFINITION, "error", output),
        (&signal::log10_v1::DEFINITION, "error", output),
        (&signal::square_root_v1::DEFINITION, "error", output),
    ] {
        assert!(
            definition
                .ports()
                .iter()
                .any(|port| port.id() == id && port.port_type() == port_type && !port.required())
        );
    }
    assert_eq!(
        signal::jk_latch_v1::DEFINITION
            .ports()
            .iter()
            .filter(|port| port.port_type() == input)
            .count(),
        2
    );
    let counter_parameters = signal::counter_v1::DEFINITION.parameters();
    for key in ["p_count_rising_edges", "p_count_falling_edges"] {
        let Some(ItemCompileTime::Boolean(value)) = counter_parameters.get(key) else {
            panic!("missing boolean edge control {key}");
        };
        assert_eq!(value.default_value(), "true");
    }
    for definition in [
        &hydraulic::over_center_valve_v1::DEFINITION,
        &hydraulic::pressure_compensating_valve_v1::DEFINITION,
        &hydraulic::pressure_reducing_valve_v1::DEFINITION,
    ] {
        let parameters = definition.parameters();
        let Some(ItemCompileTime::NumberWithUnits(value)) = parameters.get("p_reference_pressure")
        else {
            panic!("missing reference pressure");
        };
        assert_eq!(value.default_value(), "2000000.0");
    }
}

#[test]
fn public_browsing_iterators_support_reverse_order_and_outlive_lookup_keys() {
    use hrafnix_built_in_registry::prelude::BuiltInComponentDefinition;
    use hrafnix_built_in_registry::registry;
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};

    let (components, versions) = {
        let key: BuiltinComponentKey = builtin_component_key!("mechanical", "mass", 1).into();
        (
            registry::components(key.plugin()).unwrap(),
            registry::versions(key.plugin(), key.component_key()).unwrap(),
        )
    };
    assert_eq!(registry::plugins().len(), 6);
    assert_eq!(
        registry::plugins().rev().collect::<Vec<_>>(),
        vec![
            "signal",
            "pneumatic",
            "petri_net",
            "mechanical",
            "hydraulic",
            "electric"
        ]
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
    assert_eq!(definitions.len(), 198);
    assert_eq!(
        definitions
            .rev()
            .map(BuiltInComponentDefinition::key)
            .collect::<Vec<_>>(),
        vec![
            builtin_component_key!("signal", "xor", 1),
            builtin_component_key!("signal", "variable_time_delay", 1),
            builtin_component_key!("signal", "unit_delay", 1),
            builtin_component_key!("signal", "triple_route", 1),
            builtin_component_key!("signal", "timestep", 1),
            builtin_component_key!("signal", "time_delay", 1),
            builtin_component_key!("signal", "time", 1),
            builtin_component_key!("signal", "tanh", 1),
            builtin_component_key!("signal", "tan", 1),
            builtin_component_key!("signal", "sum", 1),
            builtin_component_key!("signal", "subtract", 1),
            builtin_component_key!("signal", "stop_simulation", 1),
            builtin_component_key!("signal", "step_exponential_delay", 1),
            builtin_component_key!("signal", "step", 1),
            builtin_component_key!("signal", "steady_state_identifier", 1),
            builtin_component_key!("signal", "staircase", 1),
            builtin_component_key!("signal", "sr_latch", 1),
            builtin_component_key!("signal", "square_wave", 1),
            builtin_component_key!("signal", "square_root", 1),
            builtin_component_key!("signal", "square", 1),
            builtin_component_key!("signal", "soft_step", 1),
            builtin_component_key!("signal", "smaller_than", 1),
            builtin_component_key!("signal", "sink", 1),
            builtin_component_key!("signal", "sinh", 1),
            builtin_component_key!("signal", "sine_wave", 1),
            builtin_component_key!("signal", "sin", 1),
            builtin_component_key!("signal", "sign", 1),
            builtin_component_key!("signal", "second_order_transfer_function", 1),
            builtin_component_key!("signal", "saturation", 1),
            builtin_component_key!("signal", "sample_and_hold", 1),
            builtin_component_key!("signal", "round", 1),
            builtin_component_key!("signal", "rate_limiter", 1),
            builtin_component_key!("signal", "ramp", 1),
            builtin_component_key!("signal", "quad_route", 1),
            builtin_component_key!("signal", "pulse_wave", 1),
            builtin_component_key!("signal", "pulse", 1),
            builtin_component_key!("signal", "power", 1),
            builtin_component_key!("signal", "pid", 1),
            builtin_component_key!("signal", "pi_lead", 1),
            builtin_component_key!("signal", "or", 1),
            builtin_component_key!("signal", "not", 1),
            builtin_component_key!("signal", "noise_generator", 1),
            builtin_component_key!("signal", "multiply", 1),
            builtin_component_key!("signal", "min", 1),
            builtin_component_key!("signal", "max", 1),
            builtin_component_key!("signal", "lp2_filter", 1),
            builtin_component_key!("signal", "lp1_filter", 1),
            builtin_component_key!("signal", "lookup_table_3d", 1),
            builtin_component_key!("signal", "lookup_table_2d", 1),
            builtin_component_key!("signal", "lookup_table_1d", 1),
            builtin_component_key!("signal", "logger", 1),
            builtin_component_key!("signal", "log10", 1),
            builtin_component_key!("signal", "log", 1),
            builtin_component_key!("signal", "jk_latch", 1),
            builtin_component_key!("signal", "integrator", 1),
            builtin_component_key!("signal", "hysteresis", 1),
            builtin_component_key!("signal", "hp2_filter", 1),
            builtin_component_key!("signal", "hp1_filter", 1),
            builtin_component_key!("signal", "greater_than", 1),
            builtin_component_key!("signal", "gain", 1),
            builtin_component_key!("signal", "floor", 1),
            builtin_component_key!("signal", "first_order_transfer_function", 1),
            builtin_component_key!("signal", "exp", 1),
            builtin_component_key!("signal", "dual_route", 1),
            builtin_component_key!("signal", "divide", 1),
            builtin_component_key!("signal", "dead_zone", 1),
            builtin_component_key!("signal", "counter", 1),
            builtin_component_key!("signal", "cosh", 1),
            builtin_component_key!("signal", "cos", 1),
            builtin_component_key!("signal", "constant", 1),
            builtin_component_key!("signal", "ceil", 1),
            builtin_component_key!("signal", "atan2", 1),
            builtin_component_key!("signal", "atan", 1),
            builtin_component_key!("signal", "asin", 1),
            builtin_component_key!("signal", "and", 1),
            builtin_component_key!("signal", "additive_noise", 1),
            builtin_component_key!("signal", "add", 1),
            builtin_component_key!("signal", "acos", 1),
            builtin_component_key!("signal", "absolute_value", 1),
            builtin_component_key!("pneumatic", "volume", 1),
            builtin_component_key!("pneumatic", "temperature_sensor", 1),
            builtin_component_key!("pneumatic", "pt_source", 1),
            builtin_component_key!("pneumatic", "pressure_sensor", 1),
            builtin_component_key!("pneumatic", "orifice", 1),
            builtin_component_key!("pneumatic", "mass_flow_source", 1),
            builtin_component_key!("pneumatic", "mass_flow_sensor", 1),
            builtin_component_key!("pneumatic", "machine", 1),
            builtin_component_key!("pneumatic", "energy_flow_sensor", 1),
            builtin_component_key!("petri_net", "merge_multi", 1),
            builtin_component_key!("petri_net", "merge", 1),
            builtin_component_key!("petri_net", "join_multi", 1),
            builtin_component_key!("petri_net", "join", 1),
            builtin_component_key!("petri_net", "initiate_state", 1),
            builtin_component_key!("petri_net", "fork_multi", 1),
            builtin_component_key!("petri_net", "fork", 1),
            builtin_component_key!("petri_net", "final_transition", 1),
            builtin_component_key!("petri_net", "final_node", 1),
            builtin_component_key!("petri_net", "edge", 1),
            builtin_component_key!("petri_net", "decision", 1),
            builtin_component_key!("petri_net", "connector", 1),
            builtin_component_key!("petri_net", "action_multi", 1),
            builtin_component_key!("petri_net", "action", 1),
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
            builtin_component_key!("hydraulic", "volume_multi_port", 1),
            builtin_component_key!("hydraulic", "volume", 1),
            builtin_component_key!("hydraulic", "variable_displacement_pump", 1),
            builtin_component_key!("hydraulic", "variable_displacement_motor", 1),
            builtin_component_key!("hydraulic", "valve_43_load_sensing", 1),
            builtin_component_key!("hydraulic", "valve_43", 1),
            builtin_component_key!("hydraulic", "valve_42", 1),
            builtin_component_key!("hydraulic", "valve_33", 1),
            builtin_component_key!("hydraulic", "valve_22", 1),
            builtin_component_key!("hydraulic", "turbulent_orifice", 1),
            builtin_component_key!("hydraulic", "tank", 1),
            builtin_component_key!("hydraulic", "symmetric_cylinder", 1),
            builtin_component_key!("hydraulic", "shuttle_valve", 1),
            builtin_component_key!("hydraulic", "pressure_source", 1),
            builtin_component_key!("hydraulic", "pressure_sensor", 1),
            builtin_component_key!("hydraulic", "pressure_relief_valve", 1),
            builtin_component_key!("hydraulic", "pressure_reducing_valve", 1),
            builtin_component_key!("hydraulic", "pressure_controlled_pump", 1),
            builtin_component_key!("hydraulic", "pressure_compensating_valve", 1),
            builtin_component_key!("hydraulic", "power_sensor", 1),
            builtin_component_key!("hydraulic", "poppet_valve_22", 1),
            builtin_component_key!("hydraulic", "plug", 1),
            builtin_component_key!("hydraulic", "piston_accumulator", 1),
            builtin_component_key!("hydraulic", "pilot_controlled_check_valve", 1),
            builtin_component_key!("hydraulic", "over_center_valve", 1),
            builtin_component_key!("hydraulic", "open_center_valve", 1),
            builtin_component_key!("hydraulic", "lossless_t_connector", 1),
            builtin_component_key!("hydraulic", "lossless_connector", 1),
            builtin_component_key!("hydraulic", "laminar_orifice", 1),
            builtin_component_key!("hydraulic", "hose", 1),
            builtin_component_key!("hydraulic", "flow_source", 1),
            builtin_component_key!("hydraulic", "flow_sensor", 1),
            builtin_component_key!("hydraulic", "fixed_displacement_pump", 1),
            builtin_component_key!("hydraulic", "fixed_displacement_motor", 1),
            builtin_component_key!("hydraulic", "directional_valve_42", 1),
            builtin_component_key!("hydraulic", "directional_valve_32", 1),
            builtin_component_key!("hydraulic", "directional_valve_22", 1),
            builtin_component_key!("hydraulic", "differential_pressure_sensor", 1),
            builtin_component_key!("hydraulic", "cylinder", 1),
            builtin_component_key!("hydraulic", "check_valve_preloaded", 1),
            builtin_component_key!("hydraulic", "check_valve", 1),
            builtin_component_key!("hydraulic", "centrifugal_pump", 1),
            builtin_component_key!("hydraulic", "accumulator", 1),
            builtin_component_key!("electric", "voltage_source_multi_port", 1),
            builtin_component_key!("electric", "voltage_source", 1),
            builtin_component_key!("electric", "voltage_sensor", 1),
            builtin_component_key!("electric", "variable_resistor", 1),
            builtin_component_key!("electric", "switch", 1),
            builtin_component_key!("electric", "resistor", 1),
            builtin_component_key!("electric", "pwm_dc_converter", 1),
            builtin_component_key!("electric", "node_sensor", 1),
            builtin_component_key!("electric", "motor_gear", 1),
            builtin_component_key!("electric", "motor", 1),
            builtin_component_key!("electric", "inductance", 1),
            builtin_component_key!("electric", "ground", 1),
            builtin_component_key!("electric", "current_source", 1),
            builtin_component_key!("electric", "current_sensor", 1),
            builtin_component_key!("electric", "current_controller", 1),
            builtin_component_key!("electric", "capacitance_multi_port", 1),
            builtin_component_key!("electric", "capacitance", 1),
            builtin_component_key!("electric", "battery", 1),
            builtin_component_key!("electric", "ac_machine", 1),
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
