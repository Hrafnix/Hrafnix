use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{
    const_choice, const_choice_item, const_file, const_item, const_map, const_map_item,
    const_number_with_units, const_string,
};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key, store_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "logger", 1);

/// Version 1 definition of the Signal logger component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Signal logger",
    "Logs connected input signals to a file at the configured interval.",
    category = "monitoring",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_output_file",
            const_item!(file = const_file!("Output log file", "*.csv", false, default = "\"\"")),
        ),
        (
            "p_file_type",
            const_item!(
                choice = const_choice!(
                    "File type",
                    &[
                        const_choice_item!("plain_column_wise_csv", "Plain column-wise CSV"),
                        const_choice_item!("plain_row_wise_csv", "Plain row-wise CSV"),
                    ],
                    default = "plain_column_wise_csv"
                )
            ),
        ),
        (
            "p_logging_interval",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Logging interval",
                    UnitId::Time_Second,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.0"
                )
            ),
        ),
        (
            "p_variables",
            const_item!(
                map = const_map!(
                    "Logged variables",
                    &[
                        (
                            store_key!("name"),
                            const_map_item!(string = const_string!("Variable name"))
                        ),
                        (
                            store_key!("alias"),
                            const_map_item!(string = const_string!("Variable alias"))
                        ),
                        (
                            store_key!("unit"),
                            const_map_item!(string = const_string!("Variable unit"))
                        ),
                    ]
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("logger.svg"), (32, 32)),
    [port_definition!(
        "input",
        "Input",
        PortType::InputMulti(SignalKind::Scalar),
        (0, 16),
        false
    ),],
    create_component = simulation::create_component,
);
