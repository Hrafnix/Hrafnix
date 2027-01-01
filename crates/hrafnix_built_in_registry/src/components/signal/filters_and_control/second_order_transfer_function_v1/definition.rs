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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("signal", "second_order_transfer_function", 1);

/// Version 1 definition of the Second-order transfer function component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Second-order transfer function",
    "Filters a scalar input with a second-order transfer function.",
    category = "filters_and_control",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_a_2",
            const_item!(number = const_number!("s^2 numerator coefficient", default = "1.0")),
        ),
        (
            "p_a_1",
            const_item!(number = const_number!("s^1 numerator coefficient", default = "1.0")),
        ),
        (
            "p_a_0",
            const_item!(number = const_number!("s^0 numerator coefficient", default = "1.0")),
        ),
        (
            "p_b_2",
            const_item!(number = const_number!("s^2 denominator coefficient", default = "1.0")),
        ),
        (
            "p_b_1",
            const_item!(number = const_number!("s^1 denominator coefficient", default = "1.0")),
        ),
        (
            "p_b_0",
            const_item!(number = const_number!("s^0 denominator coefficient", default = "1.0")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("second_order_transfer_function.svg"), (32, 32)),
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
    constraints = [crate::constraints::SECOND_ORDER_DENOMINATOR],
);
