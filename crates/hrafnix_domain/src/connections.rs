//! Basic, order-independent port-type compatibility checks.

use crate::port::PortType;

/// Returns whether two ordinary ports can be connected.
///
/// Signal inputs, including multiports, connect to matching signal outputs.
/// Bidirectional signals connect to matching bidirectional signals. Power ports
/// require the same physical domain and opposite TLM causality (`C` to `Q`),
/// while [`PortType::PowerRead`] observer ports connect to any single or multi
/// power port of the same physical domain regardless of causality. Petri-net
/// ports require opposite TLM causality (`C` to `Q`). Single and multi variants
/// are compatible within those families, except that two multiports cannot
/// connect directly to each other.
/// Unknown types are never compatible.
#[must_use]
pub fn can_connect(first: PortType, second: PortType) -> bool {
    if first.is_multi_port() && second.is_multi_port() {
        return false;
    }
    match (first, second) {
        (PortType::Input(first) | PortType::InputMulti(first), PortType::Output(second))
        | (PortType::Output(first), PortType::Input(second) | PortType::InputMulti(second))
        | (PortType::BidirectionalSignal(first), PortType::BidirectionalSignal(second)) => {
            first == second
        }
        (
            PortType::Power(first, first_causality) | PortType::PowerMulti(first, first_causality),
            PortType::Power(second, second_causality)
            | PortType::PowerMulti(second, second_causality),
        ) => first == second && first_causality != second_causality,
        (
            PortType::PowerRead(first),
            PortType::Power(second, _) | PortType::PowerMulti(second, _),
        )
        | (
            PortType::Power(first, _) | PortType::PowerMulti(first, _),
            PortType::PowerRead(second),
        ) => first == second,
        (
            PortType::PetriNet(first_causality) | PortType::PetriNetMulti(first_causality),
            PortType::PetriNet(second_causality) | PortType::PetriNetMulti(second_causality),
        ) => first_causality != second_causality,
        _ => false,
    }
}

/// Returns whether an exposed interface port can be wired to a nested port.
///
/// The role, causality, and domain must be equal. An exposed single port may
/// also attach to a nested multiport of the same role, causality, and domain
/// (`power-c` to `power-c-multi`, `power-q` to `power-q-multi`, `input` to
/// `input-multi`, `petri-net-c` to `petri-net-c-multi`, `petri-net-q` to
/// `petri-net-q-multi`), using one of its subports; from outside it remains a
/// single port. The check is directional: a nested single port never matches an
/// exposed multiport.
/// Unknown placeholders are not valid matches.
#[must_use]
pub fn interface_matches(exposed: PortType, nested: PortType) -> bool {
    match (exposed, nested) {
        (PortType::Unknown, _) => false,
        (
            PortType::Power(exposed, exposed_causality),
            PortType::PowerMulti(nested, nested_causality),
        ) => exposed == nested && exposed_causality == nested_causality,
        (PortType::Input(exposed), PortType::InputMulti(nested)) => exposed == nested,
        (PortType::PetriNet(exposed_causality), PortType::PetriNetMulti(nested_causality)) => {
            exposed_causality == nested_causality
        }
        _ => exposed == nested,
    }
}

#[cfg(test)]
mod tests {
    use super::{can_connect, interface_matches};
    use crate::port::{PortCausality, PortType, PowerKind, SignalKind};

    fn all_port_types() -> Vec<(PortType, &'static str)> {
        let mut types = vec![
            (PortType::PetriNet(PortCausality::C), "petri_net"),
            (PortType::PetriNet(PortCausality::Q), "petri_net"),
            (PortType::PetriNetMulti(PortCausality::C), "petri_net"),
            (PortType::PetriNetMulti(PortCausality::Q), "petri_net"),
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
                (PortType::Power(kind, PortCausality::C), id),
                (PortType::Power(kind, PortCausality::Q), id),
                (PortType::PowerMulti(kind, PortCausality::C), id),
                (PortType::PowerMulti(kind, PortCausality::Q), id),
                (PortType::PowerRead(kind), id),
            ]);
        }
        types
    }

    #[test]
    fn all_type_pairs_have_exact_compatibility_and_interface_matching() {
        let types = all_port_types();
        assert_eq!(types.len(), 56);
        let mut compatible = 0;
        let mut interface_matches_count = 0;
        for &(first, first_domain) in &types {
            for &(second, second_domain) in &types {
                let expected = first_domain != "unknown"
                    && first_domain == second_domain
                    && !(first.is_multi_port() && second.is_multi_port())
                    && matches!(
                        (first.as_str(), second.as_str()),
                        ("input" | "input-multi", "output")
                            | ("output", "input" | "input-multi")
                            | ("bidirectional-signal", "bidirectional-signal")
                            | ("power-c" | "power-c-multi", "power-q" | "power-q-multi")
                            | ("power-q" | "power-q-multi", "power-c" | "power-c-multi")
                            | (
                                "power-read",
                                "power-c" | "power-q" | "power-c-multi" | "power-q-multi"
                            )
                            | (
                                "power-c" | "power-q" | "power-c-multi" | "power-q-multi",
                                "power-read"
                            )
                            | (
                                "petri-net-c" | "petri-net-c-multi",
                                "petri-net-q" | "petri-net-q-multi"
                            )
                            | (
                                "petri-net-q" | "petri-net-q-multi",
                                "petri-net-c" | "petri-net-c-multi"
                            )
                    );
                assert_eq!(can_connect(first, second), expected, "{first:?}/{second:?}");
                assert_eq!(can_connect(first, second), can_connect(second, first));
                if expected {
                    compatible += 1;
                }
                let matches = first_domain != "unknown"
                    && (first == second
                        || (first_domain == second_domain
                            && matches!(
                                (first.as_str(), second.as_str()),
                                ("power-c", "power-c-multi")
                                    | ("power-q", "power-q-multi")
                                    | ("input", "input-multi")
                                    | ("petri-net-c", "petri-net-c-multi")
                                    | ("petri-net-q", "petri-net-q-multi")
                            )));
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
        assert_eq!(compatible, 124);
        assert_eq!(interface_matches_count, 75);
    }
}
