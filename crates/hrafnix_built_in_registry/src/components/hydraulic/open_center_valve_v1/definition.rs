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
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("hydraulic", "open_center_valve", 1);

/// Version 1 definition of the Open-center valve component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Open-center valve",
    "A six-port, three-position open-center hydraulic directional valve.",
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
            "p_spool_diameter",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Spool diameter",
                    UnitId::Length_Meter,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.01"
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
        (
            "p_natural_frequency",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Natural frequency",
                    UnitId::AngularFrequency_RadianPerSecond,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "100.0"
                )
            ),
        ),
        (
            "p_damping_ratio",
            const_item!(
                number = const_number!(
                    "Damping ratio",
                    constraint = NumberConstraint::min(0.0, true),
                    default = "1.0"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("open_center_valve.svg"), (96, 32)),
    [
        port_definition!(
            "p",
            "Supply port",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (40, 32),
            true
        ),
        port_definition!(
            "t",
            "Tank port",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (56, 32),
            true
        ),
        port_definition!(
            "c1",
            "Center port 1",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (48, 32),
            true
        ),
        port_definition!(
            "a",
            "Work port A",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (40, 0),
            true
        ),
        port_definition!(
            "b",
            "Work port B",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (56, 0),
            true
        ),
        port_definition!(
            "c2",
            "Center port 2",
            PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
            (48, 0),
            true
        ),
        port_definition!(
            "input",
            "Control signal",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            false
        ),
        port_definition!(
            "position",
            "Spool position",
            PortType::Output(SignalKind::Scalar),
            (96, 16),
            false
        ),
    ],
    create_component = simulation::create_component,
);
