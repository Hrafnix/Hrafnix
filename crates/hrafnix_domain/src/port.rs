/// A connection role together with a domain supported by that role.
///
/// Signal roles accept only [`SignalKind`], power roles accept only [`PowerKind`],
/// and Petri-net roles carry discrete state and token flow. Component boundaries
/// use the same concrete types. [`PortType::Unknown`] is a temporary in-memory
/// placeholder that must be resolved before saving.
///
/// A power domain cannot be used with a signal role:
///
/// ```compile_fail
/// use hrafnix_domain::port::{PortType, PowerKind};
///
/// let _ = PortType::Input(PowerKind::Hydraulic);
/// ```
///
/// A signal domain cannot be used with a power role:
///
/// ```compile_fail
/// use hrafnix_domain::port::{PortType, SignalKind};
///
/// let _ = PortType::Power(SignalKind::Scalar);
/// ```
///
/// Petri-net connections are not physical power connections:
///
/// ```compile_fail
/// use hrafnix_domain::port::PortType;
///
/// let _ = PortType::Power(PortType::PetriNet);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortType {
    /// Receives a signal.
    Input(SignalKind),
    /// Emits a signal.
    Output(SignalKind),
    /// Exchanges physical power.
    Power(PowerKind),
    /// Exchanges signals in both directions.
    BidirectionalSignal(SignalKind),
    /// Contains multiple power subports.
    PowerMulti(PowerKind),
    /// Observes a physical power node without imposing power causality.
    PowerRead(PowerKind),
    /// Contains multiple signal-input subports.
    InputMulti(SignalKind),
    /// Exchanges discrete Petri-net state and token flow.
    PetriNet,
    /// Contains multiple Petri-net subports.
    PetriNetMulti,
    /// A temporary untyped placeholder that fails validation and cannot be saved.
    Unknown,
}

impl PortType {
    /// Returns whether each connection to this port gets its own subport.
    #[must_use]
    pub const fn is_multi_port(self) -> bool {
        matches!(
            self,
            Self::PowerMulti(_) | Self::InputMulti(_) | Self::PetriNetMulti
        )
    }

    /// Returns the stable string representation of this connection's role.
    ///
    /// `unknown` is reserved for the temporary placeholder, not saved files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Input(_) => "input",
            Self::Output(_) => "output",
            Self::Power(_) => "power",
            Self::BidirectionalSignal(_) => "bidirectional-signal",
            Self::PowerMulti(_) => "power-multi",
            Self::PowerRead(_) => "power-read",
            Self::InputMulti(_) => "input-multi",
            Self::PetriNet => "petri-net",
            Self::PetriNetMulti => "petri-net-multi",
            Self::Unknown => "unknown",
        }
    }
}

/// A domain that can be carried by a signal port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalKind {
    /// A scalar signal.
    Scalar,
    /// A dynamically sized multidimensional signal.
    NDimensional,
    /// A two-dimensional signal.
    TwoDimensional,
    /// A three-dimensional signal.
    ThreeDimensional,
}

impl SignalKind {
    /// Every signal kind, in declaration order.
    pub const ALL: [Self; 4] = [
        Self::Scalar,
        Self::NDimensional,
        Self::TwoDimensional,
        Self::ThreeDimensional,
    ];

    /// Returns the signal kind with the given stable identifier.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "signal" => Some(Self::Scalar),
            "signal_nd" => Some(Self::NDimensional),
            "signal_2d" => Some(Self::TwoDimensional),
            "signal_3d" => Some(Self::ThreeDimensional),
            _ => None,
        }
    }

    /// Returns the stable string representation of this signal kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Scalar => "signal",
            Self::NDimensional => "signal_nd",
            Self::TwoDimensional => "signal_2d",
            Self::ThreeDimensional => "signal_3d",
        }
    }
}

/// A physical domain that can be carried by a power port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerKind {
    /// Hydraulic pressure and fluid flow.
    Hydraulic,
    /// Temperature-aware hydraulics.
    HydraulicTemperature,
    /// Pneumatic pressure, energy flow, and mass flow.
    Pneumatic,
    /// Translational force and velocity.
    TranslationalMechanical,
    /// Rotational torque and angular velocity.
    RotationalMechanical,
    /// Electric voltage and current.
    Electric,
    /// Planar mechanical force, velocity, and torque.
    PlanarMechanical,
}

impl PowerKind {
    /// Every power kind, in declaration order.
    pub const ALL: [Self; 7] = [
        Self::Hydraulic,
        Self::HydraulicTemperature,
        Self::Pneumatic,
        Self::TranslationalMechanical,
        Self::RotationalMechanical,
        Self::Electric,
        Self::PlanarMechanical,
    ];

    /// Returns the power kind with the given stable identifier.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "hydraulic" => Some(Self::Hydraulic),
            "hydraulic_temperature" => Some(Self::HydraulicTemperature),
            "pneumatic" => Some(Self::Pneumatic),
            "translational_mechanical" => Some(Self::TranslationalMechanical),
            "rotational_mechanical" => Some(Self::RotationalMechanical),
            "electric" => Some(Self::Electric),
            "planar_mechanical" => Some(Self::PlanarMechanical),
            _ => None,
        }
    }

    /// Returns the stable string representation of this power kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hydraulic => "hydraulic",
            Self::HydraulicTemperature => "hydraulic_temperature",
            Self::Pneumatic => "pneumatic",
            Self::TranslationalMechanical => "translational_mechanical",
            Self::RotationalMechanical => "rotational_mechanical",
            Self::Electric => "electric",
            Self::PlanarMechanical => "planar_mechanical",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PortType, PowerKind, SignalKind};

    #[test]
    fn signal_identifiers_round_trip_only_within_signal_domains() {
        for (kind, id) in [
            (SignalKind::Scalar, "signal"),
            (SignalKind::NDimensional, "signal_nd"),
            (SignalKind::TwoDimensional, "signal_2d"),
            (SignalKind::ThreeDimensional, "signal_3d"),
        ] {
            assert_eq!(kind.as_str(), id);
            assert_eq!(SignalKind::from_id(id), Some(kind));
            assert_eq!(PowerKind::from_id(id), None);
        }
    }

    #[test]
    fn power_identifiers_round_trip_only_within_power_domains() {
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
            assert_eq!(kind.as_str(), id);
            assert_eq!(PowerKind::from_id(id), Some(kind));
            assert_eq!(SignalKind::from_id(id), None);
        }
    }

    #[test]
    fn port_types_have_stable_role_identifiers() {
        let signal = SignalKind::TwoDimensional;
        let power = PowerKind::Hydraulic;
        for (port_type, role) in [
            (PortType::Input(signal), "input"),
            (PortType::Output(signal), "output"),
            (PortType::Power(power), "power"),
            (
                PortType::BidirectionalSignal(signal),
                "bidirectional-signal",
            ),
            (PortType::PowerMulti(power), "power-multi"),
            (PortType::PowerRead(power), "power-read"),
            (PortType::InputMulti(signal), "input-multi"),
            (PortType::PetriNet, "petri-net"),
            (PortType::PetriNetMulti, "petri-net-multi"),
            (PortType::Unknown, "unknown"),
        ] {
            assert_eq!(port_type.as_str(), role);
        }
    }

    #[test]
    fn petri_net_is_neither_a_signal_nor_a_power_domain() {
        assert_eq!(SignalKind::from_id("petri_net"), None);
        assert_eq!(PowerKind::from_id("petri_net"), None);
    }

    #[test]
    fn unknown_identifier_returns_none() {
        for id in [
            "unknown",
            "empty",
            "",
            "Signal",
            "signal_input",
            "signal_output",
            "modelica",
        ] {
            assert_eq!(SignalKind::from_id(id), None, "{id}");
            assert_eq!(PowerKind::from_id(id), None, "{id}");
        }
    }
}
