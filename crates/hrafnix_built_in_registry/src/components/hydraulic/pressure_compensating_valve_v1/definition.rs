use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("hydraulic", "pressure_compensating_valve", 1);

/// Version 1 definition of the Pressure compensating valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Pressure compensating valve",
    "Maintains a constant pressure differential across a hydraulic orifice.",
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
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("pressure_compensating_valve.svg"), (32, 40)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (0, 20),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (32, 20),
            true
        ),
        port_definition!(
            "open",
            "Opening pilot",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (12, 40),
            true
        ),
        port_definition!(
            "close",
            "Closing pilot",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (16, 0),
            true
        ),
        port_definition!(
            "position",
            "Spool position",
            PortType::Output(SignalKind::Scalar),
            (20, 40),
            false
        ),
    ],
    create_component = simulation::create_component,
);
