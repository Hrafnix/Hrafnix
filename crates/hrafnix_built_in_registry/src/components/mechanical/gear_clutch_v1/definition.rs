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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "gear_clutch", 1);

/// Version 1 definition of the Gear clutch component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Gear clutch",
    "Couples two rotational mechanical attachment points through a geared friction clutch.",
    category = "transmissions",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_gear_ratio",
            const_item!(
                number = const_number!(
                    "Gear ratio",
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_maximum_torque",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Maximum torque",
                    UnitId::Torque_NewtonMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "100.0"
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
                    default = "0.1"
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
                    default = "1.0"
                )
            ),
        ),
        (
            "p_gear_friction",
            const_item!(
                number = const_number!(
                    "Gear friction coefficient",
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0"
                )
            ),
        ),
        (
            "p_friction_speed",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Friction speed",
                    UnitId::AngularVelocity_RadianPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("gear_clutch.svg"), (40, 24)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (0, 12),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (40, 12),
            true
        ),
    ],
    create_component = simulation::create_component,
);
