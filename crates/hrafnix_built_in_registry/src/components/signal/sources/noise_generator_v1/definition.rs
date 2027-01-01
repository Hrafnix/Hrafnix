use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_integer, const_item, const_number};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "noise_generator", 1);

/// Version 1 definition of the Noise generator component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Noise generator",
    "Outputs a random scalar noise signal with configured mean and standard deviation.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_seed",
            const_item!(integer = const_integer!("Random seed")),
        ),
        (
            "p_mean",
            const_item!(number = const_number!("Mean", default = "0.0")),
        ),
        (
            "p_standard_deviation",
            const_item!(
                number = const_number!(
                    "Standard deviation",
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("noise_generator.svg"), (32, 32)),
    [port_definition!(
        "output",
        "Output",
        PortType::Output(SignalKind::Scalar),
        (32, 16),
        false
    ),],
    create_component = simulation::create_component,
);
