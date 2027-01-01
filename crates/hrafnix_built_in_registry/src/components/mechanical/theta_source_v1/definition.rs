use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "theta_source", 1);

/// Version 1 definition of the Angle source component.
///
/// The angle input overrides the integrated angle when connected. Otherwise,
/// `p_angle` is the initial angle, and the source integrates the angular
/// velocity input or falls back to `p_angular_velocity`.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Angle source",
    "Imposes a configured angle and angular velocity on a rotational mechanical attachment point.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_angle",
            const_item!(
                number_with_units =
                    const_number_with_units!("Angle", UnitId::Angle_Radian, default = "0.0")
            ),
        ),
        (
            "p_angular_velocity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Angular velocity",
                    UnitId::AngularVelocity_RadianPerSecond,
                    default = "0.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("theta_source.svg"), (32, 32)),
    [
        port_definition!(
            "mechanical",
            "Attachment",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "angle",
            "Angle",
            PortType::Input(SignalKind::Scalar),
            (12, 0),
            false
        ),
        port_definition!(
            "angular_velocity",
            "Angular velocity",
            PortType::Input(SignalKind::Scalar),
            (20, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
);
