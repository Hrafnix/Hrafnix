use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "ball_screw", 1);

/// Version 1 definition of the Ball screw component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Ball screw",
    "Converts between translational and rotational motion with a ball screw.",
    category = "transmissions",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_screw_lead",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Screw lead",
                    UnitId::ScrewPitch_MillimeterPerRevolution,
                    default = "1.0"
                )
            ),
        ),
        (
            "p_screw_efficiency",
            const_item!(
                number = const_number!(
                    "Screw efficiency",
                    constraint = NumberConstraint::range(0.0, 1.0, false, true),
                    default = "0.9"
                )
            ),
        ),
        (
            "p_reverse_efficiency",
            const_item!(
                number = const_number!(
                    "Reverse efficiency",
                    constraint = NumberConstraint::range(0.0, 1.0, false, true),
                    default = "0.8"
                )
            ),
        ),
        (
            "p_moment_of_inertia",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Moment of inertia",
                    UnitId::MomentOfInertia_KilogramSquareMeter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_viscous_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Viscous friction",
                    UnitId::RotationalDamping_NewtonMeterSecondPerRadian,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "10.0"
                )
            ),
        ),
        (
            "p_stiffness",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Stiffness",
                    UnitId::RotationalStiffness_NewtonMeterPerRadian,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("ball_screw.svg"), (32, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
    constraints = [crate::constraints::BALL_SCREW_LEAD],
);
