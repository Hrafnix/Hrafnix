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
    builtin_component_key!("mechanical", "mass_with_lever", 1);

/// Version 1 definition of the Mass with lever component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Mass with lever",
    "A translating mass coupled through a lever with two configured arm lengths.",
    category = "inertia",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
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
            "p_lever_arm_1",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Lever arm 1",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_lever_arm_2",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Lever arm 2",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("mass_with_lever.svg"), (32, 24)),
    [
        port_definition!(
            "a",
            "Left attachment",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
            (0, 12),
            true
        ),
        port_definition!(
            "b",
            "Right attachment",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::Q),
            (32, 12),
            true
        ),
    ],
    create_component = simulation::create_component,
);
