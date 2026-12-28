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
    builtin_component_key!("hydraulic", "pressure_controlled_pump", 1);

/// Version 1 definition of the Pressure-controlled pump component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Pressure-controlled pump",
    "A variable-displacement hydraulic pump regulated by a reference pressure port.",
    category = "pumps",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_angular_velocity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Angular velocity",
                    UnitId::AngularVelocity_RadianPerSecond,
                    default = "150.0"
                )
            ),
        ),
        (
            "p_maximum_flow",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Maximum flow",
                    UnitId::VolumeFlowRate_CubicMeterPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.001"
                )
            ),
        ),
        (
            "p_pressure_differential",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Pressure differential",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "2000000.0"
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
                    default = "1.0e-12"
                )
            ),
        ),
        (
            "p_time_constant",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Time constant",
                    UnitId::Time_Second,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.05"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("pressure_controlled_pump.svg"), (32, 32)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (32, 16),
            true
        ),
        port_definition!(
            "reference",
            "Reference pressure",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (8, 32),
            false
        ),
    ],
    create_component = simulation::create_component,
);
