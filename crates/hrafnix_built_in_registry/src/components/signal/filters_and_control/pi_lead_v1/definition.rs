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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "pi_lead", 1);

/// Version 1 definition of the PI-lead controller component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "PI-lead controller",
    "A proportional-integral controller with a lead compensator.",
    category = "filters_and_control",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_proportional_gain",
            const_item!(number = const_number!("Proportional gain", default = "1.0")),
        ),
        (
            "p_integral_gain",
            const_item!(number = const_number!("Integral gain", default = "1.0")),
        ),
        (
            "p_lead_frequency",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Lead frequency",
                    UnitId::AngularFrequency_RadianPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "10.0"
                )
            ),
        ),
        (
            "p_minimum_output",
            const_item!(number = const_number!("Minimum output", default = "-1.0")),
        ),
        (
            "p_maximum_output",
            const_item!(number = const_number!("Maximum output", default = "1.0")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("pi_lead.svg"), (32, 32)),
    [
        port_definition!(
            "yref",
            "Reference value",
            PortType::Input(SignalKind::Scalar),
            (0, 12),
            true
        ),
        port_definition!(
            "y",
            "Actual value",
            PortType::Input(SignalKind::Scalar),
            (0, 20),
            true
        ),
        port_definition!(
            "u",
            "Control signal",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
    constraints = [crate::constraints::MIN_MAX_OUTPUT],
);
