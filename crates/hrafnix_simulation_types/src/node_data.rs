//! Typed runtime storage for shared simulation nodes across signal, power (TLM), and Petri-net domains.

use hrafnix_domain::port::{PortType, PowerKind, SignalKind};
use std::sync::Arc;

/// Dense identifier referencing a runtime [`NodeData`] slot in a simulation's node store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(usize);

impl NodeId {
    /// Creates a node identifier from its zero-based index.
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// Returns the zero-based index of this node in the simulation's node store.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Domain classification of a runtime simulation node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// A directional or bidirectional signal node.
    Signal(SignalKind),
    /// A physical Transmission Line Modeling (TLM) power node.
    Power(PowerKind),
    /// A discrete Petri-net node.
    PetriNet,
}

impl NodeKind {
    /// Derives the runtime [`NodeKind`] carried by a [`PortType`].
    ///
    /// Returns `None` for [`PortType::Unknown`].
    #[must_use]
    pub const fn from_port_type(port_type: PortType) -> Option<Self> {
        match port_type {
            PortType::Input(kind)
            | PortType::Output(kind)
            | PortType::BidirectionalSignal(kind)
            | PortType::InputMulti(kind) => Some(Self::Signal(kind)),
            PortType::Power(kind, _)
            | PortType::PowerMulti(kind, _)
            | PortType::PowerRead(kind) => Some(Self::Power(kind)),
            PortType::PetriNet(_) | PortType::PetriNetMulti(_) => Some(Self::PetriNet),
            PortType::Unknown => None,
        }
    }

    /// Returns the stable string identifier for this node kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Signal(kind) => kind.as_str(),
            Self::Power(kind) => kind.as_str(),
            Self::PetriNet => "petri_net",
        }
    }

    /// Constructs default-initialized [`NodeData`] for this node kind.
    #[must_use]
    pub fn default_data(self) -> NodeData {
        NodeData::from_kind(self)
    }
}

/// Runtime TLM variables for a hydraulic power node.
#[derive(Debug, Clone, PartialEq)]
pub struct HydraulicNodeData {
    /// Volumetric fluid flow (`m^3/s`).
    pub flow: f64,
    /// Fluid pressure (`Pa`).
    pub pressure: f64,
    /// Fluid temperature (`K`).
    pub temperature: f64,
    /// TLM wave variable `c` (`Pa`).
    pub wave_variable: f64,
    /// TLM characteristic impedance `Zc` (`Pa*s/m^3`).
    pub char_impedance: f64,
    /// Thermal heat flow (`W`).
    pub heat_flow: f64,
}

impl HydraulicNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &[
        "flow",
        "pressure",
        "temperature",
        "wave_variable",
        "char_impedance",
        "heat_flow",
    ];

    /// Creates a hydraulic node initialized to atmospheric pressure (`100_000 Pa`) and `293 K`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            flow: 0.0,
            pressure: 100_000.0,
            temperature: 293.0,
            wave_variable: 100_000.0,
            char_impedance: 0.0,
            heat_flow: 0.0,
        }
    }
}

impl Default for HydraulicNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime TLM variables for a temperature-aware hydraulic power node.
#[derive(Debug, Clone, PartialEq)]
pub struct HydraulicTemperatureNodeData {
    /// Volumetric fluid flow (`m^3/s`).
    pub flow: f64,
    /// Fluid pressure (`Pa`).
    pub pressure: f64,
    /// Fluid temperature (`K`).
    pub temperature: f64,
    /// TLM wave variable `c` (`Pa`).
    pub wave_variable: f64,
    /// TLM characteristic impedance `Zc` (`Pa*s/m^3`).
    pub char_impedance: f64,
    /// Thermal heat flow (`W`).
    pub heat_flow: f64,
}

impl HydraulicTemperatureNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &[
        "flow",
        "pressure",
        "temperature",
        "wave_variable",
        "char_impedance",
        "heat_flow",
    ];

    /// Creates a temperature-aware hydraulic node initialized to `100_000 Pa` and `293 K`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            flow: 0.0,
            pressure: 100_000.0,
            temperature: 293.0,
            wave_variable: 100_000.0,
            char_impedance: 0.0,
            heat_flow: 0.0,
        }
    }
}

impl Default for HydraulicTemperatureNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime TLM variables for a pneumatic power node.
#[derive(Debug, Clone, PartialEq)]
pub struct PneumaticNodeData {
    /// Energy flow (`J/s`).
    pub energy_flow: f64,
    /// Gas pressure (`Pa`).
    pub pressure: f64,
    /// Pressure TLM wave variable `c` (`Pa`).
    pub wave_variable: f64,
    /// Pressure TLM characteristic impedance `Zc` (`s/m^3`).
    pub char_impedance: f64,
    /// Mass flow (`kg/s`).
    pub mass_flow: f64,
    /// Gas density (`kg/m^3`).
    pub density: f64,
    /// Density TLM wave variable `c_rho` (`kg/m^3`).
    pub density_wave_variable: f64,
    /// Density TLM characteristic impedance `Zc_rho` (`s/m^3`).
    pub density_char_impedance: f64,
    /// Gas temperature (`K`).
    pub temperature: f64,
}

impl PneumaticNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &[
        "energy_flow",
        "pressure",
        "wave_variable",
        "char_impedance",
        "mass_flow",
        "density",
        "density_wave_variable",
        "density_char_impedance",
        "temperature",
    ];

    /// Creates a pneumatic node initialized to standard air (`100_000 Pa`, `1.225 kg/m^3`, `293 K`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            energy_flow: 0.0,
            pressure: 100_000.0,
            wave_variable: 100_000.0,
            char_impedance: 0.0,
            mass_flow: 0.0,
            density: 1.225,
            density_wave_variable: 1.225,
            density_char_impedance: 0.0,
            temperature: 293.0,
        }
    }
}

impl Default for PneumaticNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime TLM variables for a 1D translational mechanical power node.
#[derive(Debug, Clone, PartialEq)]
pub struct TranslationalMechanicalNodeData {
    /// Linear velocity (`m/s`).
    pub velocity: f64,
    /// Linear force (`N`).
    pub force: f64,
    /// Linear position (`m`).
    pub position: f64,
    /// TLM wave variable `c` (`N`).
    pub wave_variable: f64,
    /// TLM characteristic impedance `Zc` (`N*s/m`).
    pub char_impedance: f64,
    /// Equivalent mass (`kg`).
    pub equivalent_mass: f64,
}

impl TranslationalMechanicalNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &[
        "velocity",
        "force",
        "position",
        "wave_variable",
        "char_impedance",
        "equivalent_mass",
    ];

    /// Creates a translational mechanical node with default unit equivalent mass (`1.0 kg`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            velocity: 0.0,
            force: 0.0,
            position: 0.0,
            wave_variable: 0.0,
            char_impedance: 0.0,
            equivalent_mass: 1.0,
        }
    }
}

impl Default for TranslationalMechanicalNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime TLM variables for a 1D rotational mechanical power node.
#[derive(Debug, Clone, PartialEq)]
pub struct RotationalMechanicalNodeData {
    /// Angular velocity (`rad/s`).
    pub angular_velocity: f64,
    /// Torque (`N*m`).
    pub torque: f64,
    /// Angular position (`rad`).
    pub angle: f64,
    /// TLM wave variable `c` (`N*m`).
    pub wave_variable: f64,
    /// TLM characteristic impedance `Zc` (`N*m*s/rad`).
    pub char_impedance: f64,
    /// Equivalent moment of inertia (`kg*m^2`).
    pub equivalent_inertia: f64,
}

impl RotationalMechanicalNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &[
        "angular_velocity",
        "torque",
        "angle",
        "wave_variable",
        "char_impedance",
        "equivalent_inertia",
    ];

    /// Creates a rotational mechanical node with default unit equivalent inertia (`1.0 kg*m^2`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            angular_velocity: 0.0,
            torque: 0.0,
            angle: 0.0,
            wave_variable: 0.0,
            char_impedance: 0.0,
            equivalent_inertia: 1.0,
        }
    }
}

impl Default for RotationalMechanicalNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime TLM variables for an electrical power node.
#[derive(Debug, Clone, PartialEq)]
pub struct ElectricNodeData {
    /// Electrical potential (`V`).
    pub voltage: f64,
    /// Electrical current (`A`).
    pub current: f64,
    /// TLM wave variable `c` (`V`).
    pub wave_variable: f64,
    /// TLM characteristic impedance `Zc` (`V/A`).
    pub char_impedance: f64,
}

impl ElectricNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] =
        &["voltage", "current", "wave_variable", "char_impedance"];

    /// Creates a zero-initialized electrical node.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            voltage: 0.0,
            current: 0.0,
            wave_variable: 0.0,
            char_impedance: 0.0,
        }
    }
}

impl Default for ElectricNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime TLM variables for a 2D planar mechanical power node (rotational + X + Y axes).
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarMechanicalNodeData {
    /// Rotational angle (`rad`).
    pub angle_r: f64,
    /// Rotational angular velocity (`rad/s`).
    pub angular_velocity_r: f64,
    /// Rotational torque (`N*m`).
    pub torque_r: f64,
    /// Rotational TLM wave variable `cr` (`N*m`).
    pub wave_variable_r: f64,
    /// Rotational TLM characteristic impedance `Zcr`.
    pub char_impedance_r: f64,
    /// Rotational equivalent inertia (`kg*m^2`).
    pub equivalent_inertia_r: f64,
    /// X-axis position (`m`).
    pub position_x: f64,
    /// X-axis velocity (`m/s`).
    pub velocity_x: f64,
    /// X-axis force (`N`).
    pub force_x: f64,
    /// X-axis TLM wave variable `cx` (`N`).
    pub wave_variable_x: f64,
    /// X-axis TLM characteristic impedance `Zcx` (`N*s/m`).
    pub char_impedance_x: f64,
    /// X-axis equivalent mass (`kg`).
    pub equivalent_mass_x: f64,
    /// Y-axis position (`m`).
    pub position_y: f64,
    /// Y-axis velocity (`m/s`).
    pub velocity_y: f64,
    /// Y-axis force (`N`).
    pub force_y: f64,
    /// Y-axis TLM wave variable `cy` (`N`).
    pub wave_variable_y: f64,
    /// Y-axis TLM characteristic impedance `Zcy` (`N*s/m`).
    pub char_impedance_y: f64,
    /// Y-axis equivalent mass (`kg`).
    pub equivalent_mass_y: f64,
}

impl PlanarMechanicalNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &[
        "angle_r",
        "angular_velocity_r",
        "torque_r",
        "wave_variable_r",
        "char_impedance_r",
        "equivalent_inertia_r",
        "position_x",
        "velocity_x",
        "force_x",
        "wave_variable_x",
        "char_impedance_x",
        "equivalent_mass_x",
        "position_y",
        "velocity_y",
        "force_y",
        "wave_variable_y",
        "char_impedance_y",
        "equivalent_mass_y",
    ];

    /// Creates a planar mechanical node with unit default equivalent inertia and masses.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            angle_r: 0.0,
            angular_velocity_r: 0.0,
            torque_r: 0.0,
            wave_variable_r: 0.0,
            char_impedance_r: 0.0,
            equivalent_inertia_r: 1.0,
            position_x: 0.0,
            velocity_x: 0.0,
            force_x: 0.0,
            wave_variable_x: 0.0,
            char_impedance_x: 0.0,
            equivalent_mass_x: 1.0,
            position_y: 0.0,
            velocity_y: 0.0,
            force_y: 0.0,
            wave_variable_y: 0.0,
            char_impedance_y: 0.0,
            equivalent_mass_y: 1.0,
        }
    }
}

impl Default for PlanarMechanicalNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Runtime variables for a discrete Petri-net node.
#[derive(Debug, Clone, PartialEq)]
pub struct PetriNetNodeData {
    /// Discrete place/token state.
    pub state: f64,
    /// Discrete transition token flow.
    pub flow: f64,
}

impl PetriNetNodeData {
    /// Ordered variable names for logging and Zarr serialization.
    pub const FIELD_NAMES: &'static [&'static str] = &["state", "flow"];

    /// Creates a zero-initialized Petri-net node.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: 0.0,
            flow: 0.0,
        }
    }
}

impl Default for PetriNetNodeData {
    fn default() -> Self {
        Self::new()
    }
}

/// Field names for a scalar signal node.
const SIGNAL_SCALAR_FIELDS: &[&str] = &["value"];
/// Field names for a 2D signal node.
const SIGNAL_2D_FIELDS: &[&str] = &["v0", "v1"];
/// Field names for a 3D signal node.
const SIGNAL_3D_FIELDS: &[&str] = &["v0", "v1", "v2"];

/// Typed runtime storage for a single simulation node.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeData {
    /// A scalar floating-point signal.
    SignalScalar(f64),
    /// A fixed 2D floating-point signal.
    Signal2D([f64; 2]),
    /// A fixed 3D floating-point signal.
    Signal3D([f64; 3]),
    /// A dynamically sized N-dimensional floating-point signal with copy-on-write storage.
    SignalND(Arc<Vec<f64>>),
    /// A hydraulic TLM power node.
    Hydraulic(HydraulicNodeData),
    /// A temperature-aware hydraulic TLM power node.
    HydraulicTemperature(HydraulicTemperatureNodeData),
    /// A pneumatic TLM power node.
    Pneumatic(PneumaticNodeData),
    /// A 1D translational mechanical TLM power node.
    TranslationalMechanical(TranslationalMechanicalNodeData),
    /// A 1D rotational mechanical TLM power node.
    RotationalMechanical(RotationalMechanicalNodeData),
    /// An electrical TLM power node.
    Electric(ElectricNodeData),
    /// A 2D planar mechanical TLM power node.
    PlanarMechanical(PlanarMechanicalNodeData),
    /// A discrete Petri-net node.
    PetriNet(PetriNetNodeData),
}

impl NodeData {
    /// Creates default-initialized runtime storage for `kind`.
    #[must_use]
    pub fn from_kind(kind: NodeKind) -> Self {
        match kind {
            NodeKind::Signal(SignalKind::Scalar) => Self::SignalScalar(0.0),
            NodeKind::Signal(SignalKind::TwoDimensional) => Self::Signal2D([0.0; 2]),
            NodeKind::Signal(SignalKind::ThreeDimensional) => Self::Signal3D([0.0; 3]),
            NodeKind::Signal(SignalKind::NDimensional) => Self::SignalND(Arc::default()),
            NodeKind::Power(PowerKind::Hydraulic) => Self::Hydraulic(HydraulicNodeData::new()),
            NodeKind::Power(PowerKind::HydraulicTemperature) => {
                Self::HydraulicTemperature(HydraulicTemperatureNodeData::new())
            }
            NodeKind::Power(PowerKind::Pneumatic) => Self::Pneumatic(PneumaticNodeData::new()),
            NodeKind::Power(PowerKind::TranslationalMechanical) => {
                Self::TranslationalMechanical(TranslationalMechanicalNodeData::new())
            }
            NodeKind::Power(PowerKind::RotationalMechanical) => {
                Self::RotationalMechanical(RotationalMechanicalNodeData::new())
            }
            NodeKind::Power(PowerKind::Electric) => Self::Electric(ElectricNodeData::new()),
            NodeKind::Power(PowerKind::PlanarMechanical) => {
                Self::PlanarMechanical(PlanarMechanicalNodeData::new())
            }
            NodeKind::PetriNet => Self::PetriNet(PetriNetNodeData::new()),
        }
    }

    /// Returns the domain classification of this node's data.
    #[must_use]
    pub const fn kind(&self) -> NodeKind {
        match self {
            Self::SignalScalar(_) => NodeKind::Signal(SignalKind::Scalar),
            Self::Signal2D(_) => NodeKind::Signal(SignalKind::TwoDimensional),
            Self::Signal3D(_) => NodeKind::Signal(SignalKind::ThreeDimensional),
            Self::SignalND(_) => NodeKind::Signal(SignalKind::NDimensional),
            Self::Hydraulic(_) => NodeKind::Power(PowerKind::Hydraulic),
            Self::HydraulicTemperature(_) => NodeKind::Power(PowerKind::HydraulicTemperature),
            Self::Pneumatic(_) => NodeKind::Power(PowerKind::Pneumatic),
            Self::TranslationalMechanical(_) => NodeKind::Power(PowerKind::TranslationalMechanical),
            Self::RotationalMechanical(_) => NodeKind::Power(PowerKind::RotationalMechanical),
            Self::Electric(_) => NodeKind::Power(PowerKind::Electric),
            Self::PlanarMechanical(_) => NodeKind::Power(PowerKind::PlanarMechanical),
            Self::PetriNet(_) => NodeKind::PetriNet,
        }
    }

    /// Returns static field names for fixed-schema nodes, or `None` for dynamically sized
    /// [`NodeData::SignalND`] nodes.
    #[must_use]
    pub const fn static_field_names(&self) -> Option<&'static [&'static str]> {
        match self {
            Self::SignalScalar(_) => Some(SIGNAL_SCALAR_FIELDS),
            Self::Signal2D(_) => Some(SIGNAL_2D_FIELDS),
            Self::Signal3D(_) => Some(SIGNAL_3D_FIELDS),
            Self::SignalND(_) => None,
            Self::Hydraulic(_) => Some(HydraulicNodeData::FIELD_NAMES),
            Self::HydraulicTemperature(_) => Some(HydraulicTemperatureNodeData::FIELD_NAMES),
            Self::Pneumatic(_) => Some(PneumaticNodeData::FIELD_NAMES),
            Self::TranslationalMechanical(_) => Some(TranslationalMechanicalNodeData::FIELD_NAMES),
            Self::RotationalMechanical(_) => Some(RotationalMechanicalNodeData::FIELD_NAMES),
            Self::Electric(_) => Some(ElectricNodeData::FIELD_NAMES),
            Self::PlanarMechanical(_) => Some(PlanarMechanicalNodeData::FIELD_NAMES),
            Self::PetriNet(_) => Some(PetriNetNodeData::FIELD_NAMES),
        }
    }

    /// Returns the number of scalar `f64` values emitted by [`Self::append_field_values`].
    #[must_use]
    pub fn field_count(&self) -> usize {
        match self {
            Self::SignalScalar(_) => SIGNAL_SCALAR_FIELDS.len(),
            Self::Signal2D(_) => SIGNAL_2D_FIELDS.len(),
            Self::Signal3D(_) => SIGNAL_3D_FIELDS.len(),
            Self::SignalND(values) => values.len(),
            Self::Hydraulic(_) => HydraulicNodeData::FIELD_NAMES.len(),
            Self::HydraulicTemperature(_) => HydraulicTemperatureNodeData::FIELD_NAMES.len(),
            Self::Pneumatic(_) => PneumaticNodeData::FIELD_NAMES.len(),
            Self::TranslationalMechanical(_) => TranslationalMechanicalNodeData::FIELD_NAMES.len(),
            Self::RotationalMechanical(_) => RotationalMechanicalNodeData::FIELD_NAMES.len(),
            Self::Electric(_) => ElectricNodeData::FIELD_NAMES.len(),
            Self::PlanarMechanical(_) => PlanarMechanicalNodeData::FIELD_NAMES.len(),
            Self::PetriNet(_) => PetriNetNodeData::FIELD_NAMES.len(),
        }
    }

    /// Appends all scalar variable values in canonical field order to `out` for logging/Zarr output.
    pub fn append_field_values(&self, out: &mut Vec<f64>) {
        match self {
            Self::SignalScalar(value) => out.push(*value),
            Self::Signal2D(values) => out.extend_from_slice(values),
            Self::Signal3D(values) => out.extend_from_slice(values),
            Self::SignalND(values) => out.extend_from_slice(values),
            Self::Hydraulic(data) => out.extend_from_slice(&[
                data.flow,
                data.pressure,
                data.temperature,
                data.wave_variable,
                data.char_impedance,
                data.heat_flow,
            ]),
            Self::HydraulicTemperature(data) => out.extend_from_slice(&[
                data.flow,
                data.pressure,
                data.temperature,
                data.wave_variable,
                data.char_impedance,
                data.heat_flow,
            ]),
            Self::Pneumatic(data) => out.extend_from_slice(&[
                data.energy_flow,
                data.pressure,
                data.wave_variable,
                data.char_impedance,
                data.mass_flow,
                data.density,
                data.density_wave_variable,
                data.density_char_impedance,
                data.temperature,
            ]),
            Self::TranslationalMechanical(data) => out.extend_from_slice(&[
                data.velocity,
                data.force,
                data.position,
                data.wave_variable,
                data.char_impedance,
                data.equivalent_mass,
            ]),
            Self::RotationalMechanical(data) => out.extend_from_slice(&[
                data.angular_velocity,
                data.torque,
                data.angle,
                data.wave_variable,
                data.char_impedance,
                data.equivalent_inertia,
            ]),
            Self::Electric(data) => out.extend_from_slice(&[
                data.voltage,
                data.current,
                data.wave_variable,
                data.char_impedance,
            ]),
            Self::PlanarMechanical(data) => out.extend_from_slice(&[
                data.angle_r,
                data.angular_velocity_r,
                data.torque_r,
                data.wave_variable_r,
                data.char_impedance_r,
                data.equivalent_inertia_r,
                data.position_x,
                data.velocity_x,
                data.force_x,
                data.wave_variable_x,
                data.char_impedance_x,
                data.equivalent_mass_x,
                data.position_y,
                data.velocity_y,
                data.force_y,
                data.wave_variable_y,
                data.char_impedance_y,
                data.equivalent_mass_y,
            ]),
            Self::PetriNet(data) => out.extend_from_slice(&[data.state, data.flow]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_domain::port::PortCausality;

    #[test]
    fn node_kind_maps_all_known_port_types_and_rejects_unknown() {
        assert_eq!(
            NodeKind::from_port_type(PortType::Input(SignalKind::Scalar)),
            Some(NodeKind::Signal(SignalKind::Scalar))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::Output(SignalKind::TwoDimensional)),
            Some(NodeKind::Signal(SignalKind::TwoDimensional))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::BidirectionalSignal(SignalKind::ThreeDimensional)),
            Some(NodeKind::Signal(SignalKind::ThreeDimensional))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::InputMulti(SignalKind::NDimensional)),
            Some(NodeKind::Signal(SignalKind::NDimensional))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::Power(PowerKind::Hydraulic, PortCausality::C)),
            Some(NodeKind::Power(PowerKind::Hydraulic))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::PowerMulti(PowerKind::Electric, PortCausality::Q)),
            Some(NodeKind::Power(PowerKind::Electric))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::PowerRead(PowerKind::Pneumatic)),
            Some(NodeKind::Power(PowerKind::Pneumatic))
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::PetriNet(PortCausality::C)),
            Some(NodeKind::PetriNet)
        );
        assert_eq!(
            NodeKind::from_port_type(PortType::PetriNetMulti(PortCausality::Q)),
            Some(NodeKind::PetriNet)
        );
        assert_eq!(NodeKind::from_port_type(PortType::Unknown), None);
    }

    #[test]
    fn node_data_field_counts_match_emitted_values_for_all_kinds() {
        let mut kinds = Vec::new();
        for signal in SignalKind::ALL {
            kinds.push(NodeKind::Signal(signal));
        }
        for power in PowerKind::ALL {
            kinds.push(NodeKind::Power(power));
        }
        kinds.push(NodeKind::PetriNet);

        for kind in kinds {
            let mut data = kind.default_data();
            assert_eq!(data.kind(), kind);
            if let NodeData::SignalND(ref mut values) = data {
                Arc::make_mut(values).extend_from_slice(&[1.0, 2.0, 3.0, 4.0]);
            }

            let mut out = Vec::new();
            data.append_field_values(&mut out);
            assert_eq!(out.len(), data.field_count(), "kind={kind:?}");
            if let Some(names) = data.static_field_names() {
                assert_eq!(names.len(), out.len(), "kind={kind:?}");
            }
        }
    }

    #[test]
    fn physical_node_defaults_match_expected_baselines() {
        let hydraulic = HydraulicNodeData::default();
        assert_eq!(hydraulic.pressure, 100_000.0);
        assert_eq!(hydraulic.wave_variable, 100_000.0);
        assert_eq!(hydraulic.temperature, 293.0);

        let pneumatic = PneumaticNodeData::default();
        assert_eq!(pneumatic.pressure, 100_000.0);
        assert_eq!(pneumatic.density, 1.225);
        assert_eq!(pneumatic.temperature, 293.0);

        let translational = TranslationalMechanicalNodeData::default();
        assert_eq!(translational.equivalent_mass, 1.0);

        let rotational = RotationalMechanicalNodeData::default();
        assert_eq!(rotational.equivalent_inertia, 1.0);

        let planar = PlanarMechanicalNodeData::default();
        assert_eq!(planar.equivalent_inertia_r, 1.0);
        assert_eq!(planar.equivalent_mass_x, 1.0);
        assert_eq!(planar.equivalent_mass_y, 1.0);
    }
}
