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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("electric", "pwm_dc_converter", 1);

/// Version 1 definition of the PWM DC converter component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "PWM DC converter",
    "Models an averaged PWM DC-to-DC converter controlled by a duty-cycle input.",
    category = "control_and_conversion",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_resistance_0",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Off-state resistance",
                    UnitId::Resistance_Ohm,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.01"
                )
            ),
        ),
        (
            "p_resistance_1",
            const_item!(
                number_with_units = const_number_with_units!(
                    "On-state resistance",
                    UnitId::Resistance_Ohm,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.01"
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
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("pwm_dc_converter.svg"), (32, 32)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (0, 16),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (32, 16),
            true
        ),
        port_definition!(
            "duty_cycle",
            "Duty cycle",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
        port_definition!(
            "voltage",
            "Voltage",
            PortType::Output(SignalKind::Scalar),
            (16, 32),
            false
        ),
    ],
    create_component = simulation::create_component,
    constraints = [crate::constraints::MIN_MAX_VOLTAGE],
);
