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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("pneumatic", "pt_source", 1);

/// Version 1 definition of the Pressure-temperature source component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Pressure-temperature source",
    "Imposes a configured pressure and temperature on a pneumatic connection point.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_pressure",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Pressure",
                    UnitId::Pressure_Pascal,
                    default = "100000.0"
                )
            ),
        ),
        (
            "p_temperature",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Temperature",
                    UnitId::Temperature_Kelvin,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "273.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("pt_source.svg"), (32, 32)),
    [port_definition!(
        "pneumatic",
        "Connection",
        PortType::Power(PowerKind::Pneumatic, PortCausality::C),
        (0, 16),
        true
    ),],
    create_component = simulation::create_component,
);
