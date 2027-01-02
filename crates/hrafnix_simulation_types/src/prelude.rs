//! Convenience re-exports for [`hrafnix_simulation_types`](crate).

pub use crate::component::{SimulationComponent, SimulationComponentKind};
pub use crate::context::{
    ComponentPortBindings, MultiPortBinding, MultiPortHandle, PortAccessError, PortData,
    PortHandle, SimulationContext, SinglePortBinding, ensure_finite,
};
pub use crate::delay_buffer::{
    MAX_DELAY_BUFFER_BYTES, MAX_DELAY_BUFFER_SAMPLES, allocate_delay_buffer,
};
pub use crate::model::SimulationModel;
pub use crate::node::{SimulationEndpoint, SimulationNode};
pub use crate::node_data::{
    ElectricNodeData, HydraulicNodeData, HydraulicTemperatureNodeData, NodeData, NodeId, NodeKind,
    PetriNetNodeData, PlanarMechanicalNodeData, PneumaticNodeData, RotationalMechanicalNodeData,
    TranslationalMechanicalNodeData,
};
pub use crate::traits::{CComponent, PetriNetComponent, QComponent, SignalComponent};
pub use crate::waveform::{elapsed_cycles_mod_one_signed, is_periodic_pulse_high};
