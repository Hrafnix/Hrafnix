//! Ideal scalar signal-processing component definitions.
//!
//! The `signal` plugin provides scalar signal components: arithmetics, logic,
//! sources and sinks, filters and transfer functions, non-linearities, and a
//! PID controller. Ports carry scalar signals. Parameters use dimensionless
//! values unless they carry a physical unit such as time or frequency.
//! AND, OR, XOR, NOT, and Counter expose a Logical threshold (`p_threshold`, default `0.5`).
//! The intended logic convention is that only inputs strictly above the threshold are true.
//! Expression-variable schemas are empty; simulation state and results do not
//! belong in them. No dynamics are implemented in these static definitions.

/// Built-in `absolute_value_v1` signal component.
pub mod absolute_value_v1;
/// Built-in `acos_v1` signal component.
pub mod acos_v1;
/// Built-in `add_v1` signal component.
pub mod add_v1;
/// Built-in `additive_noise_v1` signal component.
pub mod additive_noise_v1;
/// Built-in `and_v1` signal component.
pub mod and_v1;
/// Built-in `asin_v1` signal component.
pub mod asin_v1;
/// Built-in `atan2_v1` signal component.
pub mod atan2_v1;
/// Built-in `atan_v1` signal component.
pub mod atan_v1;
/// Built-in `ceil_v1` signal component.
pub mod ceil_v1;
/// Built-in `constant_v1` signal component.
pub mod constant_v1;
/// Built-in `cos_v1` signal component.
pub mod cos_v1;
/// Built-in `cosh_v1` signal component.
pub mod cosh_v1;
/// Built-in `counter_v1` signal component.
pub mod counter_v1;
/// Built-in `dead_zone_v1` signal component.
pub mod dead_zone_v1;
/// Built-in `divide_v1` signal component.
pub mod divide_v1;
/// Built-in `dual_route_v1` signal component.
pub mod dual_route_v1;
/// Built-in `exp_v1` signal component.
pub mod exp_v1;
/// Built-in `first_order_transfer_function_v1` signal component.
pub mod first_order_transfer_function_v1;
/// Built-in `floor_v1` signal component.
pub mod floor_v1;
/// Built-in `gain_v1` signal component.
pub mod gain_v1;
/// Built-in `greater_than_v1` signal component.
pub mod greater_than_v1;
/// Built-in `hp1_filter_v1` signal component.
pub mod hp1_filter_v1;
/// Built-in `hp2_filter_v1` signal component.
pub mod hp2_filter_v1;
/// Built-in `hysteresis_v1` signal component.
pub mod hysteresis_v1;
/// Built-in `integrator_v1` signal component.
pub mod integrator_v1;
/// Built-in `jk_latch_v1` signal component.
pub mod jk_latch_v1;
/// Built-in `log10_v1` signal component.
pub mod log10_v1;
/// Built-in `log_v1` signal component.
pub mod log_v1;
/// Built-in `logger_v1` signal component.
pub mod logger_v1;
/// Built-in `lookup_table_1d_v1` signal component.
pub mod lookup_table_1d_v1;
/// Built-in `lookup_table_2d_v1` signal component.
pub mod lookup_table_2d_v1;
/// Built-in `lookup_table_3d_v1` signal component.
pub mod lookup_table_3d_v1;
/// Built-in `lp1_filter_v1` signal component.
pub mod lp1_filter_v1;
/// Built-in `lp2_filter_v1` signal component.
pub mod lp2_filter_v1;
/// Built-in `max_v1` signal component.
pub mod max_v1;
/// Built-in `min_v1` signal component.
pub mod min_v1;
/// Built-in `multiply_v1` signal component.
pub mod multiply_v1;
/// Built-in `noise_generator_v1` signal component.
pub mod noise_generator_v1;
/// Built-in `not_v1` signal component.
pub mod not_v1;
/// Built-in `or_v1` signal component.
pub mod or_v1;
/// Built-in `pi_lead_v1` signal component.
pub mod pi_lead_v1;
/// Built-in `pid_v1` signal component.
pub mod pid_v1;
/// Built-in `power_v1` signal component.
pub mod power_v1;
/// Built-in `pulse_v1` signal component.
pub mod pulse_v1;
/// Built-in `pulse_wave_v1` signal component.
pub mod pulse_wave_v1;
/// Built-in `quad_route_v1` signal component.
pub mod quad_route_v1;
/// Built-in `ramp_v1` signal component.
pub mod ramp_v1;
/// Built-in `rate_limiter_v1` signal component.
pub mod rate_limiter_v1;
/// Built-in `round_v1` signal component.
pub mod round_v1;
/// Built-in `sample_and_hold_v1` signal component.
pub mod sample_and_hold_v1;
/// Built-in `saturation_v1` signal component.
pub mod saturation_v1;
/// Built-in `second_order_transfer_function_v1` signal component.
pub mod second_order_transfer_function_v1;
/// Built-in `sign_v1` signal component.
pub mod sign_v1;
/// Built-in `sin_v1` signal component.
pub mod sin_v1;
/// Built-in `sine_wave_v1` signal component.
pub mod sine_wave_v1;
/// Built-in `sinh_v1` signal component.
pub mod sinh_v1;
/// Built-in `sink_v1` signal component.
pub mod sink_v1;
/// Built-in `smaller_than_v1` signal component.
pub mod smaller_than_v1;
/// Built-in `soft_step_v1` signal component.
pub mod soft_step_v1;
/// Built-in `square_root_v1` signal component.
pub mod square_root_v1;
/// Built-in `square_v1` signal component.
pub mod square_v1;
/// Built-in `square_wave_v1` signal component.
pub mod square_wave_v1;
/// Built-in `sr_latch_v1` signal component.
pub mod sr_latch_v1;
/// Built-in `staircase_v1` signal component.
pub mod staircase_v1;
/// Built-in `steady_state_identifier_v1` signal component.
pub mod steady_state_identifier_v1;
/// Built-in `step_exponential_delay_v1` signal component.
pub mod step_exponential_delay_v1;
/// Built-in `step_v1` signal component.
pub mod step_v1;
/// Built-in `stop_simulation_v1` signal component.
pub mod stop_simulation_v1;
/// Built-in `subtract_v1` signal component.
pub mod subtract_v1;
/// Built-in `sum_v1` signal component.
pub mod sum_v1;
/// Built-in `tan_v1` signal component.
pub mod tan_v1;
/// Built-in `tanh_v1` signal component.
pub mod tanh_v1;
/// Built-in `time_delay_v1` signal component.
pub mod time_delay_v1;
/// Built-in `time_v1` signal component.
pub mod time_v1;
/// Built-in `timestep_v1` signal component.
pub mod timestep_v1;
/// Built-in `triple_route_v1` signal component.
pub mod triple_route_v1;
/// Built-in `unit_delay_v1` signal component.
pub mod unit_delay_v1;
/// Built-in `variable_time_delay_v1` signal component.
pub mod variable_time_delay_v1;
/// Built-in `xor_v1` signal component.
pub mod xor_v1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PortDefinition;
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
            crate::mechanical::mass_v1::DEFINITION.ports()[0].port_type(),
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
            let result = ExpressionEngine::new()
                .evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
            assert_eq!(result.is_ok(), accepted, "second x = {x}");
        }
    }
}
