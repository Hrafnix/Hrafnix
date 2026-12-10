//! Ideal one-dimensional mechanical component definitions.
//!
//! The `mechanical` plugin provides `mass`, `linear_spring`, and `fixed_support`,
//! each at version 1. Their power ports carry translational force and velocity.
//! Parameters use SI units. Expression-variable schemas are empty; simulation state
//! and results do not belong in them. No dynamics, initial-state assignment, or
//! cross-item constraints are implemented.
//!
//! A minimal topology connects `fixed_support.mechanical` to `linear_spring.a`,
//! then `linear_spring.b` to `mass.a`. The mass's optional `b` attachment is the free end.
//! Use the mass's initial-position or initial-velocity parameters to describe an
//! initial disturbance for a future solver.

/// A stationary mechanical boundary.
pub mod fixed_support_v1;
/// A two-ended linear spring.
pub mod linear_spring_v1;
/// A translating mass with two attachment points.
pub mod mass_v1;

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_common::connections::can_connect;
    use hrafnix_common::minimum_version::MinimumVersion;
    use hrafnix_common::port::{PortType, PowerKind};
    use hrafnix_datastore::compile_time::{ItemCompileTime, NumberConstraintEnum};
    use hrafnix_gui_common::constant::{Dimension, PortLocation};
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
            assert_eq!(definition.icon().dimensions(), Dimension::new(32, 32));
            assert_eq!(definition.ports().len(), port_ids.len());
            for (port, id) in definition.ports().iter().zip(port_ids) {
                assert_eq!(port.id(), *id);
                assert_eq!(
                    port.port_type(),
                    PortType::Power(PowerKind::TranslationalMechanical)
                );
                assert_eq!(port.gui_metadata().location().y(), 16);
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
        assert_eq!(support.gui_metadata().location(), PortLocation::new(32, 16));
        assert_eq!(spring_a.gui_metadata().location(), PortLocation::new(0, 16));
        assert_eq!(
            spring_b.gui_metadata().location(),
            PortLocation::new(32, 16)
        );
        assert_eq!(mass_a.gui_metadata().location(), PortLocation::new(0, 16));
        assert_eq!(mass_b.gui_metadata().location(), PortLocation::new(32, 16));
    }
}
