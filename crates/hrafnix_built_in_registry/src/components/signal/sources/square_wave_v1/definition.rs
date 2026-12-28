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
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "square_wave", 1);

/// Version 1 definition of the Square wave component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Square wave",
    "Outputs a square wave with the configured base value, amplitude, and frequency.",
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
            "p_frequency",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Frequency",
                    UnitId::Frequency_Hertz,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_start_time",
            const_item!(
                number_with_units =
                    const_number_with_units!("Start time", UnitId::Time_Second, default = "0.0")
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("square_wave.svg"), (32, 32)),
    [port_definition!(
        "output",
        "Output",
        PortType::Output(SignalKind::Scalar),
        (32, 16),
        false
    ),],
    create_component = simulation::create_component,
);
