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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("mechanical", "angular_velocity_sensor", 1);

/// Version 1 definition of the Angular velocity sensor component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Angular velocity sensor",
    "Measures the angular velocity of a rotational mechanical attachment point.",
    category = "sensors",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("angular_velocity_sensor.svg"), (32, 32)),
    [
        port_definition!(
            "mechanical",
            "Attachment",
            PortType::PowerRead(PowerKind::RotationalMechanical),
            (0, 16),
            false
        ),
        port_definition!(
            "output",
            "Angular velocity",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
);
