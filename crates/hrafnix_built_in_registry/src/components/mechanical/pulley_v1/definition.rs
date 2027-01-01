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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "pulley", 1);

/// Version 1 definition of the Pulley component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Pulley",
    "Couples two translational mechanical attachment points through a pulley with viscous friction.",
    category = "transmissions",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_viscous_friction",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Viscous friction",
                    UnitId::LinearDamping_NewtonSecondPerMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "10.0"
                )
            ),
        ),
        (
            "p_mass",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Mass",
                    UnitId::Mass_Kilogram,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("pulley.svg"), (32, 32)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
