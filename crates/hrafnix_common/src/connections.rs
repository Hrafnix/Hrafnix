//! Basic, order-independent port-type compatibility checks.

use crate::port::PortType;

/// Returns whether two ordinary ports can be connected.
///
/// Signal inputs, including multiports, connect to matching signal outputs.
/// Bidirectional signals connect to matching bidirectional signals. Power ports
/// require the same physical domain, and Petri-net ports connect to each other.
/// Single and multi variants are compatible within those families.
/// Unknown types are never compatible.
#[must_use]
pub fn can_connect(first: PortType, second: PortType) -> bool {
    match (first, second) {
        (PortType::Input(first) | PortType::InputMulti(first), PortType::Output(second))
        | (PortType::Output(first), PortType::Input(second) | PortType::InputMulti(second))
        | (PortType::BidirectionalSignal(first), PortType::BidirectionalSignal(second)) => {
            first == second
        }
        (
            PortType::Power(first) | PortType::PowerMulti(first),
            PortType::Power(second) | PortType::PowerMulti(second),
        ) => first == second,
        (
            PortType::PetriNet | PortType::PetriNetMulti,
            PortType::PetriNet | PortType::PetriNetMulti,
        ) => true,
        _ => false,
    }
}

/// Returns whether an exposed interface port exactly matches a nested port.
///
/// Roles, domains, and single/multi variants must all be equal.
/// Unknown placeholders are not valid matches.
#[must_use]
pub fn interface_matches(exposed: PortType, nested: PortType) -> bool {
    !matches!(exposed, PortType::Unknown) && exposed == nested
}

#[cfg(test)]
mod tests {
    use super::{can_connect, interface_matches};
    use crate::port::{PortType, PowerKind, SignalKind};

    fn all_port_types() -> Vec<(PortType, &'static str)> {
        let mut types = vec![
            (PortType::PetriNet, "petri_net"),
            (PortType::PetriNetMulti, "petri_net"),
            (PortType::Unknown, "unknown"),
        ];
        for (kind, id) in [
            (SignalKind::Scalar, "signal"),
            (SignalKind::NDimensional, "signal_nd"),
            (SignalKind::TwoDimensional, "signal_2d"),
            (SignalKind::ThreeDimensional, "signal_3d"),
        ] {
            types.extend([
                (PortType::Input(kind), id),
                (PortType::Output(kind), id),
                (PortType::InputMulti(kind), id),
                (PortType::BidirectionalSignal(kind), id),
            ]);
        }
        for (kind, id) in [
            (PowerKind::Hydraulic, "hydraulic"),
            (PowerKind::HydraulicTemperature, "hydraulic_temperature"),
            (PowerKind::Pneumatic, "pneumatic"),
            (
                PowerKind::TranslationalMechanical,
                "translational_mechanical",
            ),
            (PowerKind::RotationalMechanical, "rotational_mechanical"),
            (PowerKind::Electric, "electric"),
            (PowerKind::PlanarMechanical, "planar_mechanical"),
        ] {
            types.extend([
                (PortType::Power(kind), id),
                (PortType::PowerMulti(kind), id),
            ]);
        }
        types
    }

    #[test]
    fn all_type_pairs_have_exact_compatibility_and_interface_matching() {
        let types = all_port_types();
        assert_eq!(types.len(), 33);
        let mut compatible = 0;
        let mut interface_matches_count = 0;
        for &(first, first_domain) in &types {
            for &(second, second_domain) in &types {
                let expected = first_domain != "unknown"
                    && first_domain == second_domain
                    && matches!(
                        (first.as_str(), second.as_str()),
                        ("input" | "input-multi", "output")
                            | ("output", "input" | "input-multi")
                            | ("bidirectional-signal", "bidirectional-signal")
                            | ("power" | "power-multi", "power" | "power-multi")
                            | (
                                "petri-net" | "petri-net-multi",
                                "petri-net" | "petri-net-multi"
                            )
                    );
                assert_eq!(can_connect(first, second), expected, "{first:?}/{second:?}");
                assert_eq!(can_connect(first, second), can_connect(second, first));
                if expected {
                    compatible += 1;
                }
                let matches = first_domain != "unknown" && first == second;
                assert_eq!(
                    interface_matches(first, second),
                    matches,
                    "{first:?}/{second:?}"
                );
                if matches {
                    interface_matches_count += 1;
                }
            }
        }
        assert_eq!(compatible, 52);
        assert_eq!(interface_matches_count, 32);
    }
}
