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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("electric", "battery", 1);

/// Version 1 definition of the Battery component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Battery",
    "A battery with nominal voltage, capacity, and state-of-charge reporting.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_conductance",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Conductance",
                    UnitId::Conductance_Siemens,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1000.0"
                )
            ),
        ),
        (
            "p_nominal_voltage",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Nominal voltage",
                    UnitId::Voltage_Volt,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "12.0"
                )
            ),
        ),
        (
            "p_capacity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Capacity",
                    UnitId::ElectricCharge_AmpereHour,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "41.0"
                )
            ),
        ),
        (
            "p_discharge_exponent",
            const_item!(number = const_number!("Discharge exponent", default = "0.1")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("battery.svg"), (32, 24)),
    [
        port_definition!(
            "electric",
            "Connection",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (0, 12),
            true
        ),
        port_definition!(
            "soc",
            "State of charge",
            PortType::Output(SignalKind::Scalar),
            (32, 8),
            false
        ),
        port_definition!(
            "voltage",
            "Battery voltage",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
);
