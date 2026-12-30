use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("electric", "voltage_source_multi_port", 1);

/// Version 1 definition of the Multi-port voltage source component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Multi-port voltage source",
    "Imposes a configured voltage on multiple electric connections.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_voltage",
        const_item!(
            number_with_units =
                const_number_with_units!("Voltage", UnitId::Voltage_Volt, default = "12.0")
        ),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("voltage_source_multi_port.svg"), (16, 32)),
    [port_definition!(
        "electric",
        "Connection",
        PortType::PowerMulti(PowerKind::Electric, PortCausality::C),
        (8, 0),
        true
    ),],
    create_component = simulation::create_component,
);
