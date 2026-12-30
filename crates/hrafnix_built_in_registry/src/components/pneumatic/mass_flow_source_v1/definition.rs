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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("pneumatic", "mass_flow_source", 1);

/// Version 1 definition of the Mass flow source component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Mass flow source",
    "Imposes a configured mass flow and temperature on a pneumatic connection point.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_mass_flow_rate",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Mass flow rate",
                    UnitId::MassFlowRate_KilogramPerSecond,
                    default = "0.0"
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
        (
            "p_specific_heat_capacity",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Specific heat capacity",
                    UnitId::SpecificHeatCapacity_JoulePerKilogramKelvin,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "718.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("mass_flow_source.svg"), (32, 32)),
    [port_definition!(
        "pneumatic",
        "Connection",
        PortType::Power(PowerKind::Pneumatic, PortCausality::Q),
        (0, 16),
        true
    ),],
    create_component = simulation::create_component,
);
