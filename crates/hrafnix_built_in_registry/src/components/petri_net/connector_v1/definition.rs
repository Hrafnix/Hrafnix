use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("petri_net", "connector", 1);

/// Version 1 definition of the Petri-net connector component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Petri-net connector",
    "Connects two Petri-net ports directly.",
    category = "routing",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("connector.svg"), (32, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::PetriNet(PortCausality::C),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::PetriNet(PortCausality::C),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
