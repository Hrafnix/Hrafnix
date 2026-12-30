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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("electric", "capacitance", 1);

/// Version 1 definition of the Capacitance component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Capacitance",
    "A capacitor with configured capacitance and numerical damping.",
    category = "passive_elements",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_capacitance",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Capacitance",
                    UnitId::Capacitance_Farad,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.0001"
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
    icon_definition!(include_str!("capacitance.svg"), (32, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Electric, PortCausality::C),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Electric, PortCausality::C),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
