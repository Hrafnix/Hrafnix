use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "log10", 1);

/// Version 1 definition of the Base-10 logarithm component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Base-10 logarithm",
    "Outputs the base-10 logarithm of a scalar input signal.",
    category = "math",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("log10.svg"), (32, 32)),
    [
        port_definition!(
            "input",
            "Input",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            true
        ),
        port_definition!(
            "output",
            "Output",
            PortType::Output(SignalKind::Scalar),
            (32, 12),
            false
        ),
        port_definition!(
            "error",
            "Domain error",
            PortType::Output(SignalKind::Scalar),
            (32, 20),
            false
        ),
    ],
    create_component = simulation::create_component,
);
