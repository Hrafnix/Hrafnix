use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("petri_net", "final_node", 1);

/// Version 1 definition of the Final node component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Final node",
    "A multi-port Petri-net final state reporting whether termination has been reached.",
    category = "states",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("final_node.svg"), (24, 24)),
    [
        port_definition!(
            "petri_net",
            "Connection",
            PortType::PetriNetMulti(PortCausality::C),
            (0, 12),
            true
        ),
        port_definition!(
            "state",
            "State",
            PortType::Output(SignalKind::Scalar),
            (24, 12),
            false
        ),
    ],
    create_component = simulation::create_component,
);
