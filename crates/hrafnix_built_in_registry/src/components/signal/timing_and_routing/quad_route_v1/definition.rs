use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "quad_route", 1);

/// Version 1 definition of the Quad route component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Quad route",
    "Selects one of four scalar inputs using a route signal.",
    category = "timing_and_routing",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_limit_12",
            const_item!(
                number = const_number!("Threshold between inputs 1 and 2", default = "0.5")
            )
        ),
        (
            "p_limit_23",
            const_item!(
                number = const_number!("Threshold between inputs 2 and 3", default = "1.5")
            )
        ),
        (
            "p_limit_34",
            const_item!(
                number = const_number!("Threshold between inputs 3 and 4", default = "2.5")
            )
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("quad_route.svg"), (32, 40)),
    [
        port_definition!(
            "in1",
            "Input 1",
            PortType::Input(SignalKind::Scalar),
            (0, 8),
            true
        ),
        port_definition!(
            "in2",
            "Input 2",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            true
        ),
        port_definition!(
            "in3",
            "Input 3",
            PortType::Input(SignalKind::Scalar),
            (0, 24),
            true
        ),
        port_definition!(
            "in4",
            "Input 4",
            PortType::Input(SignalKind::Scalar),
            (0, 32),
            true
        ),
        port_definition!(
            "route",
            "Input selection",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
        port_definition!(
            "output",
            "Selected input",
            PortType::Output(SignalKind::Scalar),
            (32, 20),
            false
        ),
    ],
    create_component = simulation::create_component,
);
