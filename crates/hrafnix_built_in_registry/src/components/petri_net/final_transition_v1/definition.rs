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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("petri_net", "final_transition", 1);

/// Version 1 definition of the Final transition component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Final transition",
    "Terminates a Petri-net token when the event input triggers.",
    category = "transitions",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_edge_triggered",
        const_item!(boolean = const_boolean!("Edge triggered", default = false)),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("final_transition.svg"), (24, 24)),
    [
        port_definition!(
            "petri_net",
            "Connection",
            PortType::PetriNet(PortCausality::Q),
            (0, 12),
            true
        ),
        port_definition!(
            "event",
            "Event",
            PortType::Input(SignalKind::Scalar),
            (12, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
);
