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
    builtin_component_key!("electric", "current_controller", 1);

/// Version 1 definition of the Current controller component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Current controller",
    "Controls current between two electric ports with configured voltage and current limits.",
    category = "control_and_conversion",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_resistance",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Resistance",
                    UnitId::Resistance_Ohm,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.01"
                )
            ),
        ),
        (
            "p_break_frequency",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Break frequency",
                    UnitId::AngularFrequency_RadianPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "10.0"
                )
            ),
        ),
        (
            "p_minimum_voltage",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Minimum voltage",
                    UnitId::Voltage_Volt,
                    default = "-1000.0"
                )
            ),
        ),
        (
            "p_maximum_voltage",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Maximum voltage",
                    UnitId::Voltage_Volt,
                    default = "1000.0"
                )
            ),
        ),
        (
            "p_minimum_current",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Minimum current",
                    UnitId::Current_Ampere,
                    default = "-100.0"
                )
            ),
        ),
        (
            "p_maximum_current",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Maximum current",
                    UnitId::Current_Ampere,
                    default = "100.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("current_controller.svg"), (32, 24)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (0, 12),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (32, 12),
            true
        ),
        port_definition!(
            "current_ref",
            "Current reference",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
    constraints = [
        crate::constraints::MIN_MAX_VOLTAGE,
        crate::constraints::MIN_MAX_CURRENT,
    ],
);
