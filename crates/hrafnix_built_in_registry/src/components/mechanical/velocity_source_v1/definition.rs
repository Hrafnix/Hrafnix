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
    builtin_component_key!("mechanical", "velocity_source", 1);

/// Version 1 definition of the Velocity source component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Velocity source",
    "Imposes a configured velocity on a translational mechanical attachment point.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_velocity",
        const_item!(
            number_with_units =
                const_number_with_units!("Velocity", UnitId::Speed_MeterPerSecond, default = "0.0")
        ),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("velocity_source.svg"), (32, 32)),
    [port_definition!(
        "mechanical",
        "Attachment",
        PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
        (0, 16),
        true
    ),],
    create_component = simulation::create_component,
);
