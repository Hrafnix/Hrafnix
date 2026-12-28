use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "dead_zone", 1);

/// Version 1 definition of the Dead zone component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Dead zone",
    "Outputs zero for inputs inside the dead zone and passes other inputs through.",
    category = "signal_shaping",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_dead_zone_start",
            const_item!(number = const_number!("Dead zone start", default = "-1.0")),
        ),
        (
            "p_dead_zone_end",
            const_item!(number = const_number!("Dead zone end", default = "1.0")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("dead_zone.svg"), (32, 32)),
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
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
    constraints = [crate::constraints::DEAD_ZONE_BOUNDS],
);
