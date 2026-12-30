use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "motor", 1);

/// Version 1 definition of the Motor component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Motor",
    "Controls a rotational mechanical attachment point to follow a speed reference with an internal PID controller.",
    category = "actuators",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_proportional_gain",
            const_item!(number = const_number!("Proportional gain", default = "10.0")),
        ),
        (
            "p_integral_gain",
            const_item!(number = const_number!("Integral gain", default = "100.0")),
        ),
        (
            "p_derivative_gain",
            const_item!(number = const_number!("Derivative gain", default = "100.0")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("motor.svg"), (32, 32)),
    [
        port_definition!(
            "omega_ref",
            "Speed reference",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
        port_definition!(
            "mechanical",
            "Attachment",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::C),
            (32, 16),
            true
        ),
    ],
    create_component = simulation::create_component,
);
