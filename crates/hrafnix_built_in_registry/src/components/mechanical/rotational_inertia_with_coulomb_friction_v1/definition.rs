use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("mechanical", "rotational_inertia_with_coulomb_friction", 1);

/// Version 1 definition of the Rotational inertia with Coulomb friction component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Rotational inertia with Coulomb friction",
    "A rotational inertia with static and kinetic Coulomb friction.",
    category = "inertia",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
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
                    default = "10.0"
                )
            ),
        ),
        (
            "p_static_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Static friction",
                    UnitId::Torque_NewtonMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "35.0"
                )
            ),
        ),
        (
            "p_kinetic_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Kinetic friction",
                    UnitId::Torque_NewtonMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "30.0"
                )
            ),
        ),
        (
            "p_minimum_angle",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Minimum angle",
                    UnitId::Angle_Radian,
                    default = "-1.0e+300"
                )
            ),
        ),
        (
            "p_maximum_angle",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Maximum angle",
                    UnitId::Angle_Radian,
                    default = "1.0e+300"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(
        include_str!("rotational_inertia_with_coulomb_friction.svg"),
        (32, 32)
    ),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (32, 16),
            true
        ),
    ],
    create_component = simulation::create_component,
    constraints = [crate::constraints::MIN_MAX_ANGLE],
);
