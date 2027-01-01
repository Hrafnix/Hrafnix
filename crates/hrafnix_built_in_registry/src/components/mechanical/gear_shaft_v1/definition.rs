use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("mechanical", "gear_shaft", 1);

/// Version 1 definition of the Gear shaft component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Gear shaft",
    "A flexible geared shaft connecting two rotational mechanical attachment points.",
    category = "transmissions",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_gear_ratio",
            const_item!(
                number = const_number!(
                    "Gear ratio",
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_stiffness",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Stiffness",
                    UnitId::RotationalStiffness_NewtonMeterPerRadian,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1000.0"
                )
            ),
        ),
        (
            "p_numerical_damping",
            const_item!(
                number = const_number!(
                    "Numerical damping",
                    constraint = NumberConstraint::range(0.0, 1.0, true, false),
                    default = "0.1"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("gear_shaft.svg"), (40, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::C),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::RotationalMechanical, PortCausality::C),
            (40, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
