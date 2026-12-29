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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "constant", 1);

/// Version 1 definition of the Constant component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Constant",
    "Outputs a configured constant value.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_value",
        const_item!(number = const_number!("Value", default = "1.0")),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("constant.svg"), (32, 32)),
    [port_definition!(
        "output",
        "Output",
        PortType::Output(SignalKind::Scalar),
        (32, 16),
        false
    ),],
    create_component = simulation::create_component,
);
