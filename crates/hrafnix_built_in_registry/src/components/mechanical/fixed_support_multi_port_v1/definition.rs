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
    builtin_component_key!("mechanical", "fixed_support_multi_port", 1);

/// Version 1 definition of the Multi-port fixed support component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Multi-port fixed support",
    "A stationary boundary for multiple translational mechanical connections.",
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
    icon_definition!(include_str!("fixed_support_multi_port.svg"), (24, 16)),
    [port_definition!(
        "mechanical",
        "Attachment",
        PortType::PowerMulti(PowerKind::TranslationalMechanical, PortCausality::Q),
        (24, 8),
        true
    ),],
    create_component = simulation::create_component,
);
