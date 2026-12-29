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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("hydraulic", "turbulent_orifice", 1);

/// Version 1 definition of the Turbulent orifice component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Turbulent orifice",
    "A turbulent flow restrictor defined by area, discharge coefficient, and oil density.",
    category = "flow_paths",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_area",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Area",
                    UnitId::Area_SquareMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.00001"
                )
            ),
        ),
        (
            "p_flow_coefficient",
            const_item!(
                number = const_number!(
                    "Flow coefficient",
                    constraint = NumberConstraint::range(0.0, 1.0, true, true),
                    default = "0.67"
                )
            ),
        ),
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
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("turbulent_orifice.svg"), (32, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
