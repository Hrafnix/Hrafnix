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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("hydraulic", "hose", 1);

/// Version 1 definition of the Hose component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Hose",
    "A hydraulic hose with fluid properties and wall viscosity.",
    category = "flow_paths",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_oil_density",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Oil density",
                    UnitId::Density_KilogramPerCubicMeter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "870.0"
                )
            ),
        ),
        (
            "p_dynamic_viscosity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Dynamic viscosity",
                    UnitId::DynamicViscosity_PascalSecond,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.03"
                )
            ),
        ),
        (
            "p_line_diameter",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Line diameter",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.03"
                )
            ),
        ),
        (
            "p_line_length",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Line length",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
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
            "p_wall_viscosity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Equivalent wall viscosity",
                    UnitId::DynamicViscosity_PascalSecond,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.03"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("hose.svg"), (32, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
