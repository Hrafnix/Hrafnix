use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "pid", 1);

/// Version 1 definition of the PID controller component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "PID controller",
    "Computes a PID control signal from reference and actual values.",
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
            "p_derivative_gain",
            const_item!(number = const_number!("Derivative gain", default = "1.0")),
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
    icon_definition!(include_str!("pid.svg"), (32, 32)),
    [
        port_definition!(
            "yref",
            "Reference value",
            PortType::Input(SignalKind::Scalar),
            (0, 8),
            true
        ),
        port_definition!(
            "y",
            "Actual value",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            true
        ),
        port_definition!(
            "dy",
            "Derivative",
            PortType::Input(SignalKind::Scalar),
            (0, 24),
            true
        ),
        port_definition!(
            "u",
            "Control signal",
            PortType::Output(SignalKind::Scalar),
            (32, 8),
            false
        ),
        port_definition!(
            "ierr",
            "Limited error",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
        port_definition!(
            "ui",
            "Integral control signal",
            PortType::Output(SignalKind::Scalar),
            (32, 24),
            false
        ),
    ],
    create_component = simulation::create_component,
    search_terms = ["palette_search_proportional_integral_derivative"],
    constraints = [crate::constraints::MIN_MAX_OUTPUT],
);
