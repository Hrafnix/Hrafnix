//! Ideal pneumatic component definitions.
//!
//! The `pneumatic` plugin provides ideal pneumatic components: machines, an
//! orifice, sources, a volume, and sensors. Their power ports carry pneumatic
//! pressure, energy flow, and mass flow. Parameters use SI units.
//! Expression-variable schemas are empty; simulation state and results do not
//! belong in them. No dynamics are implemented in these static definitions.

/// Measures the energy flow at a point.
pub mod energy_flow_sensor_v1;
/// A pneumatic machine converting between domains.
pub mod machine_v1;
/// Measures the mass flow through a point.
pub mod mass_flow_sensor_v1;
/// Imposes a configured mass flow and temperature.
pub mod mass_flow_source_v1;
/// A pneumatic orifice.
pub mod orifice_v1;
/// Measures the pressure at a point.
pub mod pressure_sensor_v1;
/// Imposes a configured pressure and temperature.
pub mod pt_source_v1;
/// Measures the temperature at a point.
pub mod temperature_sensor_v1;
/// A pneumatic volume with gas properties.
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
    fn pneumatic_definitions_are_registered_with_typed_ports() {
        for (definition, key, port_ids) in [
            (
                &energy_flow_sensor_v1::DEFINITION,
                builtin_component_key!("pneumatic", "energy_flow_sensor", 1),
                &["pneumatic", "output"][..],
            ),
            (
                &machine_v1::DEFINITION,
                builtin_component_key!("pneumatic", "machine", 1),
                &["a", "b", "mechanical"][..],
            ),
            (
                &orifice_v1::DEFINITION,
                builtin_component_key!("pneumatic", "orifice", 1),
                &["a", "b"][..],
            ),
            (
                &pressure_sensor_v1::DEFINITION,
                builtin_component_key!("pneumatic", "pressure_sensor", 1),
                &["pneumatic", "output"][..],
            ),
            (
                &pt_source_v1::DEFINITION,
                builtin_component_key!("pneumatic", "pt_source", 1),
                &["pneumatic"][..],
            ),
            (
                &mass_flow_source_v1::DEFINITION,
                builtin_component_key!("pneumatic", "mass_flow_source", 1),
                &["pneumatic"][..],
            ),
            (
                &mass_flow_sensor_v1::DEFINITION,
                builtin_component_key!("pneumatic", "mass_flow_sensor", 1),
                &["pneumatic", "output"][..],
            ),
            (
                &temperature_sensor_v1::DEFINITION,
                builtin_component_key!("pneumatic", "temperature_sensor", 1),
                &["pneumatic", "output"][..],
            ),
            (
                &volume_v1::DEFINITION,
                builtin_component_key!("pneumatic", "volume", 1),
                &["a", "b", "mass"][..],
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
    fn pneumatic_power_ports_use_the_pneumatic_domain() {
        for definition in [
            &energy_flow_sensor_v1::DEFINITION,
            &orifice_v1::DEFINITION,
            &pressure_sensor_v1::DEFINITION,
            &pt_source_v1::DEFINITION,
            &mass_flow_source_v1::DEFINITION,
            &mass_flow_sensor_v1::DEFINITION,
            &temperature_sensor_v1::DEFINITION,
            &volume_v1::DEFINITION,
        ] {
            for port in definition.ports() {
                if let PortType::Power(kind, _) | PortType::PowerRead(kind) = port.port_type() {
                    assert_eq!(kind, PowerKind::Pneumatic);
                }
            }
        }
        assert_eq!(
            machine_v1::DEFINITION.ports()[2].port_type(),
            PortType::Power(
                PowerKind::RotationalMechanical,
                hrafnix_domain::port::PortCausality::Q
            )
        );
        let pneumatic_port = orifice_v1::DEFINITION.ports()[0].port_type();
        let rotational_port = machine_v1::DEFINITION.ports()[2].port_type();
        assert!(can_connect(
            pneumatic_port,
            volume_v1::DEFINITION.ports()[0].port_type()
        ));
        assert!(!can_connect(pneumatic_port, rotational_port));
        assert!(can_connect(
            rotational_port,
            crate::components::mechanical::rotational_shaft_v1::DEFINITION.ports()[0].port_type()
        ));
    }

    #[test]
    fn pneumatic_sensors_measure_and_sources_impose() {
        for definition in [
            &energy_flow_sensor_v1::DEFINITION,
            &pressure_sensor_v1::DEFINITION,
            &mass_flow_sensor_v1::DEFINITION,
            &temperature_sensor_v1::DEFINITION,
        ] {
            let [power, output] = definition.ports() else {
                panic!("sensors should have exactly two ports");
            };
            assert_eq!(power.port_type(), PortType::PowerRead(PowerKind::Pneumatic));
            assert!(!power.required());
            assert_eq!(output.port_type(), PortType::Output(SignalKind::Scalar));
            assert!(!output.required());
        }
        for definition in [&pt_source_v1::DEFINITION, &mass_flow_source_v1::DEFINITION] {
            let [port] = definition.ports() else {
                panic!("sources should have exactly one port");
            };
            assert!(matches!(
                port.port_type(),
                PortType::Power(PowerKind::Pneumatic, _)
            ));
            assert!(port.required());
            assert!(definition.parameters().count() > 0);
        }
    }

    #[test]
    fn pneumatic_components_carry_gas_property_parameters() {
        for (definition, name, unit) in [
            (
                &machine_v1::DEFINITION,
                "p_gas_constant",
                UnitId::SpecificGasConstant_JoulePerKilogramKelvin,
            ),
            (
                &machine_v1::DEFINITION,
                "p_specific_heat_capacity",
                UnitId::SpecificHeatCapacity_JoulePerKilogramKelvin,
            ),
            (&orifice_v1::DEFINITION, "p_area", UnitId::Area_SquareMeter),
            (
                &pt_source_v1::DEFINITION,
                "p_temperature",
                UnitId::Temperature_Kelvin,
            ),
            (
                &mass_flow_source_v1::DEFINITION,
                "p_mass_flow_rate",
                UnitId::MassFlowRate_KilogramPerSecond,
            ),
            (
                &volume_v1::DEFINITION,
                "p_heat_conductance",
                UnitId::ThermalConductance_WattPerKelvin,
            ),
        ] {
            let parameters = definition.parameters();
            let ItemCompileTime::NumberWithUnits(quantity) = parameters.get(name).unwrap() else {
                panic!("{name} must carry units");
            };
            assert_eq!(quantity.preferred_units(), unit);
        }
    }
}
