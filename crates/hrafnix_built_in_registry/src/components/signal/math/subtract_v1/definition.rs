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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "subtract", 1);

/// Version 1 definition of the Subtract component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Subtract",
    "Computes the sum of the first inputs minus the sum of the second inputs.",
    category = "math",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("subtract.svg"), (32, 32)),
    [
        port_definition!(
            "insum",
            "Sum inputs",
            PortType::InputMulti(SignalKind::Scalar),
            (0, 12),
            false
        ),
        port_definition!(
            "insub",
            "Subtract inputs",
            PortType::InputMulti(SignalKind::Scalar),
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
