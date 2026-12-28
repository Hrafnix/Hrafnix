use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_boolean, const_item};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("petri_net", "fork_multi", 1);

/// Version 1 definition of the Multi-port fork node component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Multi-port fork node",
    "Splits a Petri-net token into multiple concurrent branches when triggered.",
    category = "routing",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_edge_triggered",
        const_item!(boolean = const_boolean!("Edge triggered", default = false)),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("fork_multi.svg"), (32, 32)),
    [
        port_definition!(
            "in_port",
            "Input",
            PortType::PetriNet(PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "branches",
            "Branches",
            PortType::PetriNetMulti(PortCausality::Q),
            (32, 16),
            true
        ),
        port_definition!(
            "event",
            "Event",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
        port_definition!(
            "state",
            "State",
            PortType::Output(SignalKind::Scalar),
            (16, 32),
            false
        ),
    ],
    create_component = simulation::create_component,
);
