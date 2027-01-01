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
    builtin_component_key!("hydraulic", "over_center_valve", 1);

/// Version 1 definition of the Over-center valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Over-center valve",
    "Controls overrunning hydraulic loads using pilot pressure and a configured area ratio.",
    category = "valves",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_reference_pressure",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Reference pressure",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "2000000.0"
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
                    default = "0.01"
                )
            ),
        ),
        (
            "p_hysteresis_pressure",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Hysteresis pressure",
                    UnitId::Pressure_Pascal,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "100000.0"
                )
            ),
        ),
        (
            "p_nominal_flow",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Nominal flow",
                    UnitId::VolumeFlowRate_CubicMeterPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.001"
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
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("over_center_valve.svg"), (40, 40)),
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
            (40, 16),
            true
        ),
        port_definition!(
            "pilot",
            "Pilot port",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (16, 0),
            true
        ),
        port_definition!(
            "position",
            "Spool position",
            PortType::Output(SignalKind::Scalar),
            (24, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
);
