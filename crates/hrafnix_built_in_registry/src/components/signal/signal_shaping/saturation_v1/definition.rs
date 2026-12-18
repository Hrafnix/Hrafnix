use crate::definitions::built_in_component_definition::BuiltInComponentDefinition;
use crate::definitions::built_in_component_definition::built_in_component_definition;
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "saturation", 1);

/// Version 1 definition of the Saturation component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Saturation",
    "Limits a scalar input to the configured upper and lower limits.",
    category = "signal_shaping",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_upper_limit",
            const_item!(number = const_number!("Upper limit", default = "1.0")),
        ),
        (
            "p_lower_limit",
            const_item!(number = const_number!("Lower limit", default = "-1.0")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("saturation.svg"), (32, 32)),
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
    check_constraints = crate::constraints::check_lower_upper_limits,
);
