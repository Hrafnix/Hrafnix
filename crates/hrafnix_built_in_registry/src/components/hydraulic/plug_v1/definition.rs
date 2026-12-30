use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("hydraulic", "plug", 1);

/// Version 1 definition of the Hydraulic plug component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Hydraulic plug",
    "Blocks flow at a hydraulic connection point.",
    category = "connections_and_boundaries",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("plug.svg"), (16, 16)),
    [port_definition!(
        "hydraulic",
        "Connection",
        PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
        (0, 8),
        true
    ),],
    create_component = simulation::create_component,
);
