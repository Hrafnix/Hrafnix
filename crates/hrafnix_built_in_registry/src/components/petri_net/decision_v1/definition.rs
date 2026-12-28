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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("petri_net", "decision", 1);

/// Version 1 definition of the Decision node component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Decision node",
    "Routes a Petri-net token to one of two branches based on scalar event inputs.",
    category = "routing",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_edge_triggered",
        const_item!(boolean = const_boolean!("Edge triggered", default = false)),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("decision.svg"), (32, 32)),
    [
        port_definition!(
            "in_port",
            "Input",
            PortType::PetriNet(PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "branch_1",
            "Branch 1",
            PortType::PetriNet(PortCausality::Q),
            (32, 12),
            true
        ),
        port_definition!(
            "branch_2",
            "Branch 2",
            PortType::PetriNet(PortCausality::Q),
            (32, 20),
            true
        ),
        port_definition!(
            "event_1",
            "Event 1",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
        port_definition!(
            "event_2",
            "Event 2",
            PortType::Input(SignalKind::Scalar),
            (16, 32),
            false
        ),
    ],
    create_component = simulation::create_component,
);
