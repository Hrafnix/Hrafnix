use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::{const_item, const_number, const_table};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key, store_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("signal", "lookup_table_2d", 1);

/// Version 1 definition of the 2D lookup table component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "2D lookup table",
    "Interpolates a scalar output from a two-dimensional lookup table.",
    category = "signal_shaping",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([(
        "p_table",
        const_item!(
            table = const_table!(
                "Lookup table",
                &[
                    (store_key!("x"), const_number!("X")),
                    (store_key!("y"), const_number!("Y")),
                    (store_key!("z"), const_number!("Z"))
                ],
                default = &[
                    &["0.0", "0.0", "0.0"],
                    &["0.0", "1.0", "0.5"],
                    &["1.0", "0.0", "0.5"],
                    &["1.0", "1.0", "1.0"],
                ]
            )
        ),
    ),]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("lookup_table_2d.svg"), (32, 32)),
    [
        port_definition!(
            "in1",
            "First input",
            PortType::Input(SignalKind::Scalar),
            (0, 12),
            true
        ),
        port_definition!(
            "in2",
            "Second input",
            PortType::Input(SignalKind::Scalar),
            (0, 20),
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
    check_constraints = crate::constraints::check_lookup_table_2d_grid,
);
