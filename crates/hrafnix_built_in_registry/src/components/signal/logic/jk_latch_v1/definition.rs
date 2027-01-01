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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "jk_latch", 1);

/// Version 1 definition of the JK latch component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "JK latch",
    "A JK latch with set and reset inputs and complementary outputs.",
    category = "logic",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_threshold",
            const_item!(number = const_number!("Logical threshold", default = "0.5")),
        ),
        (
            "p_logical_high",
            const_item!(number = const_number!("Logical high", default = "1.0")),
        ),
        (
            "p_logical_low",
            const_item!(number = const_number!("Logical low", default = "0.0")),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("jk_latch.svg"), (32, 32)),
    [
        port_definition!(
            "j",
            "Set condition",
            PortType::Input(SignalKind::Scalar),
            (0, 12),
            true
        ),
        port_definition!(
            "k",
            "Reset condition",
            PortType::Input(SignalKind::Scalar),
            (0, 20),
            true
        ),
        port_definition!(
            "output",
            "State",
            PortType::Output(SignalKind::Scalar),
            (32, 12),
            false
        ),
        port_definition!(
            "inverted_output",
            "Complementary state",
            PortType::Output(SignalKind::Scalar),
            (32, 20),
            false
        ),
    ],
    create_component = simulation::create_component,
    constraints = [
        crate::constraints::LOGICAL_LEVELS,
        crate::constraints::LOGICAL_LOW_BELOW_THRESHOLD,
        crate::constraints::LOGICAL_THRESHOLD_BELOW_HIGH,
    ],
);
