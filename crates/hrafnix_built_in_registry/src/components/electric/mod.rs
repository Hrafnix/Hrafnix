//! Ideal electric component definitions.
//!
//! The `electric` plugin provides ideal electric components: resistors,
//! capacitors, inductances, batteries, sources, ground, machines, sensors, and
//! a switch. Their power ports carry electric voltage and current. Parameters
//! use SI units. Expression-variable schemas are empty; simulation state and
//! results do not belong in them. No dynamics are implemented in these static
//! definitions.

/// An AC machine converting between domains.
pub mod ac_machine_v1;
/// A battery with state-of-charge reporting.
pub mod battery_v1;
/// A multi-port capacitor.
pub mod capacitance_multi_port_v1;
/// A capacitor.
pub mod capacitance_v1;
/// Controls current between two electric ports.
pub mod current_controller_v1;
/// Measures the current through a point.
pub mod current_sensor_v1;
/// Imposes a configured current on a point.
pub mod current_source_v1;
/// The electric reference potential.
pub mod ground_v1;
/// An inductor.
pub mod inductance_v1;
/// An electric motor with an integrated gearbox.
pub mod motor_gear_v1;
/// An electric motor converting between domains.
pub mod motor_v1;
/// Measures voltage and current at an electric connection point.
pub mod node_sensor_v1;
/// An averaged PWM DC-to-DC converter.
pub mod pwm_dc_converter_v1;
/// A resistor.
pub mod resistor_v1;
/// Connects or disconnects two ports under control.
pub mod switch_v1;
/// A resistor whose conductance is controlled by a scalar signal.
pub mod variable_resistor_v1;
/// Measures the voltage at a point.
pub mod voltage_sensor_v1;
/// Imposes a configured voltage on multiple connections.
pub mod voltage_source_multi_port_v1;
/// Imposes a configured voltage on a point.
pub mod voltage_source_v1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::PortDefinition;
    use hrafnix_datastore::compile_time::ItemCompileTime;
    use hrafnix_domain::connections::can_connect;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};
    use hrafnix_units::UnitId;

    #[test]
    fn electric_definitions_are_registered_with_typed_ports() {
        for (definition, key, port_ids) in [
            (
                &ac_machine_v1::DEFINITION,
                builtin_component_key!("electric", "ac_machine", 1),
                &["a", "b", "mechanical"][..],
            ),
            (
                &battery_v1::DEFINITION,
                builtin_component_key!("electric", "battery", 1),
                &["electric", "soc", "voltage"][..],
            ),
            (
                &capacitance_v1::DEFINITION,
                builtin_component_key!("electric", "capacitance", 1),
                &["a", "b"][..],
            ),
            (
                &capacitance_multi_port_v1::DEFINITION,
                builtin_component_key!("electric", "capacitance_multi_port", 1),
                &["electric"][..],
            ),
            (
                &current_controller_v1::DEFINITION,
                builtin_component_key!("electric", "current_controller", 1),
                &["a", "b", "current_ref"][..],
            ),
            (
                &current_sensor_v1::DEFINITION,
                builtin_component_key!("electric", "current_sensor", 1),
                &["electric", "output"][..],
            ),
            (
                &current_source_v1::DEFINITION,
                builtin_component_key!("electric", "current_source", 1),
                &["electric"][..],
            ),
            (
                &ground_v1::DEFINITION,
                builtin_component_key!("electric", "ground", 1),
                &["electric"][..],
            ),
            (
                &inductance_v1::DEFINITION,
                builtin_component_key!("electric", "inductance", 1),
                &["a", "b"][..],
            ),
            (
                &motor_gear_v1::DEFINITION,
                builtin_component_key!("electric", "motor_gear", 1),
                &["a", "b", "mechanical"][..],
            ),
            (
                &motor_v1::DEFINITION,
                builtin_component_key!("electric", "motor", 1),
                &["a", "b", "mechanical"][..],
            ),
            (
                &node_sensor_v1::DEFINITION,
                builtin_component_key!("electric", "node_sensor", 1),
                &["electric", "voltage", "current"][..],
            ),
            (
                &pwm_dc_converter_v1::DEFINITION,
                builtin_component_key!("electric", "pwm_dc_converter", 1),
                &["a", "b", "duty_cycle", "voltage"][..],
            ),
            (
                &resistor_v1::DEFINITION,
                builtin_component_key!("electric", "resistor", 1),
                &["a", "b"][..],
            ),
            (
                &switch_v1::DEFINITION,
                builtin_component_key!("electric", "switch", 1),
                &["a", "b", "state"][..],
            ),
            (
                &variable_resistor_v1::DEFINITION,
                builtin_component_key!("electric", "variable_resistor", 1),
                &["a", "b", "conductance"][..],
            ),
            (
                &voltage_sensor_v1::DEFINITION,
                builtin_component_key!("electric", "voltage_sensor", 1),
                &["electric", "output"][..],
            ),
            (
                &voltage_source_multi_port_v1::DEFINITION,
                builtin_component_key!("electric", "voltage_source_multi_port", 1),
                &["electric"][..],
            ),
            (
                &voltage_source_v1::DEFINITION,
                builtin_component_key!("electric", "voltage_source", 1),
                &["electric"][..],
            ),
        ] {
            assert_eq!(definition.key(), key);
            assert_eq!(definition.minimum_version(), MinimumVersion::new(0, 1));
            assert_eq!(definition.variables().count(), 0);
            assert_eq!(
                definition
                    .ports()
                    .iter()
                    .map(PortDefinition::id)
                    .collect::<Vec<_>>(),
                port_ids
            );
            let runtime_key: BuiltinComponentKey = key.into();
            assert!(std::ptr::eq(
                crate::registry::get(&runtime_key).unwrap(),
                definition
            ));
        }
    }

    #[test]
    fn electric_power_ports_use_the_electric_domain() {
        for definition in [
            &battery_v1::DEFINITION,
            &capacitance_v1::DEFINITION,
            &current_sensor_v1::DEFINITION,
            &current_source_v1::DEFINITION,
            &ground_v1::DEFINITION,
            &inductance_v1::DEFINITION,
            &resistor_v1::DEFINITION,
            &switch_v1::DEFINITION,
            &voltage_sensor_v1::DEFINITION,
            &voltage_source_v1::DEFINITION,
        ] {
            for port in definition.ports() {
                if let PortType::Power(kind, _) | PortType::PowerRead(kind) = port.port_type() {
                    assert_eq!(kind, PowerKind::Electric);
                }
            }
        }
        for definition in [&motor_v1::DEFINITION, &ac_machine_v1::DEFINITION] {
            assert_eq!(
                definition.ports()[2].port_type(),
                PortType::Power(
                    PowerKind::RotationalMechanical,
                    hrafnix_domain::port::PortCausality::Q
                )
            );
        }
        let electric_port = resistor_v1::DEFINITION.ports()[0].port_type();
        let rotational_port = motor_v1::DEFINITION.ports()[2].port_type();
        assert!(can_connect(
            electric_port,
            capacitance_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(!can_connect(electric_port, rotational_port));
        assert!(can_connect(
            rotational_port,
            crate::components::mechanical::rotational_shaft_v1::DEFINITION.ports()[0].port_type()
        ));
    }

    #[test]
    fn electric_sensors_measure_and_sources_impose() {
        for definition in [
            &current_sensor_v1::DEFINITION,
            &voltage_sensor_v1::DEFINITION,
        ] {
            let [power, output] = definition.ports() else {
                panic!("sensors should have exactly two ports");
            };
            assert_eq!(power.port_type(), PortType::PowerRead(PowerKind::Electric));
            assert!(power.required());
            assert_eq!(output.port_type(), PortType::Output(SignalKind::Scalar));
            assert!(!output.required());
        }
        for definition in [
            &current_source_v1::DEFINITION,
            &voltage_source_v1::DEFINITION,
        ] {
            let [port] = definition.ports() else {
                panic!("sources should have exactly one port");
            };
            assert!(matches!(
                port.port_type(),
                PortType::Power(PowerKind::Electric, _)
            ));
            assert!(port.required());
            assert!(definition.parameters().count() > 0);
        }
        let [ground] = ground_v1::DEFINITION.ports() else {
            panic!("ground should have exactly one port");
        };
        assert_eq!(
            ground.port_type(),
            PortType::Power(PowerKind::Electric, hrafnix_domain::port::PortCausality::C)
        );
        assert!(ground.required());
        assert_eq!(ground_v1::DEFINITION.parameters().count(), 0);
    }

    #[test]
    fn electric_components_carry_electrical_parameters() {
        for (definition, name, unit) in [
            (
                &resistor_v1::DEFINITION,
                "p_conductance",
                UnitId::Conductance_Siemens,
            ),
            (
                &capacitance_v1::DEFINITION,
                "p_capacitance",
                UnitId::Capacitance_Farad,
            ),
            (
                &inductance_v1::DEFINITION,
                "p_inductance",
                UnitId::Inductance_Henry,
            ),
            (
                &battery_v1::DEFINITION,
                "p_nominal_voltage",
                UnitId::Voltage_Volt,
            ),
            (
                &battery_v1::DEFINITION,
                "p_capacity",
                UnitId::ElectricCharge_AmpereHour,
            ),
            (
                &motor_v1::DEFINITION,
                "p_emf_constant",
                UnitId::MotorBackEmfConstant_VoltSecondPerRadian,
            ),
            (
                &motor_v1::DEFINITION,
                "p_resistance",
                UnitId::Resistance_Ohm,
            ),
            (
                &ac_machine_v1::DEFINITION,
                "p_frequency",
                UnitId::Frequency_Hertz,
            ),
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(quantity) = parameters.get(name).unwrap() else {
                panic!("{name} must carry units");
            };
            assert_eq!(quantity.preferred_units(), unit);
        }
        let [a, b, state] = switch_v1::DEFINITION.ports() else {
            panic!("the switch should have three ports");
        };
        assert!(a.required());
        assert!(b.required());
        assert!(!state.required());
        assert_eq!(state.port_type(), PortType::Input(SignalKind::Scalar));
    }

    #[test]
    fn current_controller_break_frequency_defaults_to_ten_radians_per_second() {
        let parameters = current_controller_v1::DEFINITION.parameters();
        let ItemCompileTime::NumberWithUnits(frequency) =
            parameters.get("p_break_frequency").unwrap()
        else {
            panic!("break frequency must carry units");
        };
        assert_eq!(
            frequency.preferred_units(),
            UnitId::AngularFrequency_RadianPerSecond
        );
        assert_eq!(frequency.default_value(), "10.0");
    }
}
