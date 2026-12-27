//! Ideal hydraulic component definitions.
//!
//! The `hydraulic` plugin provides ideal hydraulic components: pumps, motors, a
//! cylinder, restrictors, sources, a tank, volumes, a hose, and sensors. Their
//! power ports carry hydraulic pressure and flow. Parameters use SI units.
//! Expression-variable schemas are empty; simulation state and results do not
//! belong in them. No dynamics are implemented in these static definitions.

/// A gas-charged hydraulic accumulator.
pub mod accumulator_v1;
/// A hydrodynamic centrifugal pump.
pub mod centrifugal_pump_v1;
/// A pre-loaded check valve.
pub mod check_valve_preloaded_v1;
/// Allows flow in one direction and blocks it in the other.
pub mod check_valve_v1;
/// A hydraulic cylinder with two chambers and a rod attachment.
pub mod cylinder_v1;
/// Measures the pressure difference between two points.
pub mod differential_pressure_sensor_v1;
/// A 2/2 hydraulic directional valve.
pub mod directional_valve_22_v1;
/// A 3/2 hydraulic directional valve.
pub mod directional_valve_32_v1;
/// A 4/2 hydraulic directional valve.
pub mod directional_valve_42_v1;
/// A fixed-displacement hydraulic motor.
pub mod fixed_displacement_motor_v1;
/// A fixed-displacement hydraulic pump.
pub mod fixed_displacement_pump_v1;
/// Measures the flow through a point.
pub mod flow_sensor_v1;
/// Imposes a configured flow on a point.
pub mod flow_source_v1;
/// A hydraulic hose with fluid properties.
pub mod hose_v1;
/// A laminar flow restrictor.
pub mod laminar_orifice_v1;
/// Connects two ports without adding dynamics.
pub mod lossless_connector_v1;
/// Connects three ports without adding dynamics.
pub mod lossless_t_connector_v1;
/// An open-center directional valve.
pub mod open_center_valve_v1;
/// Controls overrunning hydraulic loads.
pub mod over_center_valve_v1;
/// A pilot-controlled check valve.
pub mod pilot_controlled_check_valve_v1;
/// A piston-type hydraulic accumulator.
pub mod piston_accumulator_v1;
/// Blocks flow at a hydraulic connection point.
pub mod plug_v1;
/// A 2/2 hydraulic poppet valve.
pub mod poppet_valve_22_v1;
/// Measures hydraulic power at a connection point.
pub mod power_sensor_v1;
/// Maintains a constant pressure differential across an orifice.
pub mod pressure_compensating_valve_v1;
/// A pressure-controlled variable-displacement hydraulic pump.
pub mod pressure_controlled_pump_v1;
/// Reduces downstream hydraulic pressure.
pub mod pressure_reducing_valve_v1;
/// Limits upstream hydraulic pressure.
pub mod pressure_relief_valve_v1;
/// Measures the pressure at a point.
pub mod pressure_sensor_v1;
/// Imposes a configured pressure on a point.
pub mod pressure_source_v1;
/// Connects the higher-pressure inlet to the outlet.
pub mod shuttle_valve_v1;
/// A symmetric hydraulic cylinder.
pub mod symmetric_cylinder_v1;
/// A hydraulic tank at a configured pressure.
pub mod tank_v1;
/// A turbulent flow restrictor.
pub mod turbulent_orifice_v1;
/// A 2/2 proportional hydraulic valve.
pub mod valve_22_v1;
/// A 3/3 proportional hydraulic valve.
pub mod valve_33_v1;
/// A 4/2 proportional hydraulic valve.
pub mod valve_42_v1;
/// A 4/3 load-sensing hydraulic valve.
pub mod valve_43_load_sensing_v1;
/// A 4/3 proportional hydraulic valve.
pub mod valve_43_v1;
/// A variable-displacement hydraulic motor.
pub mod variable_displacement_motor_v1;
/// A variable-displacement hydraulic pump.
pub mod variable_displacement_pump_v1;
/// A multi-port hydraulic volume.
pub mod volume_multi_port_v1;
/// A hydraulic volume with compressibility.
pub mod volume_v1;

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
    fn hydraulic_definitions_are_registered_with_typed_ports() {
        for (definition, key, port_ids) in [
            (
                &check_valve_v1::DEFINITION,
                builtin_component_key!("hydraulic", "check_valve", 1),
                &["a", "b"][..],
            ),
            (
                &cylinder_v1::DEFINITION,
                builtin_component_key!("hydraulic", "cylinder", 1),
                &["a", "b", "mechanical"][..],
            ),
            (
                &differential_pressure_sensor_v1::DEFINITION,
                builtin_component_key!("hydraulic", "differential_pressure_sensor", 1),
                &["a", "b", "output"][..],
            ),
            (
                &fixed_displacement_motor_v1::DEFINITION,
                builtin_component_key!("hydraulic", "fixed_displacement_motor", 1),
                &["a", "b", "mechanical"][..],
            ),
            (
                &fixed_displacement_pump_v1::DEFINITION,
                builtin_component_key!("hydraulic", "fixed_displacement_pump", 1),
                &["a", "b"][..],
            ),
            (
                &flow_sensor_v1::DEFINITION,
                builtin_component_key!("hydraulic", "flow_sensor", 1),
                &["hydraulic", "output"][..],
            ),
            (
                &flow_source_v1::DEFINITION,
                builtin_component_key!("hydraulic", "flow_source", 1),
                &["hydraulic"][..],
            ),
            (
                &hose_v1::DEFINITION,
                builtin_component_key!("hydraulic", "hose", 1),
                &["a", "b"][..],
            ),
            (
                &laminar_orifice_v1::DEFINITION,
                builtin_component_key!("hydraulic", "laminar_orifice", 1),
                &["a", "b"][..],
            ),
            (
                &lossless_connector_v1::DEFINITION,
                builtin_component_key!("hydraulic", "lossless_connector", 1),
                &["a", "b"][..],
            ),
            (
                &pressure_sensor_v1::DEFINITION,
                builtin_component_key!("hydraulic", "pressure_sensor", 1),
                &["hydraulic", "output"][..],
            ),
            (
                &pressure_source_v1::DEFINITION,
                builtin_component_key!("hydraulic", "pressure_source", 1),
                &["hydraulic"][..],
            ),
            (
                &tank_v1::DEFINITION,
                builtin_component_key!("hydraulic", "tank", 1),
                &["hydraulic"][..],
            ),
            (
                &turbulent_orifice_v1::DEFINITION,
                builtin_component_key!("hydraulic", "turbulent_orifice", 1),
                &["a", "b"][..],
            ),
            (
                &variable_displacement_pump_v1::DEFINITION,
                builtin_component_key!("hydraulic", "variable_displacement_pump", 1),
                &["a", "b", "displacement_command"][..],
            ),
            (
                &volume_v1::DEFINITION,
                builtin_component_key!("hydraulic", "volume", 1),
                &["a", "b"][..],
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
    fn hydraulic_power_ports_use_the_hydraulic_domain() {
        for definition in [
            &check_valve_v1::DEFINITION,
            &differential_pressure_sensor_v1::DEFINITION,
            &fixed_displacement_pump_v1::DEFINITION,
            &flow_sensor_v1::DEFINITION,
            &flow_source_v1::DEFINITION,
            &hose_v1::DEFINITION,
            &laminar_orifice_v1::DEFINITION,
            &lossless_connector_v1::DEFINITION,
            &pressure_sensor_v1::DEFINITION,
            &pressure_source_v1::DEFINITION,
            &tank_v1::DEFINITION,
            &turbulent_orifice_v1::DEFINITION,
            &variable_displacement_pump_v1::DEFINITION,
            &volume_v1::DEFINITION,
        ] {
            for port in definition.ports() {
                if let PortType::Power(kind, _) | PortType::PowerRead(kind) = port.port_type() {
                    assert_eq!(kind, PowerKind::Hydraulic);
                }
            }
        }
        assert_eq!(
            fixed_displacement_motor_v1::DEFINITION.ports()[2].port_type(),
            PortType::Power(
                PowerKind::RotationalMechanical,
                hrafnix_domain::port::PortCausality::Q
            )
        );
        for definition in [&cylinder_v1::DEFINITION, &symmetric_cylinder_v1::DEFINITION] {
            let [first, second, rod] = definition.ports() else {
                panic!("cylinders should have two chambers and one rod port");
            };
            for chamber in [first, second] {
                assert_eq!(
                    chamber.port_type(),
                    PortType::PowerMulti(
                        PowerKind::Hydraulic,
                        hrafnix_domain::port::PortCausality::C
                    )
                );
                assert!(chamber.required());
            }
            assert_eq!(
                rod.port_type(),
                PortType::Power(
                    PowerKind::TranslationalMechanical,
                    hrafnix_domain::port::PortCausality::C
                )
            );
        }
        let hydraulic_port = check_valve_v1::DEFINITION.ports()[0].port_type();
        let rotational_port = fixed_displacement_motor_v1::DEFINITION.ports()[2].port_type();
        assert!(can_connect(
            hydraulic_port,
            volume_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(!can_connect(hydraulic_port, rotational_port));
        assert!(can_connect(
            rotational_port,
            crate::components::mechanical::torsional_spring_v1::DEFINITION.ports()[0].port_type()
        ));
    }

    #[test]
    fn pressure_controlled_pump_reference_is_optional() {
        let [inlet, outlet, reference] = pressure_controlled_pump_v1::DEFINITION.ports() else {
            panic!("pressure-controlled pump should have three hydraulic ports");
        };
        assert!(inlet.required() && outlet.required());
        assert_eq!(reference.id(), "reference");
        assert!(!reference.required());
    }

    #[test]
    fn hydraulic_sensors_measure_and_sources_impose() {
        for definition in [
            &differential_pressure_sensor_v1::DEFINITION,
            &flow_sensor_v1::DEFINITION,
            &power_sensor_v1::DEFINITION,
            &pressure_sensor_v1::DEFINITION,
        ] {
            let ports = definition.ports();
            let mut taps = ports
                .iter()
                .filter(|port| port.port_type() == PortType::PowerRead(PowerKind::Hydraulic))
                .peekable();
            assert!(taps.peek().is_some());
            assert!(taps.all(|port| !port.required()));
            let output = ports
                .iter()
                .find(|port| matches!(port.port_type(), PortType::Output(SignalKind::Scalar)))
                .unwrap();
            assert!(!output.required());
        }
        for definition in [
            &flow_source_v1::DEFINITION,
            &pressure_source_v1::DEFINITION,
            &tank_v1::DEFINITION,
        ] {
            let [port] = definition.ports() else {
                panic!("sources and tanks should have exactly one port");
            };
            assert!(matches!(
                port.port_type(),
                PortType::Power(PowerKind::Hydraulic, _)
            ));
            assert!(port.required());
            assert!(definition.parameters().count() > 0);
        }
    }

    #[test]
    fn hydraulic_components_carry_typed_drive_parameters() {
        for (definition, name, unit) in [
            (
                &fixed_displacement_pump_v1::DEFINITION,
                "p_displacement",
                UnitId::DisplacementPerRevolution_CubicMeterPerRevolution,
            ),
            (
                &fixed_displacement_motor_v1::DEFINITION,
                "p_displacement",
                UnitId::DisplacementPerRevolution_CubicMeterPerRevolution,
            ),
            (
                &variable_displacement_pump_v1::DEFINITION,
                "p_displacement",
                UnitId::DisplacementPerRevolution_CubicMeterPerRevolution,
            ),
            (
                &fixed_displacement_pump_v1::DEFINITION,
                "p_angular_velocity",
                UnitId::AngularVelocity_RadianPerSecond,
            ),
            (
                &fixed_displacement_pump_v1::DEFINITION,
                "p_leakage_coefficient",
                UnitId::HydraulicLeakageCoefficient_CubicMeterPerSecondPerPascal,
            ),
            (
                &cylinder_v1::DEFINITION,
                "p_bulk_modulus",
                UnitId::Pressure_Pascal,
            ),
            (
                &cylinder_v1::DEFINITION,
                "p_piston_area_1",
                UnitId::Area_SquareMeter,
            ),
            (
                &hose_v1::DEFINITION,
                "p_oil_density",
                UnitId::Density_KilogramPerCubicMeter,
            ),
            (
                &laminar_orifice_v1::DEFINITION,
                "p_pressure_flow_coefficient",
                UnitId::HydraulicLeakageCoefficient_CubicMeterPerSecondPerPascal,
            ),
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(quantity) = parameters.get(name).unwrap() else {
                panic!("{name} must carry units");
            };
            assert_eq!(quantity.preferred_units(), unit);
        }
    }

    #[test]
    fn valve_spool_natural_frequencies_use_angular_frequency() {
        for definition in [
            &directional_valve_22_v1::DEFINITION,
            &directional_valve_32_v1::DEFINITION,
            &directional_valve_42_v1::DEFINITION,
            &open_center_valve_v1::DEFINITION,
            &valve_22_v1::DEFINITION,
            &valve_33_v1::DEFINITION,
            &valve_42_v1::DEFINITION,
            &valve_43_v1::DEFINITION,
            &valve_43_load_sensing_v1::DEFINITION,
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(frequency) =
                parameters.get("p_natural_frequency").unwrap()
            else {
                panic!("natural frequency must carry units");
            };
            assert_eq!(
                frequency.preferred_units(),
                UnitId::AngularFrequency_RadianPerSecond
            );
            assert_eq!(frequency.default_value(), "100.0");
        }
    }
}
