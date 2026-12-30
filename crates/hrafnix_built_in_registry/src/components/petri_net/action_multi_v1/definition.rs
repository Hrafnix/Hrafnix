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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("petri_net", "action_multi", 1);

/// Version 1 definition of the Multi-port action state component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Multi-port action state",
    "A multi-port Petri-net activity diagram action state with a scalar state output.",
    category = "states",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("action_multi.svg"), (32, 24)),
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
            (32, 12),
            false
        ),
    ],
    create_component = simulation::create_component,
);
