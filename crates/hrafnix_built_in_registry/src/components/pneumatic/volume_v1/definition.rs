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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("pneumatic", "volume", 1);

/// Version 1 definition of the Volume component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Volume",
    "A pneumatic volume with gas properties and heat conduction.",
    category = "storage",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_volume",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Volume",
                    UnitId::Volume_CubicMeter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.001"
                )
            ),
        ),
        (
            "p_gas_constant",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Gas constant",
                    UnitId::SpecificGasConstant_JoulePerKilogramKelvin,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "287.0"
                )
            ),
        ),
        (
            "p_specific_heat_capacity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Specific heat capacity",
                    UnitId::SpecificHeatCapacity_JoulePerKilogramKelvin,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "718.0"
                )
            ),
        ),
        (
            "p_heat_conductance",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Heat conductance",
                    UnitId::ThermalConductance_WattPerKelvin,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0"
                )
            ),
        ),
        (
            "p_outside_temperature",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Outside temperature",
                    UnitId::Temperature_Kelvin,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "300.0"
                )
            ),
        ),
        (
            "p_numerical_damping",
            const_item!(
                number = const_number!(
                    "Numerical damping",
                    constraint = NumberConstraint::range(0.0, 1.0, true, false),
                    default = "0.1"
                )
            ),
        ),
        (
            "p_minimum_pressure",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Minimum pressure",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("volume.svg"), (32, 24)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Pneumatic, PortCausality::C),
            (0, 12),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Pneumatic, PortCausality::C),
            (32, 12),
            true
        ),
        port_definition!(
            "mass",
            "Gas mass",
            PortType::Output(SignalKind::Scalar),
            (16, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
);
