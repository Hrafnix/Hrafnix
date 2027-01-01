//! Ideal scalar signal-processing component definitions.
//!
//! The `signal` plugin provides scalar signal components: arithmetics, logic,
//! sources and sinks, filters and transfer functions, non-linearities, and a
//! PID controller. Ports carry scalar signals. Parameters use dimensionless
//! values unless they carry a physical unit such as time or frequency.
//! AND, OR, XOR, NOT, Counter, SR latch, and JK latch expose a Logical threshold
//! (`p_threshold`, default `0.5`).
//! AND, OR, XOR, NOT, Greater than, Less than, SR latch, and JK latch also expose
//! Logical high (`p_logical_high`, default `1.0`) and Logical low (`p_logical_low`,
//! default `0.0`) output levels constrained to `p_logical_low < p_logical_high`
//! (and `p_logical_low < p_threshold < p_logical_high` when `p_threshold` is present).
//! The intended logic convention is that only inputs strictly above the threshold are true.
//! Expression-variable schemas are empty; simulation state and results do not
//! belong in them. No dynamics are implemented in these static definitions.

/// Filters, transfer functions, and controllers.
pub mod filters_and_control;
/// Logical gates, comparators, counters, and latches.
pub mod logic;
/// Arithmetic and mathematical functions.
pub mod math;
/// Monitoring, logging, and simulation termination.
pub mod monitoring;
/// Nonlinear shaping, lookup tables, and noise injection.
pub mod signal_shaping;
/// Signal sources, waveforms, and simulation clocks.
pub mod sources;
/// Signal delays, sampling, and routing.
pub mod timing_and_routing;

// Keep the original flat Rust import paths available.
pub use filters_and_control::{
    first_order_transfer_function_v1, hp1_filter_v1, hp2_filter_v1, integrator_v1, lp1_filter_v1,
    lp2_filter_v1, pi_lead_v1, pid_v1, second_order_transfer_function_v1,
};
pub use logic::{
    and_v1, counter_v1, greater_than_v1, jk_latch_v1, less_than_v1, not_v1, or_v1, sr_latch_v1,
    xor_v1,
};
pub use math::{
    absolute_value_v1, acos_v1, add_v1, asin_v1, atan_v1, atan2_v1, ceil_v1, cos_v1, cosh_v1,
    divide_v1, exp_v1, floor_v1, gain_v1, log_v1, log10_v1, max_v1, min_v1, multiply_v1, power_v1,
    round_v1, sign_v1, sin_v1, sinh_v1, square_root_v1, square_v1, subtract_v1, sum_v1, tan_v1,
    tanh_v1,
};
pub use monitoring::{logger_v1, sink_v1, steady_state_identifier_v1, stop_simulation_v1};
pub use signal_shaping::{
    additive_noise_v1, dead_zone_v1, hysteresis_v1, lookup_table_1d_v1, lookup_table_2d_v1,
    lookup_table_3d_v1, rate_limiter_v1, saturation_v1,
};
pub use sources::{
    constant_v1, noise_generator_v1, pulse_v1, pulse_wave_v1, ramp_v1, sine_wave_v1, soft_step_v1,
    square_wave_v1, staircase_v1, step_exponential_delay_v1, step_v1, time_v1, timestep_v1,
};
pub use timing_and_routing::{
    dual_route_v1, quad_route_v1, sample_and_hold_v1, time_delay_v1, triple_route_v1,
    unit_delay_v1, variable_time_delay_v1,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::PortDefinition;
    use hrafnix_datastore::compile_time::ItemCompileTime;
    use hrafnix_domain::connections::can_connect;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};

    #[test]
    fn signal_definitions_use_scalar_signal_ports() {
        let mut count = 0;
        for definition in crate::registry::definitions() {
            if definition.key().plugin().as_str() != "signal" {
                continue;
            }
            count += 1;
            assert_eq!(definition.minimum_version(), MinimumVersion::new(0, 1));
            assert_eq!(definition.variables().count(), 0);
            for port in definition.ports() {
                assert!(matches!(
                    port.port_type(),
                    PortType::Input(SignalKind::Scalar)
                        | PortType::Output(SignalKind::Scalar)
                        | PortType::InputMulti(SignalKind::Scalar)
                ));
                let location = port.gui_metadata().location();
                assert!(location.x() <= 32);
                assert!(location.y() <= 32);
            }
            let key: BuiltinComponentKey = definition.key().into();
            assert!(std::ptr::eq(
                crate::registry::get(&key).unwrap(),
                definition
            ));
        }
        assert_eq!(count, 79);
    }

    #[test]
    fn signal_ports_connect_across_components() {
        let time_output = time_v1::DEFINITION.ports()[0].port_type();
        let add_input = add_v1::DEFINITION.ports()[0].port_type();
        assert!(can_connect(time_output, add_input));
        assert!(can_connect(add_input, time_output));
        assert!(can_connect(
            add_v1::DEFINITION.ports()[2].port_type(),
            integrator_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(can_connect(
            sum_v1::DEFINITION.ports()[0].port_type(),
            sum_v1::DEFINITION.ports()[1].port_type()
        ));
        assert!(!can_connect(
            crate::components::mechanical::mass_v1::DEFINITION.ports()[0].port_type(),
            add_v1::DEFINITION.ports()[0].port_type()
        ));
    }

    #[test]
    fn sources_have_only_outputs_and_sinks_only_inputs() {
        for definition in [
            &constant_v1::DEFINITION,
            &step_v1::DEFINITION,
            &ramp_v1::DEFINITION,
            &pulse_v1::DEFINITION,
            &sine_wave_v1::DEFINITION,
            &square_wave_v1::DEFINITION,
            &time_v1::DEFINITION,
        ] {
            let [output] = definition.ports() else {
                panic!("signal sources should have exactly one port");
            };
            assert_eq!(output.port_type(), PortType::Output(SignalKind::Scalar));
            assert!(!output.required());
        }
        let [input] = sink_v1::DEFINITION.ports() else {
            panic!("the sink should have exactly one port");
        };
        assert_eq!(input.port_type(), PortType::InputMulti(SignalKind::Scalar));
        assert!(!input.required());
    }

    #[test]
    fn two_input_arithmetics_have_two_inputs_and_one_output() {
        for definition in [
            &add_v1::DEFINITION,
            &multiply_v1::DEFINITION,
            &divide_v1::DEFINITION,
        ] {
            let [first, second, output] = definition.ports() else {
                panic!("two-input components should have three ports");
            };
            assert_eq!(first.id(), "in1");
            assert_eq!(second.id(), "in2");
            assert_eq!(output.id(), "output");
            assert!(first.required());
            assert!(second.required());
            assert!(!output.required());
        }
        let [sum_inputs, subtract_inputs, output] = subtract_v1::DEFINITION.ports() else {
            panic!("subtract should have three ports");
        };
        assert_eq!(sum_inputs.id(), "insum");
        assert_eq!(subtract_inputs.id(), "insub");
        assert_eq!(output.id(), "output");
        assert!(matches!(
            sum_inputs.port_type(),
            PortType::InputMulti(SignalKind::Scalar)
        ));
        assert!(matches!(
            subtract_inputs.port_type(),
            PortType::InputMulti(SignalKind::Scalar)
        ));
    }

    #[test]
    fn pid_controller_exposes_its_full_interface() {
        let definition = &pid_v1::DEFINITION;
        assert_eq!(
            definition
                .ports()
                .iter()
                .map(PortDefinition::id)
                .collect::<Vec<_>>(),
            ["yref", "y", "dy", "u", "ierr", "ui"]
        );
        assert_eq!(definition.parameters().count(), 5);
        let parameters = definition.parameters();
        let ItemCompileTime::Number(gain) = parameters.get("p_proportional_gain").unwrap() else {
            panic!("gains are dimensionless");
        };
        assert_eq!(gain.description(), "Proportional gain");
        assert_eq!(gain.default_value(), "1.0");
    }

    #[test]
    fn wave_sources_carry_typed_time_and_frequency_parameters() {
        use hrafnix_units::UnitId;
        for (definition, name, unit) in [
            (
                &sine_wave_v1::DEFINITION,
                "p_frequency",
                UnitId::Frequency_Hertz,
            ),
            (
                &square_wave_v1::DEFINITION,
                "p_frequency",
                UnitId::Frequency_Hertz,
            ),
            (&step_v1::DEFINITION, "p_step_time", UnitId::Time_Second),
            (&ramp_v1::DEFINITION, "p_start_time", UnitId::Time_Second),
            (&pulse_v1::DEFINITION, "p_stop_time", UnitId::Time_Second),
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(quantity) = parameters.get(name).unwrap() else {
                panic!("{name} must carry units");
            };
            assert_eq!(quantity.preferred_units(), unit);
        }
        assert_eq!(
            builtin_component_key!("signal", "sine_wave", 1),
            sine_wave_v1::KEY
        );
    }

    #[test]
    fn filter_and_lead_frequencies_use_angular_frequency() {
        use hrafnix_units::UnitId;
        for (definition, name, default) in [
            (&hp1_filter_v1::DEFINITION, "p_break_frequency", "1000.0"),
            (&hp2_filter_v1::DEFINITION, "p_break_frequency", "1000.0"),
            (&lp1_filter_v1::DEFINITION, "p_break_frequency", "1000.0"),
            (&lp2_filter_v1::DEFINITION, "p_break_frequency", "1000.0"),
            (&pi_lead_v1::DEFINITION, "p_lead_frequency", "10.0"),
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(frequency) = parameters.get(name).unwrap() else {
                panic!("{name} must carry units");
            };
            assert_eq!(
                frequency.preferred_units(),
                UnitId::AngularFrequency_RadianPerSecond
            );
            assert_eq!(frequency.default_value(), default);
        }
    }

    #[test]
    fn lookup_table_1d_requires_increasing_x() {
        use hrafnix_datastore::editable::ItemEditable;
        use hrafnix_datastore::frozen::ParameterObjectFrozen;
        use hrafnix_expression_engine::prelude::{ExpressionEngine, ParameterObjectInputData};

        let definition = &lookup_table_1d_v1::DEFINITION;
        for (x, accepted) in [("2.0", true), ("1.0", false), ("-1.0", false)] {
            let mut parameters =
                ParameterObjectFrozen::new(definition.parameters().into_definition()).thaw();
            parameters
                .edit_item("p_table", |item| {
                    let ItemEditable::Table(table) = item else {
                        panic!("expected a table");
                    };
                    table.set_cell(0, "x", "1.0").unwrap();
                    table.set_cell(1, "x", x).unwrap();
                    Ok(())
                })
                .unwrap();
            let (_, messages) = ExpressionEngine::new()
                .evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
            assert_eq!(messages.has_errors(), !accepted, "second x = {x}");
            if accepted {
                assert!(messages.is_empty(), "second x = {x}: {messages:?}");
            }
        }
    }
}
