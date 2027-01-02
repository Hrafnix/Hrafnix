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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("signal", "step_exponential_delay", 1);

/// Version 1 definition of the Step with exponential delay component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Step with exponential delay",
    "At the step time, the output jumps by the amplitude, then decays exponentially back to the base value.",
    category = "sources",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_base_value",
            const_item!(number = const_number!("Base value", default = "0.0")),
        ),
        (
            "p_amplitude",
            const_item!(number = const_number!("Amplitude", default = "1.0")),
        ),
        (
            "p_time_constant",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Time constant",
                    UnitId::Time_Second,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_step_time",
            const_item!(
                number_with_units =
                    const_number_with_units!("Step time", UnitId::Time_Second, default = "1.0")
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("step_exponential_delay.svg"), (32, 32)),
    [port_definition!(
        "output",
        "Output",
        PortType::Output(SignalKind::Scalar),
        (32, 16),
        false
    ),],
    create_component = simulation::create_component,
);
