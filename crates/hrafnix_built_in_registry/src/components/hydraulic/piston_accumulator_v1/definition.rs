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
    builtin_component_key!("hydraulic", "piston_accumulator", 1);

/// Version 1 definition of the Piston accumulator component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Piston accumulator",
    "A gas-charged hydraulic accumulator with a moving piston.",
    category = "storage",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_piston_area",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Piston area",
                    UnitId::Area_SquareMeter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.01"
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
                    default = "0.5"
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
                    default = "100.0"
                )
            ),
        ),
        (
            "p_mass",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Mass",
                    UnitId::Mass_Kilogram,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_polytropic_exponent",
            const_item!(
                number = const_number!(
                    "Polytropic exponent",
                    constraint = NumberConstraint::min(1.0, true),
                    default = "1.4"
                )
            ),
        ),
        (
            "p_precharge_pressure",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Precharge pressure",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "5000000.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("piston_accumulator.svg"), (24, 40)),
    [
        port_definition!(
            "hydraulic",
            "Connection",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (12, 40),
            true
        ),
        port_definition!(
            "gas_pressure",
            "Gas pressure",
            PortType::Output(SignalKind::Scalar),
            (24, 12),
            false
        ),
        port_definition!(
            "gas_volume",
            "Gas volume",
            PortType::Output(SignalKind::Scalar),
            (24, 20),
            false
        ),
    ],
    create_component = simulation::create_component,
);
