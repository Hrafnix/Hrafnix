use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "hp2_filter", 1);

/// Version 1 definition of the Second-order high-pass filter component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Second-order high-pass filter",
    "Filters a scalar input with a second-order high-pass filter.",
    category = "filters_and_control",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_break_frequency",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Break frequency",
                    UnitId::AngularFrequency_RadianPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1000.0"
                )
            ),
        ),
        (
            "p_damping_ratio",
            const_item!(
                number = const_number!(
                    "Damping ratio",
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.7"
                )
            ),
        ),
        (
            "p_upper_limit",
            const_item!(number = const_number!("Upper limit", default = "1.5e+300")),
        ),
        (
            "p_lower_limit",
            const_item!(number = const_number!("Lower limit", default = "-1.5e+300")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("hp2_filter.svg"), (32, 32)),
    [
        port_definition!(
            "input",
            "Input",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            true
        ),
        port_definition!(
            "output",
            "Output",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
    constraints = [crate::constraints::LOWER_UPPER_LIMITS],
);
