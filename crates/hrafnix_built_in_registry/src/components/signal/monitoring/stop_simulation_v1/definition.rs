use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_choice, const_choice_item, const_item, const_number, const_string};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "stop_simulation", 1);

/// Version 1 definition of the Stop simulation component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Stop simulation",
    "Stops the simulation when the input satisfies the selected comparison with the threshold.",
    category = "monitoring",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_comparison",
            const_item!(
                choice = const_choice!(
                    "Comparison operator",
                    &[
                        const_choice_item!("less_than", "<"),
                        const_choice_item!("less_than_or_equal", "<="),
                        const_choice_item!("greater_than", ">"),
                        const_choice_item!("greater_than_or_equal", ">="),
                    ],
                    default = "greater_than"
                )
            ),
        ),
        (
            "p_threshold",
            const_item!(number = const_number!("Threshold", default = "0.5")),
        ),
        (
            "p_stop_message",
            const_item!(string = const_string!("Stop message", default = "\"\"")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("stop_simulation.svg"), (32, 32)),
    [port_definition!(
        "input",
        "Input",
        PortType::Input(SignalKind::Scalar),
        (0, 16),
        true
    ),],
    create_component = simulation::create_component,
);
