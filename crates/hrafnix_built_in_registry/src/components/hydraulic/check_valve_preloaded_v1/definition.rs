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
    builtin_component_key!("hydraulic", "check_valve_preloaded", 1);

/// Version 1 definition of the Pre-loaded check valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Pre-loaded check valve",
    "A check valve that opens only when the differential pressure exceeds the cracking pressure.",
    category = "valves",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_restrictor_coefficient",
            const_item!(
                number = const_number!(
                    "Restrictor coefficient",
                    constraint = NumberConstraint::min(0.0, true),
                    default = "5.0e-7"
                )
            ),
        ),
        (
            "p_cracking_pressure",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Cracking pressure",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "100000.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("check_valve_preloaded.svg"), (32, 16)),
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
