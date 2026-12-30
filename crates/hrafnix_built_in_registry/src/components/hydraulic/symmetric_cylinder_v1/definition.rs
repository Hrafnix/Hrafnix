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
    builtin_component_key!("hydraulic", "symmetric_cylinder", 1);

/// Version 1 definition of the Symmetric cylinder component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Symmetric cylinder",
    "A hydraulic cylinder with equal piston areas in both chambers.",
    category = "actuators",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_piston_area",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Piston area",
                    UnitId::Area_SquareMeter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.001"
                )
            ),
        ),
        (
            "p_stroke",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Stroke",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_dead_volume_1",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Dead volume 1",
                    UnitId::Volume_CubicMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0003"
                )
            ),
        ),
        (
            "p_dead_volume_2",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Dead volume 2",
                    UnitId::Volume_CubicMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0003"
                )
            ),
        ),
        (
            "p_viscous_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Viscous friction",
                    UnitId::LinearDamping_NewtonSecondPerMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1000.0"
                )
            ),
        ),
        (
            "p_bulk_modulus",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Bulk modulus",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1000000000.0"
                )
            ),
        ),
        (
            "p_leakage_coefficient",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Leakage coefficient",
                    UnitId::HydraulicLeakageCoefficient_CubicMeterPerSecondPerPascal,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1.0e-11"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("symmetric_cylinder.svg"), (48, 24)),
    [
        port_definition!(
            "a",
            "Chamber 1",
            PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::C),
            (12, 0),
            true
        ),
        port_definition!(
            "b",
            "Chamber 2",
            PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::C),
            (28, 0),
            true
        ),
        port_definition!(
            "mechanical",
            "Attachment",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::C),
            (48, 12),
            true
        ),
    ],
    create_component = simulation::create_component,
);
