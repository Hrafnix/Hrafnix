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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("hydraulic", "shuttle_valve", 1);

/// Version 1 definition of the Shuttle valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Shuttle valve",
    "Connects the higher-pressure hydraulic inlet to the outlet port.",
    category = "valves",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("shuttle_valve.svg"), (32, 24)),
    [
        port_definition!(
            "a",
            "Inlet 1",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "b",
            "Inlet 2",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (32, 16),
            true
        ),
        port_definition!(
            "out",
            "Outlet",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (16, 0),
            true
        ),
    ],
    create_component = simulation::create_component,
);
