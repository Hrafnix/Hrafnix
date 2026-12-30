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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "fixed_support", 1);

/// Version 1 definition of a stationary translational support.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Fixed support",
    "A stationary boundary for translational mechanical motion.",
    category = "connections_and_boundaries",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_position",
        const_item!(
            number_with_units =
                const_number_with_units!("Fixed position", UnitId::Length_Meter, default = "0.0")
        ),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("fixed_support.svg"), (24, 16)),
    [port_definition!(
        "mechanical",
        "Attachment",
        PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
        (24, 8),
        true
    )],
    create_component = simulation::create_component,
);
