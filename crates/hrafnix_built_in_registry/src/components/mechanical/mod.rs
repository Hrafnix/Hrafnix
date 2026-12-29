//! Ideal one-dimensional mechanical component definitions.
//!
//! The `mechanical` plugin provides ideal translational and rotational
//! mechanical components: masses, springs, shafts, walls, sources, sensors, and
//! domain couplings. Their power ports carry translational force and velocity
//! or rotational torque and angular velocity. Parameters use SI units.
//! Expression-variable schemas are empty; simulation state and results do not
//! belong in them.
//!
//! A minimal topology connects `fixed_support.mechanical` to `linear_spring.a`,
//! then `linear_spring.b` to `mass.a`. The mass's optional `b` attachment is the
//! free end. Use the mass's initial-position or initial-velocity parameters to
//! set an initial disturbance. The spring and mass reject non-finite simulation state.

use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;

/// Measures the angle of a rotational mechanical attachment point.
pub mod angle_sensor_v1;
/// Measures the angular velocity of a rotational mechanical attachment point.
pub mod angular_velocity_sensor_v1;
/// Imposes a configured angular velocity on a rotational mechanical attachment point.
pub mod angular_velocity_source_v1;
/// Converts between translational and rotational motion with a ball screw.
pub mod ball_screw_v1;
/// A stationary mechanical boundary for multiple connections.
pub mod fixed_support_multi_port_v1;
/// A stationary mechanical boundary.
pub mod fixed_support_v1;
/// Measures the force at a translational mechanical attachment point.
pub mod force_sensor_v1;
/// Applies a configured force to a translational mechanical attachment point.
pub mod force_source_v1;
/// A stationary wall with a stop position and viscous friction.
pub mod free_length_wall_v1;
/// Couples two rotational attachment points through a geared friction clutch.
pub mod gear_clutch_v1;
/// A flexible geared shaft connecting two rotational attachment points.
pub mod gear_shaft_v1;
/// A two-ended linear spring.
pub mod linear_spring_v1;
/// Connects two translational attachment points without adding dynamics.
pub mod lossless_connector_v1;
/// A translating mass with multi-port attachment points.
pub mod mass_multi_port_v1;
/// A translating mass with two attachment points.
pub mod mass_v1;
/// A translating mass with Coulomb friction.
pub mod mass_with_coulomb_friction_v1;
/// A translating mass coupled through a lever.
pub mod mass_with_lever_v1;
/// Controls a rotational attachment point to follow a speed reference.
pub mod motor_v1;
/// Measures the position of a translational mechanical attachment point.
pub mod position_sensor_v1;
/// Couples two translational attachment points through a pulley.
pub mod pulley_v1;
/// Converts between translational and rotational motion with a rack and pinion.
pub mod rack_and_pinion_v1;
/// A rotational inertia with multi-port attachment points.
pub mod rotational_inertia_multi_port_v1;
/// A rotational inertia with two attachment points.
pub mod rotational_inertia_v1;
/// A rotational inertia with Coulomb friction.
pub mod rotational_inertia_with_coulomb_friction_v1;
/// A rotational inertia with a configured gear ratio.
pub mod rotational_inertia_with_gear_ratio_v1;
/// A flexible shaft connecting two rotational attachment points.
pub mod rotational_shaft_v1;
/// Measures the velocity of a translational mechanical attachment point.
pub mod speed_sensor_v1;
/// A linear spring that becomes slack when extended.
pub mod spring_with_slack_v1;
/// Imposes a configured angle and angular velocity on a rotational attachment point.
pub mod theta_source_v1;
/// Measures the torque at a rotational mechanical attachment point.
pub mod torque_sensor_v1;
/// Applies a configured torque to a rotational mechanical attachment point.
pub mod torque_source_v1;
/// A torsional spring connecting two rotational attachment points.
pub mod torsional_spring_v1;
/// Imposes a configured velocity on a translational attachment point.
pub mod velocity_source_v1;
/// Couples two rotational attachment points through a worm gear drive.
pub mod worm_drive_v1;

/// Rejects non-finite values before publishing mechanical simulation state.
fn ensure_finite(values: &[f64]) -> Result<(), MessageCollector> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(MessageCollector::from(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_simulation_non_finite",
            )
            .build(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::{BuiltInComponentDefinition, PortDefinition};
    use hrafnix_datastore::compile_time::{ItemCompileTime, NumberConstraintEnum};
    use hrafnix_domain::connections::can_connect;
    use hrafnix_domain::constant::PortLocation;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
    use hrafnix_keys::{BuiltinComponentKey, builtin_component_key};
    use hrafnix_units::UnitId;

    fn assert_quantity(
        item: &ItemCompileTime,
        unit: UnitId,
        default: &str,
        constraint: NumberConstraintEnum,
    ) {
        let ItemCompileTime::NumberWithUnits(quantity) = item else {
            panic!("mechanical quantities must carry units");
        };
        assert_eq!(quantity.preferred_units(), unit);
        assert_eq!(quantity.default_value(), default);
        assert_eq!(quantity.constraint(), constraint);
        let definition = quantity.into_definition();
        assert_eq!(definition.preferred_units(), unit);
        assert_eq!(definition.default_value_ref().as_str(), default);
    }

    #[test]
    fn mechanical_definitions_are_registered_with_typed_ports() {
        for (definition, key, port_ids, parameter_count) in [
            (
                &mass_v1::DEFINITION,
                builtin_component_key!("mechanical", "mass", 1),
                &["a", "b"][..],
                3,
            ),
            (
                &linear_spring_v1::DEFINITION,
                builtin_component_key!("mechanical", "linear_spring", 1),
                &["a", "b"][..],
                2,
            ),
            (
                &fixed_support_v1::DEFINITION,
                builtin_component_key!("mechanical", "fixed_support", 1),
                &["mechanical"][..],
                1,
            ),
        ] {
            assert_eq!(definition.key(), key);
            assert_eq!(definition.minimum_version(), MinimumVersion::new(0, 1));
            assert_eq!(definition.parameters().count(), parameter_count);
            assert_eq!(definition.variables().count(), 0);
            assert_eq!(definition.ports().len(), port_ids.len());
            for (port, id) in definition.ports().iter().zip(port_ids) {
                assert_eq!(port.id(), *id);
                assert!(matches!(
                    port.port_type(),
                    PortType::Power(PowerKind::TranslationalMechanical, _)
                ));
                assert_eq!(
                    port.gui_metadata().location().y(),
                    definition.icon().dimensions().height() / 2
                );
            }
            let runtime_key: BuiltinComponentKey = key.into();
            let registered = crate::registry::get(&runtime_key).unwrap();
            assert!(std::ptr::eq(registered, definition));
            assert_eq!(
                crate::registry::versions(runtime_key.plugin(), runtime_key.component_key())
                    .unwrap()
                    .collect::<Vec<_>>(),
                vec![1]
            );
        }
    }

    #[test]
    fn mechanical_parameters_have_si_units_defaults_and_physical_bounds() {
        for (definition, name, unit, default, constraint) in [
            (
                &mass_v1::DEFINITION,
                "p_mass",
                UnitId::Mass_Kilogram,
                "1.0",
                NumberConstraintEnum::Min {
                    min: 0.0,
                    inclusive: false,
                },
            ),
            (
                &mass_v1::DEFINITION,
                "p_initial_position",
                UnitId::Length_Meter,
                "0.0",
                NumberConstraintEnum::None,
            ),
            (
                &mass_v1::DEFINITION,
                "p_initial_velocity",
                UnitId::Speed_MeterPerSecond,
                "0.0",
                NumberConstraintEnum::None,
            ),
            (
                &linear_spring_v1::DEFINITION,
                "p_stiffness",
                UnitId::LinearStiffness_NewtonPerMeter,
                "100.0",
                NumberConstraintEnum::Min {
                    min: 0.0,
                    inclusive: true,
                },
            ),
            (
                &linear_spring_v1::DEFINITION,
                "p_rest_length",
                UnitId::Length_Meter,
                "0.0",
                NumberConstraintEnum::Min {
                    min: 0.0,
                    inclusive: true,
                },
            ),
            (
                &fixed_support_v1::DEFINITION,
                "p_position",
                UnitId::Length_Meter,
                "0.0",
                NumberConstraintEnum::None,
            ),
        ] {
            let parameters = definition.parameters();
            assert_quantity(parameters.get(name).unwrap(), unit, default, constraint);
        }
    }

    #[test]
    fn fixed_support_spring_mass_topology_has_compatible_ports_and_a_free_end() {
        let [support] = fixed_support_v1::DEFINITION.ports() else {
            panic!("fixed support should have one port");
        };
        let [spring_a, spring_b] = linear_spring_v1::DEFINITION.ports() else {
            panic!("linear spring should have two ports");
        };
        let [mass_a, mass_b] = mass_v1::DEFINITION.ports() else {
            panic!("mass should have two ports");
        };
        assert!(can_connect(support.port_type(), spring_a.port_type()));
        assert!(can_connect(spring_b.port_type(), mass_a.port_type()));
        assert!(support.required());
        assert!(spring_a.required());
        assert!(spring_b.required());
        assert!(mass_a.required());
        assert!(!mass_b.required());
        let right_middle = |definition: &BuiltInComponentDefinition| {
            let dimensions = definition.icon().dimensions();
            PortLocation::new(dimensions.width(), dimensions.height() / 2)
        };
        let left_middle = |definition: &BuiltInComponentDefinition| {
            PortLocation::new(0, definition.icon().dimensions().height() / 2)
        };
        assert_eq!(
            support.gui_metadata().location(),
            right_middle(&fixed_support_v1::DEFINITION)
        );
        assert_eq!(
            spring_a.gui_metadata().location(),
            left_middle(&linear_spring_v1::DEFINITION)
        );
        assert_eq!(
            spring_b.gui_metadata().location(),
            right_middle(&linear_spring_v1::DEFINITION)
        );
        assert_eq!(
            mass_a.gui_metadata().location(),
            left_middle(&mass_v1::DEFINITION)
        );
        assert_eq!(
            mass_b.gui_metadata().location(),
            right_middle(&mass_v1::DEFINITION)
        );
    }

    #[test]
    fn converted_components_are_registered_with_their_declared_ports() {
        for (definition, key, port_ids) in [
            (
                &force_source_v1::DEFINITION,
                builtin_component_key!("mechanical", "force_source", 1),
                &["mechanical"][..],
            ),
            (
                &velocity_source_v1::DEFINITION,
                builtin_component_key!("mechanical", "velocity_source", 1),
                &["mechanical"][..],
            ),
            (
                &position_sensor_v1::DEFINITION,
                builtin_component_key!("mechanical", "position_sensor", 1),
                &["mechanical", "output"][..],
            ),
            (
                &speed_sensor_v1::DEFINITION,
                builtin_component_key!("mechanical", "speed_sensor", 1),
                &["mechanical", "output"][..],
            ),
            (
                &force_sensor_v1::DEFINITION,
                builtin_component_key!("mechanical", "force_sensor", 1),
                &["mechanical", "output"][..],
            ),
            (
                &pulley_v1::DEFINITION,
                builtin_component_key!("mechanical", "pulley", 1),
                &["a", "b"][..],
            ),
            (
                &free_length_wall_v1::DEFINITION,
                builtin_component_key!("mechanical", "free_length_wall", 1),
                &["mechanical"][..],
            ),
            (
                &spring_with_slack_v1::DEFINITION,
                builtin_component_key!("mechanical", "spring_with_slack", 1),
                &["a", "b"][..],
            ),
            (
                &rotational_inertia_v1::DEFINITION,
                builtin_component_key!("mechanical", "rotational_inertia", 1),
                &["a", "b"][..],
            ),
            (
                &torsional_spring_v1::DEFINITION,
                builtin_component_key!("mechanical", "torsional_spring", 1),
                &["a", "b"][..],
            ),
            (
                &rotational_shaft_v1::DEFINITION,
                builtin_component_key!("mechanical", "rotational_shaft", 1),
                &["a", "b"][..],
            ),
            (
                &angle_sensor_v1::DEFINITION,
                builtin_component_key!("mechanical", "angle_sensor", 1),
                &["mechanical", "output"][..],
            ),
            (
                &angular_velocity_sensor_v1::DEFINITION,
                builtin_component_key!("mechanical", "angular_velocity_sensor", 1),
                &["mechanical", "output"][..],
            ),
            (
                &torque_sensor_v1::DEFINITION,
                builtin_component_key!("mechanical", "torque_sensor", 1),
                &["mechanical", "output"][..],
            ),
            (
                &motor_v1::DEFINITION,
                builtin_component_key!("mechanical", "motor", 1),
                &["omega_ref", "mechanical"][..],
            ),
            (
                &ball_screw_v1::DEFINITION,
                builtin_component_key!("mechanical", "ball_screw", 1),
                &["a", "b"][..],
            ),
            (
                &rack_and_pinion_v1::DEFINITION,
                builtin_component_key!("mechanical", "rack_and_pinion", 1),
                &["a", "b"][..],
            ),
            (
                &theta_source_v1::DEFINITION,
                builtin_component_key!("mechanical", "theta_source", 1),
                &["mechanical", "angle", "angular_velocity"][..],
            ),
            (
                &angular_velocity_source_v1::DEFINITION,
                builtin_component_key!("mechanical", "angular_velocity_source", 1),
                &["mechanical"][..],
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
    fn mechanical_power_ports_stay_within_their_domain() {
        for definition in [
            &force_source_v1::DEFINITION,
            &velocity_source_v1::DEFINITION,
            &position_sensor_v1::DEFINITION,
            &speed_sensor_v1::DEFINITION,
            &force_sensor_v1::DEFINITION,
            &pulley_v1::DEFINITION,
            &free_length_wall_v1::DEFINITION,
            &spring_with_slack_v1::DEFINITION,
        ] {
            for port in definition.ports() {
                if let PortType::Power(kind, _) | PortType::PowerRead(kind) = port.port_type() {
                    assert_eq!(kind, PowerKind::TranslationalMechanical);
                }
            }
        }
        for definition in [
            &rotational_inertia_v1::DEFINITION,
            &torsional_spring_v1::DEFINITION,
            &rotational_shaft_v1::DEFINITION,
            &angle_sensor_v1::DEFINITION,
            &angular_velocity_sensor_v1::DEFINITION,
            &torque_sensor_v1::DEFINITION,
            &motor_v1::DEFINITION,
            &theta_source_v1::DEFINITION,
            &angular_velocity_source_v1::DEFINITION,
        ] {
            for port in definition.ports() {
                if let PortType::Power(kind, _) | PortType::PowerRead(kind) = port.port_type() {
                    assert_eq!(kind, PowerKind::RotationalMechanical);
                }
            }
        }
        let translational_port = mass_v1::DEFINITION.ports()[0].port_type();
        let rotational_port = torsional_spring_v1::DEFINITION.ports()[0].port_type();
        assert!(can_connect(
            translational_port,
            linear_spring_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(can_connect(
            rotational_port,
            angular_velocity_source_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(!can_connect(translational_port, rotational_port));
        assert!(can_connect(
            ball_screw_v1::DEFINITION.ports()[0].port_type(),
            linear_spring_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(can_connect(
            ball_screw_v1::DEFINITION.ports()[1].port_type(),
            rotational_port
        ));
    }

    #[test]
    fn sensors_measure_one_point_and_sources_drive_one_point() {
        for definition in [
            &position_sensor_v1::DEFINITION,
            &speed_sensor_v1::DEFINITION,
            &force_sensor_v1::DEFINITION,
            &angle_sensor_v1::DEFINITION,
            &angular_velocity_sensor_v1::DEFINITION,
            &torque_sensor_v1::DEFINITION,
        ] {
            let [power, output] = definition.ports() else {
                panic!("sensors should have exactly two ports");
            };
            assert!(matches!(power.port_type(), PortType::PowerRead(_)));
            assert!(!power.required());
            assert_eq!(output.port_type(), PortType::Output(SignalKind::Scalar));
            assert!(!output.required());
        }
        for definition in [
            &force_source_v1::DEFINITION,
            &velocity_source_v1::DEFINITION,
            &angular_velocity_source_v1::DEFINITION,
        ] {
            let [power] = definition.ports() else {
                panic!("sources should have exactly one port");
            };
            assert!(matches!(power.port_type(), PortType::Power(_, _)));
            assert!(power.required());
            assert!(definition.parameters().count() > 0);
        }
        let [power, angle, angular_velocity] = theta_source_v1::DEFINITION.ports() else {
            panic!("angle source should have one power port and two command inputs");
        };
        assert_eq!(
            power.port_type(),
            PortType::Power(
                PowerKind::RotationalMechanical,
                hrafnix_domain::port::PortCausality::Q
            )
        );
        assert!(power.required());
        for command in [angle, angular_velocity] {
            assert_eq!(command.port_type(), PortType::Input(SignalKind::Scalar));
            assert!(!command.required());
        }
    }

    #[test]
    fn converted_mechanical_parameters_carry_si_units_and_defaults() {
        for (definition, name, unit, default) in [
            (
                &force_source_v1::DEFINITION,
                "p_force",
                UnitId::Force_Newton,
                "0.0",
            ),
            (
                &velocity_source_v1::DEFINITION,
                "p_velocity",
                UnitId::Speed_MeterPerSecond,
                "0.0",
            ),
            (
                &pulley_v1::DEFINITION,
                "p_mass",
                UnitId::Mass_Kilogram,
                "1.0",
            ),
            (
                &pulley_v1::DEFINITION,
                "p_viscous_friction",
                UnitId::LinearDamping_NewtonSecondPerMeter,
                "10.0",
            ),
            (
                &free_length_wall_v1::DEFINITION,
                "p_viscous_friction",
                UnitId::LinearDamping_NewtonSecondPerMeter,
                "0.001",
            ),
            (
                &free_length_wall_v1::DEFINITION,
                "p_stop_position",
                UnitId::Length_Meter,
                "0.0",
            ),
            (
                &spring_with_slack_v1::DEFINITION,
                "p_stiffness",
                UnitId::LinearStiffness_NewtonPerMeter,
                "100.0",
            ),
            (
                &spring_with_slack_v1::DEFINITION,
                "p_rest_length",
                UnitId::Length_Meter,
                "0.0",
            ),
            (
                &rotational_inertia_v1::DEFINITION,
                "p_moment_of_inertia",
                UnitId::MomentOfInertia_KilogramSquareMeter,
                "0.1",
            ),
            (
                &rotational_inertia_v1::DEFINITION,
                "p_minimum_angle",
                UnitId::Angle_Radian,
                "-1.0e+300",
            ),
            (
                &rotational_inertia_v1::DEFINITION,
                "p_maximum_angle",
                UnitId::Angle_Radian,
                "1.0e+300",
            ),
            (
                &torsional_spring_v1::DEFINITION,
                "p_stiffness",
                UnitId::RotationalStiffness_NewtonMeterPerRadian,
                "100.0",
            ),
            (
                &rotational_shaft_v1::DEFINITION,
                "p_stiffness",
                UnitId::RotationalStiffness_NewtonMeterPerRadian,
                "1000.0",
            ),
            (
                &ball_screw_v1::DEFINITION,
                "p_screw_lead",
                UnitId::ScrewPitch_MillimeterPerRevolution,
                "1.0",
            ),
            (
                &rack_and_pinion_v1::DEFINITION,
                "p_gear_ratio",
                UnitId::ScrewPitch_MeterPerRadian,
                "1.0",
            ),
            (
                &theta_source_v1::DEFINITION,
                "p_angle",
                UnitId::Angle_Radian,
                "0.0",
            ),
            (
                &angular_velocity_source_v1::DEFINITION,
                "p_angular_velocity",
                UnitId::AngularVelocity_RadianPerSecond,
                "0.0",
            ),
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(quantity) = parameters.get(name).unwrap() else {
                panic!("{name} must carry units");
            };
            assert_eq!(quantity.preferred_units(), unit);
            assert_eq!(quantity.default_value(), default);
        }
    }
}
