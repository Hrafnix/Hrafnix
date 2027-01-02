use super::simulation;
use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, built_in_component_definition,
};
use crate::definitions::icon_definition::icon_definition;
use crate::definitions::port_definition::port_definition;
use hrafnix_datastore::compile_time::NumberConstraint;
use hrafnix_datastore::{
    const_choice, const_choice_item, const_item, const_number, const_number_with_units,
};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};
use hrafnix_units::UnitId;

/// Registry key of this component version.
pub const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("signal", "steady_state_identifier", 1);

/// Version 1 definition of the Steady-state identifier component.
pub static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Steady-state identifier",
    "Outputs 1 when the input signal has reached steady state, otherwise 0.",
    category = "monitoring",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([
        (
            "p_estimation_method",
            const_item!(
                choice = const_choice!(
                    "Estimation method",
                    &[
                        const_choice_item!("rectangular_window", "Rectangular sliding window"),
                        const_choice_item!("variance_ratio", "Variance ratio test (F-test)"),
                        const_choice_item!(
                            "ewma",
                            "Exponentially weighted moving average (R-test)"
                        ),
                    ],
                    default = "rectangular_window"
                )
            ),
        ),
        (
            "p_tolerance",
            const_item!(
                number = const_number!(
                    "Tolerance",
                    constraint = NumberConstraint::min(0.0, false),
                    default = "1.0"
                )
            ),
        ),
        (
            "p_window_length",
            const_item!(
                number_with_units = const_number_with_units!(
                    "Window length",
                    UnitId::Time_Second,
                    constraint = NumberConstraint::min(0.0, false),
                    default = "0.1"
                )
            ),
        ),
        (
            "p_noise_std_dev",
            const_item!(
                number = const_number!(
                    "Noise standard deviation",
                    constraint = NumberConstraint::min(0.0, true),
                    default = "0.01"
                )
            ),
        ),
        (
            "p_filter_factor_1",
            const_item!(
                number = const_number!(
                    "Filter factor 1",
                    constraint = NumberConstraint::range(0.0, 1.0, false, true),
                    default = "0.1"
                )
            ),
        ),
        (
            "p_filter_factor_2",
            const_item!(
                number = const_number!(
                    "Filter factor 2",
                    constraint = NumberConstraint::range(0.0, 1.0, false, true),
                    default = "0.1"
                )
            ),
        ),
        (
            "p_filter_factor_3",
            const_item!(
                number = const_number!(
                    "Filter factor 3",
                    constraint = NumberConstraint::range(0.0, 1.0, false, true),
                    default = "0.1"
                )
            ),
        ),
    ]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!(include_str!("steady_state_identifier.svg"), (32, 32)),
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
