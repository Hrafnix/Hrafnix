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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("electric", "motor_gear", 1);

/// Version 1 definition of the Electric motor with gear component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Electric motor with gear",
    "An electric motor with an integrated gearbox converting electric power to rotational mechanical power.",
    category = "actuators",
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
            "p_emf_constant",
            const_item!(
                number_with_units = const_number_with_units!(
                    "EMF constant",
                    UnitId::MotorBackEmfConstant_VoltSecondPerRadian,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.13"
                )
            ),
        ),
        (
            "p_resistance",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Resistance",
                    UnitId::Resistance_Ohm,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.04"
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
        (
            "p_viscous_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Viscous friction",
                    UnitId::RotationalDamping_NewtonMeterSecondPerRadian,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0012"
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
            "p_load_viscous_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Load viscous friction",
                    UnitId::RotationalDamping_NewtonMeterSecondPerRadian,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0012"
                )
            ),
        ),
        (
            "p_load_moment_of_inertia",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Load moment of inertia",
                    UnitId::MomentOfInertia_KilogramSquareMeter,
                    constraint = NumberConstraint::min(0.0, false),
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
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("motor_gear.svg"), (32, 40)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (32, 16),
            true
        ),
        port_definition!(
            "mechanical",
            "Attachment",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::Q),
            (16, 40),
            true
        ),
    ],
    create_component = simulation::create_component,
);
