use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "time_delay", 1);

/// Version 1 definition of the Time delay component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Time delay",
    "Delays a scalar input signal by a configured time duration.",
    category = "timing_and_routing",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_delay_time",
        const_item!(
            number_with_units = const_number_with_units!(
                "Delay time",
                UnitId::Time_Second,
                constraint = NumberConstraint::min(0.0, true),
                default = "1.0"
            )
        ),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("time_delay.svg"), (32, 32)),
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
);
