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
    builtin_component_key!("mechanical", "spring_with_slack", 1);

/// Version 1 definition of the Spring with slack component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Spring with slack",
    "A linear spring that becomes slack when its attachment points separate beyond the free length.",
    category = "springs",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_stiffness",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Stiffness",
                    UnitId::LinearStiffness_NewtonPerMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "100.0"
                )
            ),
        ),
        (
            "p_rest_length",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Unstretched length",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("spring_with_slack.svg"), (32, 16)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::C),
            (0, 8),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::TranslationalMechanical, PortCausality::C),
            (32, 8),
            true
        ),
    ],
    create_component = simulation::create_component,
);
