use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("electric", "variable_resistor", 1);

/// Version 1 definition of the Variable resistor component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Variable resistor",
    "A resistor whose conductance is controlled by a scalar input signal.",
    category = "passive_elements",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("variable_resistor.svg"), (32, 24)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (0, 12),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Electric, PortCausality::Q),
            (32, 12),
            true
        ),
        port_definition!(
            "conductance",
            "Conductance",
            PortType::Input(SignalKind::Scalar),
            (16, 0),
            false
        ),
    ],
    create_component = simulation::create_component,
);
