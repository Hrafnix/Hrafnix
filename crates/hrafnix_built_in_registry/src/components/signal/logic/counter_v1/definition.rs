use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_boolean, const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "counter", 1);

/// Version 1 definition of the Counter component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Counter",
    "Counts enabled rising and falling edges on the input signal until reset.",
    category = "logic",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_count_rising_edges",
            const_item!(boolean = const_boolean!("Count rising edges", default = true))
        ),
        (
            "p_count_falling_edges",
            const_item!(boolean = const_boolean!("Count falling edges", default = true))
        ),
        (
            "p_threshold",
            const_item!(number = const_number!("Logical threshold", default = "0.5")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("counter.svg"), (32, 32)),
    [
        port_definition!(
            "input",
            "Input",
            PortType::Input(SignalKind::Scalar),
            (0, 12),
            true
        ),
        port_definition!(
            "reset",
            "Reset",
            PortType::Input(SignalKind::Scalar),
            (0, 20),
            false
        ),
        port_definition!(
            "output",
            "Output",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
);
