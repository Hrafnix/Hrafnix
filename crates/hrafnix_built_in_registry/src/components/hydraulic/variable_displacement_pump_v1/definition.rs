use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("hydraulic", "variable_displacement_pump", 1);

/// Version 1 definition of the Variable-displacement pump component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Variable-displacement pump",
    "A variable-displacement pump with a configurable displacement setting.",
    category = "pumps",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_displacement_setting",
            const_item!(
                number = const_number!("Displacement setting when unconnected", default = "1.0")
            ),
        ),
        (
            "p_angular_velocity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Angular velocity",
                    UnitId::AngularVelocity_RadianPerSecond,
                    default = "50.0"
                )
            ),
        ),
        (
            "p_displacement",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Displacement",
                    UnitId::DisplacementPerRevolution_CubicMeterPerRevolution,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.00005"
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
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("variable_displacement_pump.svg"), (32, 32)),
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
            "displacement_command",
            "Displacement command",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
);
