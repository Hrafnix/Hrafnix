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
    builtin_component_key!("hydraulic", "pilot_controlled_check_valve", 1);

/// Version 1 definition of the Pilot-controlled check valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Pilot-controlled check valve",
    "A check valve that can be opened in reverse flow by a hydraulic pilot signal.",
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
            "p_pilot_ratio",
            const_item!(
                number = const_number!(
                    "Pilot area ratio",
                    constraint = NumberConstraint::min(0.0, false),
                    default = "4.0"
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
    icon_definition!(include_str!("pilot_controlled_check_valve.svg"), (32, 32)),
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
            "pilot",
            "Pilot port",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (16, 32),
            true
        ),
    ],
    create_component = simulation::create_component,
);
