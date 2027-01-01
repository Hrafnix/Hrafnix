use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{const_item, const_number, const_number_with_units};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey = builtin_component_key!("hydraulic", "poppet_valve_22", 1);

/// Version 1 definition of the 2/2 poppet valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "2/2 poppet valve",
    "A spring-loaded hydraulic cartridge poppet valve with a control port.",
    category = "valves",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_flow_coefficient",
            const_item!(
                number = const_number!(
                    "Flow coefficient",
                    constraint = NumberConstraint::range(0.0, 1.0, true, true),
                    default = "0.67"
                )
            ),
        ),
        (
            "p_oil_density",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Oil density",
                    UnitId::Density_KilogramPerCubicMeter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "870.0"
                )
            ),
        ),
        (
            "p_poppet_diameter",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Poppet diameter",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.02"
                )
            ),
        ),
        (
            "p_stiffness",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Stiffness",
                    UnitId::LinearStiffness_NewtonPerMeter,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1000.0"
                )
            ),
        ),
        (
            "p_preload_force",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Preload force",
                    UnitId::Force_Newton,
                    constraint = NumberConstraint::min(0.0, true),
                    default = "50.0"
                )
            ),
        ),
        (
            "p_maximum_opening",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Maximum opening",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.01"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("poppet_valve_22.svg"), (32, 56)),
    [
        port_definition!(
            "a",
            "Left end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (0, 36),
            true
        ),
        port_definition!(
            "b",
            "Right end",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (32, 36),
            true
        ),
        port_definition!(
            "control",
            "Control port",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (16, 0),
            true
        ),
        port_definition!(
            "position",
            "Spool position",
            PortType::Output(SignalKind::Scalar),
            (16, 56),
            false
        ),
    ],
    create_component = simulation::create_component,
);
