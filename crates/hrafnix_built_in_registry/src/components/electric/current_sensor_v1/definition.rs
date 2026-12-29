use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("electric", "current_sensor", 1);

/// Version 1 definition of the Current sensor component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Current sensor",
    "Measures the current through an electric connection point.",
    category = "sensors",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("current_sensor.svg"), (32, 24)),
    [
        port_definition!(
            "electric",
            "Connection",
            PortType::PowerRead(PowerKind::Electric),
            (0, 12),
            true
        ),
        port_definition!(
            "output",
            "Current",
            PortType::Output(SignalKind::Scalar),
            (32, 12),
            false
        ),
    ],
    create_component = simulation::create_component,
);
