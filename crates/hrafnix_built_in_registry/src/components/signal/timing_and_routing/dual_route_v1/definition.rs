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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "dual_route", 1);

/// Version 1 definition of the Dual route component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Dual route",
    "Selects one of two scalar inputs using a route signal.",
    category = "timing_and_routing",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_limit",
        const_item!(number = const_number!("Selection threshold", default = "0.5")),
    )]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("dual_route.svg"), (32, 32)),
    [
        port_definition!(
            "in1",
            "Input 1",
            PortType::Input(SignalKind::Scalar),
            (0, 12),
            true
        ),
        port_definition!(
            "in2",
            "Input 2",
            PortType::Input(SignalKind::Scalar),
            (0, 20),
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
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
);
