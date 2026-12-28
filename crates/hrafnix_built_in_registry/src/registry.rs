//! Built-in definitions addressed by their declared keys.
//!
//! Plugin, component identifier, and `u32` version come exclusively from each
//! definition, not its directory. Lookups use the same validated keys as component
//! source references; unknown definitions return `None`. Browsing uses iterators,
//! keeping the storage private. Ordered maps are initialized once on first access
//! from static definition references; subsequent lookups do not allocate.
//!
//! ```
//! use hrafnix_built_in_registry::registry;
//! use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};
//!
//! let key: BuiltinComponentKey = builtin_component_key!("signal", "gain", 1).into();
//! let definition = registry::get(&key).unwrap();
//! assert_eq!(definition.key(), key);
//! assert!(registry::plugins().any(|plugin| plugin == "signal"));
//! assert!(registry::components(key.plugin()).unwrap().any(|component| component == "gain"));
//! assert_eq!(
//!     registry::versions(key.plugin(), key.component_key())
//!         .unwrap()
//!         .collect::<Vec<_>>(),
//!     vec![1]
//! );
//! assert!(registry::definitions().any(|entry| std::ptr::eq(entry, definition)));
//! let category = definition.category_key();
//! assert!(registry::categories().any(|entry| entry == category));
//! assert!(registry::definitions_in_category(&category.into())
//!     .unwrap().any(|entry| std::ptr::eq(entry, definition)));
//! ```

use crate::definitions::built_in_component_definition::BuiltInComponentDefinition;
use hrafnix_datastore::definition::ConstraintObjectDefinition;
use hrafnix_expression_engine::prelude::{ParameterObjectComputedData, VariableObjectComputedData};
use hrafnix_keys::{
    BuiltinComponentKey, ComponentKey, ConstBuiltinComponentKey, ConstPaletteCategoryKey,
    PaletteCategoryKey, PluginKey,
};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::SimulationComponent;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// Map from component version to its definition, ordered by ascending version.
type VersionMap = BTreeMap<u32, &'static BuiltInComponentDefinition>;

/// Map from component key to its versions, ordered by component key.
type ComponentMap = BTreeMap<&'static str, VersionMap>;

/// Map from plugin key to its components, ordered by plugin key.
type PluginMap = BTreeMap<&'static str, ComponentMap>;

/// Palette categories ordered first by plugin, then by category identifier.
type CategoryMap = BTreeMap<&'static str, BTreeMap<&'static str, Category>>;

/// A nonempty category of current component definitions.
struct Category {
    /// Plugin-scoped palette identifier.
    key: ConstPaletteCategoryKey,
    /// Latest component definitions ordered by component identifier.
    definitions: Vec<&'static BuiltInComponentDefinition>,
}

/// Private ordered storage for registered definitions.
struct Registry {
    /// Definitions grouped by plugin, component, and ascending version.
    plugins: PluginMap,
    /// Latest component versions grouped by plugin and palette category.
    categories: CategoryMap,
    /// Definitions sorted by their complete declared keys for ordered browsing.
    definitions: Vec<&'static BuiltInComponentDefinition>,
}

impl Registry {
    /// Builds ordered lookup maps from the actual definitions, without parsing keys.
    ///
    /// # Panics
    ///
    /// Panics if a definition declares version zero or repeats an existing key.
    fn new(definitions: &[&'static BuiltInComponentDefinition]) -> Self {
        let mut plugins = PluginMap::new();
        let mut definitions = definitions.to_vec();
        definitions.sort_unstable_by_key(|definition| definition.key());
        for &definition in &definitions {
            let key = definition.key();
            assert!(
                key.version() > 0,
                "built-in component versions must be greater than zero"
            );
            let previous = plugins
                .entry(key.plugin().as_str())
                .or_default()
                .entry(key.component_key().as_str())
                .or_default()
                .insert(key.version(), definition);
            assert!(previous.is_none(), "built-in component keys must be unique");
        }
        for &definition in &definitions {
            if let Some(replacement) = definition
                .deprecation()
                .and_then(|notice| notice.suggested_component())
            {
                assert_ne!(
                    replacement,
                    definition.key(),
                    "deprecated component cannot suggest itself as a replacement"
                );
                let exists = plugins
                    .get(replacement.plugin().as_str())
                    .and_then(|components| components.get(replacement.component_key().as_str()))
                    .and_then(|versions| versions.get(&replacement.version()))
                    .is_some();
                assert!(exists, "deprecation suggested component must be registered");
            }
        }
        let mut categories = CategoryMap::new();
        for components in plugins.values() {
            for versions in components.values() {
                if let Some((_, &definition)) = versions.last_key_value() {
                    let key = definition.category_key();
                    categories
                        .entry(key.plugin().as_str())
                        .or_default()
                        .entry(key.category())
                        .or_insert_with(|| Category {
                            key,
                            definitions: Vec::new(),
                        })
                        .definitions
                        .push(definition);
                }
            }
        }
        Self {
            plugins,
            categories,
            definitions,
        }
    }

    /// Returns the components belonging to a plugin.
    fn components(&self, plugin: &PluginKey) -> Option<&ComponentMap> {
        self.plugins.get(plugin.as_str())
    }

    /// Returns a component's versions in ascending numeric order.
    fn versions(&self, plugin: &PluginKey, component_key: &ComponentKey) -> Option<&VersionMap> {
        self.components(plugin)?.get(component_key.as_str())
    }

    /// Resolves an exact declared key.
    fn get(&self, key: &BuiltinComponentKey) -> Option<&'static BuiltInComponentDefinition> {
        self.versions(key.plugin(), key.component_key())?
            .get(&key.version())
            .copied()
    }

    /// Resolves the highest declared version of a component.
    fn latest(
        &self,
        plugin: &PluginKey,
        component_key: &ComponentKey,
    ) -> Option<&'static BuiltInComponentDefinition> {
        self.versions(plugin, component_key)?
            .last_key_value()
            .map(|(_, definition)| *definition)
    }
}

include!(concat!(env!("OUT_DIR"), "/built_in_registry.rs"));

/// Ordered lookup storage initialized once from the discovered definitions.
static REGISTRY: LazyLock<Registry> = LazyLock::new(|| Registry::new(COMPONENTS));

/// Registered definitions paired with their runtime constraints, built once on first use.
static CONSTRAINTS: LazyLock<
    BTreeMap<
        ConstBuiltinComponentKey,
        (
            &'static BuiltInComponentDefinition,
            ConstraintObjectDefinition,
        ),
    >,
> = LazyLock::new(|| {
    REGISTRY
        .definitions
        .iter()
        .map(|&definition| {
            (
                definition.key(),
                (definition, definition.constraints().into_definition()),
            )
        })
        .collect()
});

/// Returns the cached runtime constraints when `definition` is the registered instance.
pub(crate) fn cached_constraint_definition(
    definition: &BuiltInComponentDefinition,
) -> Option<&'static ConstraintObjectDefinition> {
    CONSTRAINTS
        .get(&definition.key())
        .filter(|(registered, _)| std::ptr::eq(*registered, definition))
        .map(|(_, constraints)| constraints)
}

/// Compares identifier bytes in const evaluation, where derived equality is unavailable.
const fn identifiers_equal(first: &str, second: &str) -> bool {
    let mut first = first.as_bytes();
    let mut second = second.as_bytes();
    loop {
        match (first, second) {
            ([], []) => return true,
            ([first_byte, first_rest @ ..], [second_byte, second_rest @ ..]) => {
                if *first_byte != *second_byte {
                    return false;
                }
                first = first_rest;
                second = second_rest;
            }
            _ => return false,
        }
    }
}

/// Compares declared component keys in const evaluation.
const fn keys_equal(first: ConstBuiltinComponentKey, second: ConstBuiltinComponentKey) -> bool {
    first.version() == second.version()
        && identifiers_equal(first.plugin().as_str(), second.plugin().as_str())
        && identifiers_equal(
            first.component_key().as_str(),
            second.component_key().as_str(),
        )
}

/// Validates the actual definitions' declared keys and deprecation targets at compile time.
///
/// # Panics
///
/// Panics when a declared version is zero, two definitions declare the same key,
/// or a deprecation notice suggests itself or an unregistered replacement.
const fn validate_definitions(all_definitions: &[&BuiltInComponentDefinition]) {
    let mut definitions = all_definitions;
    while let [definition, remaining @ ..] = definitions {
        let key = definition.key();
        assert!(
            key.version() > 0,
            "built-in component versions must be greater than zero"
        );
        let mut candidates = remaining;
        while let [candidate, rest @ ..] = candidates {
            assert!(
                !keys_equal(key, candidate.key()),
                "built-in component keys must be unique"
            );
            candidates = rest;
        }
        if let Some(notice) = definition.deprecation()
            && let Some(replacement) = notice.suggested_component()
        {
            assert!(
                !keys_equal(key, replacement),
                "deprecated component cannot suggest itself as a replacement"
            );
            let mut targets = all_definitions;
            let mut found = false;
            while let [target, rest @ ..] = targets {
                if keys_equal(target.key(), replacement) {
                    found = true;
                    break;
                }
                targets = rest;
            }
            assert!(found, "deprecation suggested component must be registered");
        }
        definitions = remaining;
    }
}

/// Iterates over registered plugin identifiers in ascending lexical order.
pub fn plugins() -> impl DoubleEndedIterator<Item = &'static str> + ExactSizeIterator {
    REGISTRY.plugins.keys().copied()
}

/// Iterates over nonempty palette categories in plugin and category identifier order.
///
/// Only the latest version of each component contributes a category.
pub fn categories() -> impl DoubleEndedIterator<Item = ConstPaletteCategoryKey> {
    REGISTRY
        .categories
        .values()
        .flat_map(|categories| categories.values().map(|category| category.key))
}

/// Returns the latest component definitions in a palette category, ordered by component identifier.
///
/// Returns `None` for an unknown category or one with no current components.
#[must_use]
pub fn definitions_in_category(
    key: &PaletteCategoryKey,
) -> Option<
    impl DoubleEndedIterator<Item = &'static BuiltInComponentDefinition> + ExactSizeIterator + use<>,
> {
    let category = REGISTRY
        .categories
        .get(key.plugin().as_str())?
        .get(key.category())?;
    Some(category.definitions.iter().copied())
}

/// Iterates over a plugin's component identifiers in ascending lexical order.
///
/// Returns `None` when the plugin is not registered.
#[must_use]
pub fn components(
    plugin: &PluginKey,
) -> Option<impl DoubleEndedIterator<Item = &'static str> + ExactSizeIterator + use<>> {
    REGISTRY
        .components(plugin)
        .map(|components| components.keys().copied())
}

/// Iterates over a component's registered versions in ascending numeric order.
///
/// Returns `None` when the plugin or component is not registered.
#[must_use]
pub fn versions(
    plugin: &PluginKey,
    component_key: &ComponentKey,
) -> Option<impl DoubleEndedIterator<Item = u32> + ExactSizeIterator + use<>> {
    REGISTRY
        .versions(plugin, component_key)
        .map(|versions| versions.keys().copied())
}

/// Iterates over definitions ordered by plugin, component identifier, and numeric version.
pub fn definitions()
-> impl DoubleEndedIterator<Item = &'static BuiltInComponentDefinition> + ExactSizeIterator {
    REGISTRY.definitions.iter().copied()
}

/// Iterates over current definitions, with each component in exactly one palette category.
pub(crate) fn palette_definitions() -> impl Iterator<Item = &'static BuiltInComponentDefinition> {
    REGISTRY
        .categories
        .values()
        .flat_map(BTreeMap::values)
        .flat_map(|category| category.definitions.iter().copied())
}

/// Returns the definition for an exact plugin, component, and version.
#[must_use]
pub fn get(key: &BuiltinComponentKey) -> Option<&'static BuiltInComponentDefinition> {
    REGISTRY.get(key)
}

/// Returns the highest declared version of a component within its plugin.
#[must_use]
pub fn latest(
    plugin: &PluginKey,
    component_key: &ComponentKey,
) -> Option<&'static BuiltInComponentDefinition> {
    REGISTRY.latest(plugin, component_key)
}

/// Looks up `key` in the registry and constructs its [`SimulationComponent`] from
/// evaluated parameters, variables, and pre-resolved port bindings.
///
/// Returns `None` when `key` is not registered, or `Some(result)` from the registered
/// definition's component factory.
#[must_use]
pub fn create_component(
    key: &BuiltinComponentKey,
    parameters: &ParameterObjectComputedData,
    variables: &VariableObjectComputedData,
    ports: &hrafnix_simulation_types::ComponentPortBindings,
) -> Option<Result<SimulationComponent, MessageCollector>> {
    let definition = REGISTRY.get(key)?;
    Some(definition.create_component(parameters, variables, ports))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::built_in_component_definition::{
        built_in_component_definition, unimplemented_component,
    };
    use crate::definitions::icon_definition::icon_definition;
    use hrafnix_keys::builtin_component_key;

    #[test]
    fn known_components_are_registered_by_declared_key() {
        let key = builtin_component_key!("signal", "gain", 1);
        let definition = get(&key.into()).unwrap();
        assert_eq!(definition.key(), key);
    }

    #[test]
    fn every_declared_key_resolves_to_its_definition() {
        for definition in definitions() {
            let key = definition.key();
            assert!(std::ptr::eq(get(&key.into()).unwrap(), definition));
        }
    }

    #[test]
    fn category_lookup_only_lists_the_latest_version() {
        let current = hrafnix_keys::palette_category_key!("registry_test", "math");
        let former = hrafnix_keys::palette_category_key!("registry_test", "former");
        let definitions = definitions_in_category(&current.into()).unwrap();
        assert_eq!(
            definitions
                .map(BuiltInComponentDefinition::key)
                .collect::<Vec<_>>(),
            [builtin_component_key!("registry_test", "dummy", 10)]
        );
        assert!(categories().any(|key| key == current));
        assert!(!categories().any(|key| key == former));
        assert!(definitions_in_category(&former.into()).is_none());
        assert_eq!(
            get(&builtin_component_key!("registry_test", "dummy", 1).into())
                .unwrap()
                .category_key(),
            former
        );
    }

    #[test]
    fn registry_iterators_expose_plugins_components_and_versions() {
        let plugins: Vec<_> = plugins().collect();
        assert_eq!(
            plugins,
            vec![
                "electric",
                "hydraulic",
                "mechanical",
                "petri_net",
                "pneumatic",
                "registry_test",
                "signal",
            ]
        );

        let electric_key: BuiltinComponentKey =
            builtin_component_key!("electric", "resistor", 1).into();
        let electric_components: Vec<_> = components(electric_key.plugin()).unwrap().collect();
        assert_eq!(
            electric_components,
            vec![
                "ac_machine",
                "battery",
                "capacitance",
                "capacitance_multi_port",
                "current_controller",
                "current_sensor",
                "current_source",
                "ground",
                "inductance",
                "motor",
                "motor_gear",
                "node_sensor",
                "pwm_dc_converter",
                "resistor",
                "switch",
                "variable_resistor",
                "voltage_sensor",
                "voltage_source",
                "voltage_source_multi_port",
            ]
        );

        let hydraulic_key: BuiltinComponentKey =
            builtin_component_key!("hydraulic", "tank", 1).into();
        let hydraulic_components: Vec<_> = components(hydraulic_key.plugin()).unwrap().collect();
        assert_eq!(
            hydraulic_components,
            vec![
                "accumulator",
                "centrifugal_pump",
                "check_valve",
                "check_valve_preloaded",
                "cylinder",
                "differential_pressure_sensor",
                "directional_valve_22",
                "directional_valve_32",
                "directional_valve_42",
                "fixed_displacement_motor",
                "fixed_displacement_pump",
                "flow_sensor",
                "flow_source",
                "hose",
                "laminar_orifice",
                "lossless_connector",
                "lossless_t_connector",
                "open_center_valve",
                "over_center_valve",
                "pilot_controlled_check_valve",
                "piston_accumulator",
                "plug",
                "poppet_valve_22",
                "power_sensor",
                "pressure_compensating_valve",
                "pressure_controlled_pump",
                "pressure_reducing_valve",
                "pressure_relief_valve",
                "pressure_sensor",
                "pressure_source",
                "shuttle_valve",
                "symmetric_cylinder",
                "tank",
                "turbulent_orifice",
                "valve_22",
                "valve_33",
                "valve_42",
                "valve_43",
                "valve_43_load_sensing",
                "variable_displacement_motor",
                "variable_displacement_pump",
                "volume",
                "volume_multi_port",
            ]
        );

        let mechanical_key: BuiltinComponentKey =
            builtin_component_key!("mechanical", "mass", 1).into();
        let mechanical_components: Vec<_> = components(mechanical_key.plugin()).unwrap().collect();
        assert_eq!(
            mechanical_components,
            vec![
                "angle_sensor",
                "angular_velocity_sensor",
                "angular_velocity_source",
                "ball_screw",
                "fixed_support",
                "fixed_support_multi_port",
                "force_sensor",
                "force_source",
                "free_length_wall",
                "gear_clutch",
                "gear_shaft",
                "linear_spring",
                "lossless_connector",
                "mass",
                "mass_multi_port",
                "mass_with_coulomb_friction",
                "mass_with_lever",
                "motor",
                "position_sensor",
                "pulley",
                "rack_and_pinion",
                "rotational_inertia",
                "rotational_inertia_multi_port",
                "rotational_inertia_with_coulomb_friction",
                "rotational_inertia_with_gear_ratio",
                "rotational_shaft",
                "speed_sensor",
                "spring_with_slack",
                "theta_source",
                "torque_sensor",
                "torque_source",
                "torsional_spring",
                "velocity_source",
                "worm_drive",
            ]
        );

        let petri_net_key: BuiltinComponentKey =
            builtin_component_key!("petri_net", "action", 1).into();
        let petri_net_components: Vec<_> = components(petri_net_key.plugin()).unwrap().collect();
        assert_eq!(
            petri_net_components,
            vec![
                "action",
                "action_multi",
                "connector",
                "decision",
                "edge",
                "final_node",
                "final_transition",
                "fork",
                "fork_multi",
                "initiate_state",
                "join",
                "join_multi",
                "merge",
                "merge_multi",
            ]
        );

        let pneumatic_key: BuiltinComponentKey =
            builtin_component_key!("pneumatic", "orifice", 1).into();
        let pneumatic_components: Vec<_> = components(pneumatic_key.plugin()).unwrap().collect();
        assert_eq!(
            pneumatic_components,
            vec![
                "energy_flow_sensor",
                "machine",
                "mass_flow_sensor",
                "mass_flow_source",
                "orifice",
                "pressure_sensor",
                "pt_source",
                "temperature_sensor",
                "volume",
            ]
        );

        let signal_key: BuiltinComponentKey = builtin_component_key!("signal", "gain", 1).into();
        let signal_components: Vec<_> = components(signal_key.plugin()).unwrap().collect();
        assert_eq!(
            signal_components,
            vec![
                "absolute_value",
                "acos",
                "add",
                "additive_noise",
                "and",
                "asin",
                "atan",
                "atan2",
                "ceil",
                "constant",
                "cos",
                "cosh",
                "counter",
                "dead_zone",
                "divide",
                "dual_route",
                "exp",
                "first_order_transfer_function",
                "floor",
                "gain",
                "greater_than",
                "hp1_filter",
                "hp2_filter",
                "hysteresis",
                "integrator",
                "jk_latch",
                "less_than",
                "log",
                "log10",
                "logger",
                "lookup_table_1d",
                "lookup_table_2d",
                "lookup_table_3d",
                "lp1_filter",
                "lp2_filter",
                "max",
                "min",
                "multiply",
                "noise_generator",
                "not",
                "or",
                "pi_lead",
                "pid",
                "power",
                "pulse",
                "pulse_wave",
                "quad_route",
                "ramp",
                "rate_limiter",
                "round",
                "sample_and_hold",
                "saturation",
                "second_order_transfer_function",
                "sign",
                "sin",
                "sine_wave",
                "sinh",
                "sink",
                "soft_step",
                "square",
                "square_root",
                "square_wave",
                "sr_latch",
                "staircase",
                "steady_state_identifier",
                "step",
                "step_exponential_delay",
                "stop_simulation",
                "subtract",
                "sum",
                "tan",
                "tanh",
                "time",
                "time_delay",
                "timestep",
                "triple_route",
                "unit_delay",
                "variable_time_delay",
                "xor",
            ]
        );
    }

    #[test]
    fn latest_returns_highest_version_per_plugin_and_component() {
        let key: BuiltinComponentKey = builtin_component_key!("signal", "gain", 1).into();
        let definition = latest(key.plugin(), key.component_key()).unwrap();
        assert_eq!(definition.key(), key);
    }

    #[test]
    fn versions_lists_all_versions_per_plugin_and_component() {
        let key: BuiltinComponentKey = builtin_component_key!("signal", "gain", 1).into();
        let listed: Vec<_> = versions(key.plugin(), key.component_key())
            .unwrap()
            .collect();
        assert_eq!(listed, vec![1]);
    }

    #[test]
    fn unregistered_keys_do_not_match_other_plugins_components_or_versions() {
        for key in [
            builtin_component_key!("builtin", "gain", 1),
            builtin_component_key!("other_plugin", "gain", 1),
            builtin_component_key!("signal", "missing", 1),
            builtin_component_key!("signal", "gain", 2),
            builtin_component_key!("signal", "gain", u32::MAX),
        ] {
            assert!(get(&key.into()).is_none(), "{key} should not be registered");
        }
        for key in [
            builtin_component_key!("builtin", "gain", 1),
            builtin_component_key!("other_plugin", "gain", 1),
        ] {
            let key: BuiltinComponentKey = key.into();
            assert!(components(key.plugin()).is_none());
            assert!(latest(key.plugin(), key.component_key()).is_none());
            assert!(versions(key.plugin(), key.component_key()).is_none());
        }
        let missing: BuiltinComponentKey = builtin_component_key!("signal", "missing", 1).into();
        assert!(components(missing.plugin()).is_some());
        assert!(latest(missing.plugin(), missing.component_key()).is_none());
        assert!(versions(missing.plugin(), missing.component_key()).is_none());
    }

    #[test]
    fn every_component_is_listed_in_versions() {
        for definition in definitions() {
            let key: BuiltinComponentKey = definition.key().into();
            assert!(
                versions(key.plugin(), key.component_key())
                    .unwrap()
                    .any(|version| version == key.version()),
                "{key} should be listed"
            );
        }
    }

    #[test]
    fn latest_matches_highest_listed_version() {
        for definition in definitions() {
            let key: BuiltinComponentKey = definition.key().into();
            let latest = latest(key.plugin(), key.component_key()).unwrap();
            let highest_version = versions(key.plugin(), key.component_key()).unwrap().max();
            assert_eq!(Some(latest.key().version()), highest_version);
            assert!(std::ptr::eq(get(&latest.key().into()).unwrap(), latest));
        }
    }

    #[test]
    fn every_component_accepts_evaluated_defaults_and_required_inputs() {
        use hrafnix_datastore::editable::ItemEditable;
        use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
        use hrafnix_expression_engine::prelude::{
            ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
        };

        let engine = ExpressionEngine::new();
        for definition in definitions() {
            let mut parameters =
                ParameterObjectFrozen::new(definition.parameters().into_definition());
            if definition.key() == crate::components::signal::additive_noise_v1::KEY {
                let (_, messages) =
                    engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters));
                assert!(messages.has_errors());
                let mut editable = parameters.thaw();
                editable
                    .edit_item("p_seed", |item| {
                        let ItemEditable::Integer(seed) = item else {
                            panic!("expected an integer seed");
                        };
                        seed.set("42");
                        Ok(())
                    })
                    .unwrap();
                parameters = editable.freeze();
            }
            let variables = VariableObjectInputData::new(&VariableObjectFrozen::new(
                definition.variables().into_definition(),
            ));
            let (parameters, messages) =
                engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters));
            assert!(messages.is_empty(), "{messages:?}");
            let (variables, messages) = engine.evaluate_variables(&parameters, &variables);
            assert!(messages.is_empty(), "{messages:?}");
            let constraint_messages = definition.check_constraints(&parameters, &variables);
            assert!(constraint_messages.is_empty(), "{constraint_messages:?}");
            // Map items flatten into one entry per field of each map entry, so
            // built-in maps without default entries contribute nothing.
            let expected_parameters = definition
                .parameters()
                .iter()
                .filter(|(_, item)| {
                    !matches!(
                        item,
                        hrafnix_datastore::compile_time::ItemCompileTime::Map(_)
                    )
                })
                .count();
            assert_eq!(parameters.data().len(), expected_parameters);
            assert_eq!(variables.data().len(), definition.variables().count());
            if definition.key().plugin().as_str() != "registry_test" {
                let mut bindings = hrafnix_simulation_types::ComponentPortBindings::new();
                for (idx, port_def) in definition.ports().iter().enumerate() {
                    let port_type = port_def.port_type();
                    if port_type.is_multi_port() {
                        bindings.push_multi_port(hrafnix_simulation_types::MultiPortBinding::new(
                            port_def.id().into(),
                            vec![hrafnix_simulation_types::NodeId::new(idx)],
                            port_type,
                        ));
                    } else {
                        bindings.push_single_port(
                            hrafnix_simulation_types::SinglePortBinding::new(
                                port_def.id().into(),
                                hrafnix_simulation_types::NodeId::new(idx),
                                port_type,
                                false,
                            ),
                        );
                    }
                }
                let created = definition.create_component(&parameters, &variables, &bindings);
                assert!(
                    created.is_ok(),
                    "failed to create {}: {:?}",
                    definition.key(),
                    created.err()
                );
            }
        }
    }

    #[test]
    #[should_panic(expected = "built-in component keys must be unique")]
    fn duplicate_declared_keys_are_rejected() {
        let definition = &crate::components::signal::gain_v1::DEFINITION;
        validate_definitions(&[definition, definition]);
    }

    #[test]
    #[should_panic(expected = "built-in component versions must be greater than zero")]
    fn zero_declared_versions_are_rejected() {
        static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", 0),
            "Example",
            "An example built-in component.",
            category = "math",
            hrafnix_domain::minimum_version::MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
        );
        validate_definitions(&[&DEFINITION]);
    }

    #[test]
    fn registry_supports_full_width_const_versions() {
        static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", u32::MAX),
            "Example",
            "An example built-in component.",
            category = "math",
            hrafnix_domain::minimum_version::MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
        );
        const { validate_definitions(&[&DEFINITION]) };
        let registry = Registry::new(&[&DEFINITION]);
        let key: BuiltinComponentKey = DEFINITION.key().into();
        assert!(std::ptr::eq(
            registry.get(&key).unwrap(),
            &raw const DEFINITION
        ));
        assert_eq!(
            registry
                .latest(key.plugin(), key.component_key())
                .unwrap()
                .key()
                .version(),
            u32::MAX
        );
    }

    #[test]
    fn empty_registry_has_no_entries() {
        let registry = Registry::new(&[]);
        let key: BuiltinComponentKey = builtin_component_key!("signal", "gain", 1).into();
        assert!(registry.plugins.is_empty());
        assert!(registry.definitions.is_empty());
        assert!(registry.get(&key).is_none());
        assert!(registry.components(key.plugin()).is_none());
        assert!(
            registry
                .versions(key.plugin(), key.component_key())
                .is_none()
        );
        assert!(registry.latest(key.plugin(), key.component_key()).is_none());
    }

    #[test]
    #[should_panic(expected = "built-in component keys must be unique")]
    fn initialization_does_not_silently_replace_duplicate_definitions() {
        let definition = &crate::components::signal::gain_v1::DEFINITION;
        let _registry = Registry::new(&[definition, definition]);
    }

    #[test]
    #[should_panic(expected = "deprecated component cannot suggest itself as a replacement")]
    fn deprecation_rejects_self_replacement() {
        use crate::definitions::component_deprecation::DeprecationScope;
        use hrafnix_domain::minimum_version::MinimumVersion;

        static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", 1),
            "Example",
            "An example built-in component.",
            category = "math",
            MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
            deprecation = ComponentDeprecation::new(
                DeprecationScope::Version,
                "Superseded.",
                MinimumVersion::new(0, 2),
                "Use the replacement.",
                Some(builtin_component_key!("example_plugin", "example", 1)),
            ),
        );
        validate_definitions(&[&DEFINITION]);
    }

    #[test]
    #[should_panic(expected = "deprecation suggested component must be registered")]
    fn deprecation_rejects_unregistered_replacement() {
        use crate::definitions::component_deprecation::DeprecationScope;
        use hrafnix_domain::minimum_version::MinimumVersion;

        static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", 1),
            "Example",
            "An example built-in component.",
            category = "math",
            MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
            deprecation = ComponentDeprecation::new(
                DeprecationScope::Version,
                "Superseded.",
                MinimumVersion::new(0, 2),
                "Upgrade to version 2.",
                Some(builtin_component_key!("example_plugin", "example", 2)),
            ),
        );
        validate_definitions(&[&DEFINITION]);
    }

    #[test]
    fn deprecation_accepts_registered_replacement() {
        use crate::definitions::component_deprecation::DeprecationScope;
        use hrafnix_domain::minimum_version::MinimumVersion;

        static OLD: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", 1),
            "Example",
            "An example built-in component.",
            category = "math",
            MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
            deprecation = ComponentDeprecation::new(
                DeprecationScope::Version,
                "Superseded.",
                MinimumVersion::new(0, 2),
                "Upgrade to version 2.",
                Some(builtin_component_key!("example_plugin", "example", 2)),
            ),
        );
        static NEW: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", 2),
            "Example",
            "An example built-in component.",
            category = "math",
            MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
        );
        const { validate_definitions(&[&OLD, &NEW]) };
        let registry = Registry::new(&[&OLD, &NEW]);
        assert!(registry.get(&OLD.key().into()).is_some());
        assert!(registry.get(&NEW.key().into()).is_some());
    }

    #[test]
    fn create_component_returns_none_for_unknown_keys_and_runs_factory_for_known_keys() {
        use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
        use hrafnix_expression_engine::prelude::{
            ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
        };

        let engine = ExpressionEngine::new();
        let gain_key: BuiltinComponentKey = builtin_component_key!("signal", "gain", 1).into();
        let definition = get(&gain_key).unwrap();
        let parameters = ParameterObjectFrozen::new(definition.parameters().into_definition());
        let variables = VariableObjectFrozen::new(definition.variables().into_definition());
        let (parameters, messages) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters));
        assert!(messages.is_empty(), "{messages:?}");
        let (variables, messages) =
            engine.evaluate_variables(&parameters, &VariableObjectInputData::new(&variables));
        assert!(messages.is_empty(), "{messages:?}");

        let mut ports = hrafnix_simulation_types::ComponentPortBindings::new();
        for (idx, port_def) in definition.ports().iter().enumerate() {
            ports.push_single_port(hrafnix_simulation_types::SinglePortBinding::new(
                port_def.id().into(),
                hrafnix_simulation_types::NodeId::new(idx),
                port_def.port_type(),
                false,
            ));
        }
        let unknown_key: BuiltinComponentKey =
            builtin_component_key!("signal", "missing", 1).into();
        assert!(create_component(&unknown_key, &parameters, &variables, &ports).is_none());

        let component = create_component(&gain_key, &parameters, &variables, &ports)
            .unwrap()
            .unwrap();
        assert_eq!(
            component.kind(),
            hrafnix_simulation_types::SimulationComponentKind::Signal
        );

        let unimplemented_key: BuiltinComponentKey =
            builtin_component_key!("registry_test", "dummy", 1).into();
        let errors = create_component(&unimplemented_key, &parameters, &variables, &ports)
            .unwrap()
            .unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "built_in_registry_simulation_not_implemented"
        );
    }
}
