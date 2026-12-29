//! Execution context, port bindings, and O(1) typed port accessors passed to simulation components.

use crate::model::SimulationModel;
use crate::node_data::{
    ElectricNodeData, HydraulicNodeData, HydraulicTemperatureNodeData, NodeData, NodeId, NodeKind,
    PetriNetNodeData, PlanarMechanicalNodeData, PneumaticNodeData, RotationalMechanicalNodeData,
    TranslationalMechanicalNodeData,
};
use hrafnix_domain::port::{PortCausality, PortType, PowerKind, SignalKind};
use hrafnix_keys::{ComponentPath, PortKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;
use std::fmt;

/// Relative tolerance for matching on-grid simulation timestamps (`2 * f64::EPSILON`),
/// covering fixed-step FMA and decimal rounding without firing distinctly future events early.
const TIME_BOUNDARY_TOLERANCE: f64 = f64::EPSILON * 2.0;

/// Timing and execution metadata for a simulation step.
///
/// When constructed by the simulation engine (`SimulationConfig`), all fields are validated
/// finite with `0.0 <= start_time < stop_time`, `time_step > 0.0`, at least 16 bits of
/// sub-step timestamp precision (`time_step >= 65_536 * ulp(final_time)`), and `time`
/// advancing strictly monotonically on the fixed grid `step.mul_add(time_step, start_time)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimulationContext {
    /// Current simulation time in seconds.
    time: f64,
    /// Fixed simulation time step in seconds.
    time_step: f64,
    /// Configured simulation start time in seconds.
    start_time: f64,
    /// Configured simulation stop time in seconds.
    stop_time: f64,
}

impl SimulationContext {
    /// Creates a new simulation context for the given timing values.
    #[must_use]
    pub const fn new(time: f64, time_step: f64, start_time: f64, stop_time: f64) -> Self {
        Self {
            time,
            time_step,
            start_time,
            stop_time,
        }
    }

    /// Returns the current simulation time in seconds.
    #[must_use]
    pub const fn time(&self) -> f64 {
        self.time
    }

    /// Returns the simulation time step in seconds.
    #[must_use]
    pub const fn time_step(&self) -> f64 {
        self.time_step
    }

    /// Returns the configured simulation start time in seconds.
    #[must_use]
    pub const fn start_time(&self) -> f64 {
        self.start_time
    }

    /// Returns the configured simulation stop time in seconds.
    #[must_use]
    pub const fn stop_time(&self) -> f64 {
        self.stop_time
    }

    /// Returns the bounded floating-point tolerance (in seconds) for comparing the current
    /// simulation time against `target_time`.
    ///
    /// Scales with `max(|self.time()|, |target_time|)` and is capped at half a positive timestep
    /// so adjacent fixed-step ticks never alias.
    #[must_use]
    pub fn time_tolerance(&self, target_time: f64) -> f64 {
        use std::ops::Mul;

        let relative = self
            .time
            .abs()
            .max(target_time.abs())
            .mul(TIME_BOUNDARY_TOLERANCE);
        if self.time_step > 0.0 {
            relative.min(self.time_step.mul(0.5))
        } else {
            relative
        }
    }

    /// Returns whether `self.time()` matches `target_time` as the current fixed-step grid tick
    /// (allowing only the single adjacent ULP in the direction of the exact FMA grid-rounding
    /// residual, without snapping off-grid or future targets).
    #[must_use]
    pub fn is_on_grid_match(&self, target_time: f64) -> bool {
        use std::ops::{Add, Div, Mul, Neg, Sub};

        if !self.time.is_finite() || !target_time.is_finite() {
            return false;
        }
        #[allow(clippy::float_cmp)]
        if self.time == target_time {
            return true;
        }
        if self.time_step <= 0.0 || self.time <= self.start_time {
            return false;
        }
        let tol = self.time_tolerance(target_time);
        if self.time.sub(target_time).abs() > tol {
            return false;
        }
        let grid_step = target_time.sub(self.start_time).div(self.time_step);
        if !grid_step.is_finite() {
            return false;
        }
        let nearest_step = grid_step.round();
        if nearest_step
            .mul_add(self.time_step, self.start_time)
            .to_bits()
            != self.time.to_bits()
        {
            return false;
        }
        // Compute the exact rounding residual `(start_time + nearest_step * time_step) - self.time`.
        let prod = nearest_step.mul(self.time_step);
        if !prod.is_finite() {
            return false;
        }
        let prod_err = nearest_step.mul_add(self.time_step, prod.neg());
        let sum_hi = self.start_time.add(prod);
        let bb = sum_hi.sub(self.start_time);
        let sum_err = self.start_time.sub(sum_hi.sub(bb)).add(prod.sub(bb));
        let grid_err = sum_hi.sub(self.time).add(sum_err).add(prod_err);
        if grid_err > 0.0 {
            self.time.next_up().to_bits() == target_time.to_bits()
        } else {
            grid_err < 0.0 && self.time.next_down().to_bits() == target_time.to_bits()
        }
    }

    /// Returns whether `self.time()` is at or past `target_time`, snapping only when `target_time`
    /// rounds onto the current fixed-step grid tick.
    #[must_use]
    pub fn is_at_or_after(&self, target_time: f64) -> bool {
        self.time >= target_time || self.is_on_grid_match(target_time)
    }
}

/// O(1) handle referencing a single port bound on a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PortHandle(usize);

impl PortHandle {
    /// Returns the dense index of this port in [`ComponentPortBindings`].
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// O(1) handle referencing a multiport bound on a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MultiPortHandle(usize);

impl MultiPortHandle {
    /// Returns the dense index of this multiport in [`ComponentPortBindings`].
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// Error returned when a component cannot access a simulation port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortAccessError {
    /// No port with the given name is bound on this component.
    UnknownPort(String),
    /// A single-port lookup matched a multiport.
    NotSinglePort(String),
    /// A multiport lookup matched a single port.
    NotMultiPort(String),
    /// The provided [`PortHandle`] or [`MultiPortHandle`] is out of bounds.
    InvalidHandle(usize),
    /// The requested subport index is out of bounds for the multiport.
    InvalidSubport {
        /// Dense multiport handle index.
        port_index: usize,
        /// Requested subport index.
        subport: usize,
    },
    /// The referenced [`NodeId`] does not exist in the backing node slice.
    InvalidNode(NodeId),
    /// The current TLM phase does not allow writing through this port.
    ReadOnlyPort(PortKey),
    /// The node's runtime domain does not match the typed accessor that was called.
    KindMismatch {
        /// Expected node domain.
        expected: NodeKind,
        /// Actual runtime node domain.
        actual: NodeKind,
    },
}

impl fmt::Display for PortAccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPort(name) => write!(f, "unknown simulation port '{name}'"),
            Self::NotSinglePort(name) => {
                write!(
                    f,
                    "simulation port '{name}' is a multiport, not a single port"
                )
            }
            Self::NotMultiPort(name) => {
                write!(
                    f,
                    "simulation port '{name}' is a single port, not a multiport"
                )
            }
            Self::InvalidHandle(index) => write!(f, "invalid simulation port handle {index}"),
            Self::InvalidSubport {
                port_index,
                subport,
            } => write!(
                f,
                "invalid subport {subport} for simulation multiport handle {port_index}"
            ),
            Self::InvalidNode(node_id) => {
                write!(f, "invalid simulation node id {}", node_id.index())
            }
            Self::ReadOnlyPort(port) => {
                write!(f, "simulation port '{port}' is read-only in this TLM phase")
            }
            Self::KindMismatch { expected, actual } => write!(
                f,
                "simulation node kind mismatch: expected '{}', got '{}'",
                expected.as_str(),
                actual.as_str()
            ),
        }
    }
}

impl std::error::Error for PortAccessError {}

impl From<PortAccessError> for MessageCollector {
    fn from(error: PortAccessError) -> Self {
        let mut collector = Self::new();
        let message = match error {
            PortAccessError::UnknownPort(name) => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_port_unknown",
            )
            .with_param("port", name)
            .build(),
            PortAccessError::NotSinglePort(name) => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_port_not_single",
            )
            .with_param("port", name)
            .build(),
            PortAccessError::NotMultiPort(name) => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_port_not_multi",
            )
            .with_param("port", name)
            .build(),
            PortAccessError::InvalidHandle(index) => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_port_invalid_handle",
            )
            .with_param("handle", index.to_string())
            .build(),
            PortAccessError::InvalidSubport {
                port_index,
                subport,
            } => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_port_invalid_subport",
            )
            .with_param("handle", port_index.to_string())
            .with_param("subport", subport.to_string())
            .build(),
            PortAccessError::InvalidNode(node_id) => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_node_invalid_id",
            )
            .with_param("node", node_id.index().to_string())
            .build(),
            PortAccessError::ReadOnlyPort(port) => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_port_read_only",
            )
            .with_param("port", port.as_str())
            .build(),
            PortAccessError::KindMismatch { expected, actual } => MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "simulation_node_kind_mismatch",
            )
            .with_param("expected", expected.as_str())
            .with_param("actual", actual.as_str())
            .build(),
        };
        collector.push(message);
        collector
    }
}

/// Binding of a single component port to a runtime node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SinglePortBinding {
    /// Port identifier on the component.
    key: PortKey,
    /// Runtime node backing this port.
    node_id: NodeId,
    /// Connection role, domain, and TLM causality.
    port_type: PortType,
    /// Whether this port is connected to at least one other endpoint.
    connected: bool,
}

impl SinglePortBinding {
    /// Creates a single-port binding.
    #[must_use]
    pub const fn new(key: PortKey, node_id: NodeId, port_type: PortType, connected: bool) -> Self {
        Self {
            key,
            node_id,
            port_type,
            connected,
        }
    }

    /// Returns the port identifier.
    #[must_use]
    pub const fn key(&self) -> &PortKey {
        &self.key
    }

    /// Returns the backing runtime node identifier.
    #[must_use]
    pub const fn node_id(&self) -> NodeId {
        self.node_id
    }

    /// Returns the port's role, domain, and causality.
    #[must_use]
    pub const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Returns whether this port is connected to at least one peer endpoint.
    #[must_use]
    pub const fn is_connected(&self) -> bool {
        self.connected
    }

    /// Interns nested keys without changing the binding's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.key.launder(store);
    }
}

/// Binding of a component multiport to zero or more ordered runtime nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiPortBinding {
    /// Port identifier on the component.
    key: PortKey,
    /// Ordered runtime nodes backing each connected subport.
    node_ids: Vec<NodeId>,
    /// Connection role, domain, and TLM causality.
    port_type: PortType,
}

impl MultiPortBinding {
    /// Creates a multiport binding.
    #[must_use]
    pub const fn new(key: PortKey, node_ids: Vec<NodeId>, port_type: PortType) -> Self {
        Self {
            key,
            node_ids,
            port_type,
        }
    }

    /// Returns the port identifier.
    #[must_use]
    pub const fn key(&self) -> &PortKey {
        &self.key
    }

    /// Returns the ordered backing node identifiers for each subport.
    #[must_use]
    pub fn node_ids(&self) -> &[NodeId] {
        &self.node_ids
    }

    /// Returns the port's role, domain, and causality.
    #[must_use]
    pub const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Interns nested keys without changing the binding's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.key.launder(store);
    }
}

/// Temporary accumulator for multiport attachments while building [`ComponentPortBindings`].
type MultiPortAccumulator = BTreeMap<PortKey, (PortType, Vec<(usize, NodeId)>)>;

/// Precomputed port-to-node bindings for a single simulation component.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ComponentPortBindings {
    /// Single-port bindings addressed by [`PortHandle`].
    single_ports: Vec<SinglePortBinding>,
    /// Multiport bindings addressed by [`MultiPortHandle`].
    multi_ports: Vec<MultiPortBinding>,
}

impl ComponentPortBindings {
    /// Creates an empty port binding table.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            single_ports: Vec::new(),
            multi_ports: Vec::new(),
        }
    }

    /// Appends a single-port binding and returns its [`PortHandle`].
    pub fn push_single_port(&mut self, binding: SinglePortBinding) -> PortHandle {
        let handle = PortHandle(self.single_ports.len());
        self.single_ports.push(binding);
        handle
    }

    /// Appends a multiport binding and returns its [`MultiPortHandle`].
    pub fn push_multi_port(&mut self, binding: MultiPortBinding) -> MultiPortHandle {
        let handle = MultiPortHandle(self.multi_ports.len());
        self.multi_ports.push(binding);
        handle
    }

    /// Returns all single-port bindings on this component.
    #[must_use]
    pub fn single_ports(&self) -> &[SinglePortBinding] {
        &self.single_ports
    }

    /// Returns all multiport bindings on this component.
    #[must_use]
    pub fn multi_ports(&self) -> &[MultiPortBinding] {
        &self.multi_ports
    }

    /// Resolves a single port by its identifier into an O(1) [`PortHandle`].
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError::NotSinglePort`] if `name` refers to a multiport, or
    /// [`PortAccessError::UnknownPort`] if no port with `name` exists on this component.
    pub fn port(&self, name: &str) -> Result<PortHandle, PortAccessError> {
        if let Some(index) = self
            .single_ports
            .iter()
            .position(|binding| binding.key.as_str() == name)
        {
            return Ok(PortHandle(index));
        }
        if self
            .multi_ports
            .iter()
            .any(|binding| binding.key.as_str() == name)
        {
            return Err(PortAccessError::NotSinglePort(name.to_owned()));
        }
        Err(PortAccessError::UnknownPort(name.to_owned()))
    }

    /// Resolves a multiport by its identifier into an O(1) [`MultiPortHandle`].
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError::NotMultiPort`] if `name` refers to a single port, or
    /// [`PortAccessError::UnknownPort`] if no port with `name` exists on this component.
    pub fn multi_port(&self, name: &str) -> Result<MultiPortHandle, PortAccessError> {
        if let Some(index) = self
            .multi_ports
            .iter()
            .position(|binding| binding.key.as_str() == name)
        {
            return Ok(MultiPortHandle(index));
        }
        if self
            .single_ports
            .iter()
            .any(|binding| binding.key.as_str() == name)
        {
            return Err(PortAccessError::NotMultiPort(name.to_owned()));
        }
        Err(PortAccessError::UnknownPort(name.to_owned()))
    }

    /// Builds port bindings for every component referenced by `nodes`.
    ///
    /// Endpoints whose [`PortType::is_multi_port`] is true become multiport bindings ordered by
    /// subport index; all others become single-port bindings.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn from_nodes(nodes: &[crate::node::SimulationNode]) -> BTreeMap<ComponentPath, Self> {
        let mut bindings: BTreeMap<ComponentPath, Self> = BTreeMap::new();
        let mut multi_entries: BTreeMap<ComponentPath, MultiPortAccumulator> = BTreeMap::new();

        for (node_index, node) in nodes.iter().enumerate() {
            let node_id = NodeId::new(node_index);
            let connected = node.is_shared();

            for endpoint in node.endpoints() {
                if endpoint.port_type().is_multi_port() {
                    let entry = multi_entries
                        .entry(endpoint.component().clone())
                        .or_default()
                        .entry(endpoint.port().clone())
                        .or_insert_with(|| (endpoint.port_type(), Vec::new()));
                    entry
                        .1
                        .push((endpoint.subport().unwrap_or_default(), node_id));
                } else {
                    bindings
                        .entry(endpoint.component().clone())
                        .or_default()
                        .push_single_port(SinglePortBinding::new(
                            endpoint.port().clone(),
                            node_id,
                            endpoint.port_type(),
                            connected,
                        ));
                }
            }
        }

        for (component_path, ports) in multi_entries {
            let component_bindings = bindings.entry(component_path).or_default();
            for (port_key, (port_type, mut subports)) in ports {
                subports.sort_unstable_by_key(|(subport_index, _)| *subport_index);
                let node_ids = subports.into_iter().map(|(_, node_id)| node_id).collect();
                component_bindings
                    .push_multi_port(MultiPortBinding::new(port_key, node_ids, port_type));
            }
        }

        bindings
    }

    /// Returns the precomputed port bindings for every component in `model`, preserving
    /// empty bindings for declared unconnected multiports.
    #[must_use]
    pub fn from_model(model: &SimulationModel) -> BTreeMap<ComponentPath, Self> {
        model.port_bindings().clone()
    }

    /// Interns nested keys without changing the bindings' contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        for single in &mut self.single_ports {
            single.launder(store);
        }
        for multi in &mut self.multi_ports {
            multi.launder(store);
        }
    }
}

/// Generates single-port and multiport read/write accessors for a struct-backed [`NodeData`]
/// variant.
macro_rules! typed_node_accessors {
    (
        $label:literal,
        $variant:ident,
        $data:ty,
        $kind:expr,
        $get:ident,
        $get_mut:ident,
        $subport:ident,
        $subport_mut:ident
    ) => {
        #[doc = concat!("Returns immutable access to a ", $label, " node on `handle`.")]
        ///
        /// # Errors
        ///
        /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
        pub fn $get(&self, handle: PortHandle) -> Result<&$data, PortAccessError> {
            let node = self.node(handle)?;
            if let NodeData::$variant(data) = node {
                Ok(data)
            } else {
                Err(kind_mismatch($kind, node))
            }
        }

        #[doc = concat!("Returns mutable access to a ", $label, " node on `handle`.")]
        ///
        /// # Errors
        ///
        /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
        pub fn $get_mut(&mut self, handle: PortHandle) -> Result<&mut $data, PortAccessError> {
            let node = self.node_mut(handle)?;
            if let NodeData::$variant(data) = node {
                Ok(data)
            } else {
                Err(kind_mismatch($kind, node))
            }
        }

        #[doc = concat!("Returns immutable access to a ", $label, " node on a multiport subport.")]
        ///
        /// # Errors
        ///
        /// Returns [`PortAccessError`] on invalid handle/subport or node kind mismatch.
        pub fn $subport(
            &self,
            handle: MultiPortHandle,
            subport: usize,
        ) -> Result<&$data, PortAccessError> {
            let node = self.multi_node(handle, subport)?;
            if let NodeData::$variant(data) = node {
                Ok(data)
            } else {
                Err(kind_mismatch($kind, node))
            }
        }

        #[doc = concat!("Returns mutable access to a ", $label, " node on a multiport subport.")]
        ///
        /// # Errors
        ///
        /// Returns [`PortAccessError`] on invalid handle/subport or node kind mismatch.
        pub fn $subport_mut(
            &mut self,
            handle: MultiPortHandle,
            subport: usize,
        ) -> Result<&mut $data, PortAccessError> {
            let node = self.multi_node_mut(handle, subport)?;
            if let NodeData::$variant(data) = node {
                Ok(data)
            } else {
                Err(kind_mismatch($kind, node))
            }
        }
    };
}

/// Runtime view of a component's connected ports and backing [`NodeData`] storage.
///
/// Components resolve [`PortHandle`] and [`MultiPortHandle`] values ahead of time (from
/// [`ComponentPortBindings`] during construction) or during `initialize`, and then perform
/// O(1) typed reads and writes during `simulate_one_timestep`.
#[derive(Debug)]
pub struct PortData<'a> {
    /// Precomputed port bindings for the active component.
    bindings: &'a ComponentPortBindings,
    /// Backing runtime node store.
    nodes: &'a mut [NodeData],
    /// Restricts writes during a C or Q timestep, regardless of the execution schedule.
    tlm_phase: Option<PortCausality>,
}

impl<'a> PortData<'a> {
    /// Creates a [`PortData`] view over `bindings` and `nodes`.
    #[must_use]
    pub const fn new(bindings: &'a ComponentPortBindings, nodes: &'a mut [NodeData]) -> Self {
        Self {
            bindings,
            nodes,
            tlm_phase: None,
        }
    }

    /// Reborrows the view with writes restricted to the specified TLM phase.
    pub(crate) const fn for_tlm_step(&mut self, phase: PortCausality) -> PortData<'_> {
        PortData {
            bindings: self.bindings,
            nodes: self.nodes,
            tlm_phase: Some(phase),
        }
    }

    /// Rejects mutable access through ports not owned by the current TLM phase.
    fn check_write(&self, key: &PortKey, port_type: PortType) -> Result<(), PortAccessError> {
        if self
            .tlm_phase
            .is_some_and(|phase| !port_type.is_writable_in_tlm_phase(phase))
        {
            return Err(PortAccessError::ReadOnlyPort(key.clone()));
        }
        Ok(())
    }

    /// Resolves a single port by its identifier into an O(1) [`PortHandle`].
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError::NotSinglePort`] if `name` refers to a multiport, or
    /// [`PortAccessError::UnknownPort`] if no port with `name` exists on this component.
    pub fn port(&self, name: &str) -> Result<PortHandle, PortAccessError> {
        self.bindings.port(name)
    }

    /// Resolves a multiport by its identifier into an O(1) [`MultiPortHandle`].
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError::NotMultiPort`] if `name` refers to a single port, or
    /// [`PortAccessError::UnknownPort`] if no port with `name` exists on this component.
    pub fn multi_port(&self, name: &str) -> Result<MultiPortHandle, PortAccessError> {
        self.bindings.multi_port(name)
    }

    /// Returns whether the single port identified by `handle` is connected to another endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError::InvalidHandle`] if `handle` is out of bounds.
    pub fn is_connected(&self, handle: PortHandle) -> Result<bool, PortAccessError> {
        self.single_binding(handle)
            .map(SinglePortBinding::is_connected)
    }

    /// Returns the number of connected subports on the multiport identified by `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError::InvalidHandle`] if `handle` is out of bounds.
    pub fn multi_port_len(&self, handle: MultiPortHandle) -> Result<usize, PortAccessError> {
        self.multi_binding(handle)
            .map(|binding| binding.node_ids.len())
    }

    /// Returns an immutable reference to the runtime [`NodeData`] for `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] if the handle or backing node identifier is invalid.
    pub fn node(&self, handle: PortHandle) -> Result<&NodeData, PortAccessError> {
        let node_id = self.single_binding(handle)?.node_id;
        self.nodes
            .get(node_id.index())
            .ok_or(PortAccessError::InvalidNode(node_id))
    }

    /// Returns a mutable reference to the runtime [`NodeData`] for `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] if the handle or backing node identifier is invalid or the port
    /// is read-only in the current TLM phase.
    pub fn node_mut(&mut self, handle: PortHandle) -> Result<&mut NodeData, PortAccessError> {
        let binding = self.single_binding(handle)?;
        self.check_write(binding.key(), binding.port_type())?;
        let node_id = binding.node_id;
        self.nodes
            .get_mut(node_id.index())
            .ok_or(PortAccessError::InvalidNode(node_id))
    }

    /// Returns an immutable reference to the runtime [`NodeData`] for `subport` of `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] if the handle, subport index, or node identifier is invalid.
    pub fn multi_node(
        &self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<&NodeData, PortAccessError> {
        let node_id = self.subport_node_id(handle, subport)?;
        self.nodes
            .get(node_id.index())
            .ok_or(PortAccessError::InvalidNode(node_id))
    }

    /// Returns a mutable reference to the runtime [`NodeData`] for `subport` of `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] if the handle, subport index, or node identifier is invalid or
    /// the port is read-only in the current TLM phase.
    pub fn multi_node_mut(
        &mut self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<&mut NodeData, PortAccessError> {
        let node_id = self.subport_node_id(handle, subport)?;
        let binding = self.multi_binding(handle)?;
        self.check_write(binding.key(), binding.port_type())?;
        self.nodes
            .get_mut(node_id.index())
            .ok_or(PortAccessError::InvalidNode(node_id))
    }

    /// Reads a scalar signal value from `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn signal_scalar(&self, handle: PortHandle) -> Result<f64, PortAccessError> {
        let node = self.node(handle)?;
        if let NodeData::SignalScalar(value) = node {
            Ok(*value)
        } else {
            Err(kind_mismatch(NodeKind::Signal(SignalKind::Scalar), node))
        }
    }

    /// Writes a scalar signal value to `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn set_signal_scalar(
        &mut self,
        handle: PortHandle,
        value: f64,
    ) -> Result<(), PortAccessError> {
        let node = self.node_mut(handle)?;
        if let NodeData::SignalScalar(slot) = node {
            *slot = value;
            Ok(())
        } else {
            Err(kind_mismatch(NodeKind::Signal(SignalKind::Scalar), node))
        }
    }

    /// Writes a finite scalar signal value to `handle`, rejecting `NaN` and infinities.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] with `simulation_non_finite` if `value` is not finite,
    /// or a port access diagnostic on invalid handle or node kind mismatch.
    pub fn set_finite_signal_scalar(
        &mut self,
        handle: PortHandle,
        value: f64,
    ) -> Result<(), MessageCollector> {
        if !value.is_finite() {
            let port_name = self.single_binding(handle)?.key().as_str();
            return ensure_finite(&[(port_name, value)]);
        }
        self.set_signal_scalar(handle, value)?;
        Ok(())
    }

    /// Reads a scalar signal value from `subport` of multiport `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle/subport or node kind mismatch.
    pub fn signal_scalar_subport(
        &self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<f64, PortAccessError> {
        let node = self.multi_node(handle, subport)?;
        if let NodeData::SignalScalar(value) = node {
            Ok(*value)
        } else {
            Err(kind_mismatch(NodeKind::Signal(SignalKind::Scalar), node))
        }
    }

    /// Reads a 2D signal value from `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn signal_2d(&self, handle: PortHandle) -> Result<[f64; 2], PortAccessError> {
        let node = self.node(handle)?;
        if let NodeData::Signal2D(value) = node {
            Ok(*value)
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::TwoDimensional),
                node,
            ))
        }
    }

    /// Writes a 2D signal value to `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn set_signal_2d(
        &mut self,
        handle: PortHandle,
        value: [f64; 2],
    ) -> Result<(), PortAccessError> {
        let node = self.node_mut(handle)?;
        if let NodeData::Signal2D(slot) = node {
            *slot = value;
            Ok(())
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::TwoDimensional),
                node,
            ))
        }
    }

    /// Reads a 3D signal value from `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn signal_3d(&self, handle: PortHandle) -> Result<[f64; 3], PortAccessError> {
        let node = self.node(handle)?;
        if let NodeData::Signal3D(value) = node {
            Ok(*value)
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::ThreeDimensional),
                node,
            ))
        }
    }

    /// Writes a 3D signal value to `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn set_signal_3d(
        &mut self,
        handle: PortHandle,
        value: [f64; 3],
    ) -> Result<(), PortAccessError> {
        let node = self.node_mut(handle)?;
        if let NodeData::Signal3D(slot) = node {
            *slot = value;
            Ok(())
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::ThreeDimensional),
                node,
            ))
        }
    }

    /// Reads an N-dimensional signal slice from `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn signal_nd(&self, handle: PortHandle) -> Result<&[f64], PortAccessError> {
        let node = self.node(handle)?;
        if let NodeData::SignalND(values) = node {
            Ok(values.as_slice())
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::NDimensional),
                node,
            ))
        }
    }

    /// Returns mutable access to an N-dimensional signal vector on `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle or node kind mismatch.
    pub fn signal_nd_mut(&mut self, handle: PortHandle) -> Result<&mut Vec<f64>, PortAccessError> {
        let node = self.node_mut(handle)?;
        if let NodeData::SignalND(values) = node {
            Ok(std::sync::Arc::make_mut(values))
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::NDimensional),
                node,
            ))
        }
    }

    /// Reads a 2D signal value from `subport` of multiport `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle/subport or node kind mismatch.
    pub fn signal_2d_subport(
        &self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<[f64; 2], PortAccessError> {
        let node = self.multi_node(handle, subport)?;
        if let NodeData::Signal2D(value) = node {
            Ok(*value)
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::TwoDimensional),
                node,
            ))
        }
    }

    /// Reads a 3D signal value from `subport` of multiport `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle/subport or node kind mismatch.
    pub fn signal_3d_subport(
        &self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<[f64; 3], PortAccessError> {
        let node = self.multi_node(handle, subport)?;
        if let NodeData::Signal3D(value) = node {
            Ok(*value)
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::ThreeDimensional),
                node,
            ))
        }
    }

    /// Reads an N-dimensional signal slice from `subport` of multiport `handle`.
    ///
    /// # Errors
    ///
    /// Returns [`PortAccessError`] on invalid handle/subport or node kind mismatch.
    pub fn signal_nd_subport(
        &self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<&[f64], PortAccessError> {
        let node = self.multi_node(handle, subport)?;
        if let NodeData::SignalND(values) = node {
            Ok(values.as_slice())
        } else {
            Err(kind_mismatch(
                NodeKind::Signal(SignalKind::NDimensional),
                node,
            ))
        }
    }

    typed_node_accessors!(
        "hydraulic",
        Hydraulic,
        HydraulicNodeData,
        NodeKind::Power(PowerKind::Hydraulic),
        hydraulic,
        hydraulic_mut,
        hydraulic_subport,
        hydraulic_subport_mut
    );
    typed_node_accessors!(
        "temperature-aware hydraulic",
        HydraulicTemperature,
        HydraulicTemperatureNodeData,
        NodeKind::Power(PowerKind::HydraulicTemperature),
        hydraulic_temperature,
        hydraulic_temperature_mut,
        hydraulic_temperature_subport,
        hydraulic_temperature_subport_mut
    );
    typed_node_accessors!(
        "pneumatic",
        Pneumatic,
        PneumaticNodeData,
        NodeKind::Power(PowerKind::Pneumatic),
        pneumatic,
        pneumatic_mut,
        pneumatic_subport,
        pneumatic_subport_mut
    );
    typed_node_accessors!(
        "translational mechanical",
        TranslationalMechanical,
        TranslationalMechanicalNodeData,
        NodeKind::Power(PowerKind::TranslationalMechanical),
        translational_mechanical,
        translational_mechanical_mut,
        translational_mechanical_subport,
        translational_mechanical_subport_mut
    );
    typed_node_accessors!(
        "rotational mechanical",
        RotationalMechanical,
        RotationalMechanicalNodeData,
        NodeKind::Power(PowerKind::RotationalMechanical),
        rotational_mechanical,
        rotational_mechanical_mut,
        rotational_mechanical_subport,
        rotational_mechanical_subport_mut
    );
    typed_node_accessors!(
        "electrical",
        Electric,
        ElectricNodeData,
        NodeKind::Power(PowerKind::Electric),
        electric,
        electric_mut,
        electric_subport,
        electric_subport_mut
    );
    typed_node_accessors!(
        "planar mechanical",
        PlanarMechanical,
        PlanarMechanicalNodeData,
        NodeKind::Power(PowerKind::PlanarMechanical),
        planar_mechanical,
        planar_mechanical_mut,
        planar_mechanical_subport,
        planar_mechanical_subport_mut
    );
    typed_node_accessors!(
        "Petri-net",
        PetriNet,
        PetriNetNodeData,
        NodeKind::PetriNet,
        petri_net,
        petri_net_mut,
        petri_net_subport,
        petri_net_subport_mut
    );

    /// Looks up a single-port binding by handle.
    fn single_binding(&self, handle: PortHandle) -> Result<&SinglePortBinding, PortAccessError> {
        self.bindings
            .single_ports
            .get(handle.0)
            .ok_or(PortAccessError::InvalidHandle(handle.0))
    }

    /// Looks up a multiport binding by handle.
    fn multi_binding(&self, handle: MultiPortHandle) -> Result<&MultiPortBinding, PortAccessError> {
        self.bindings
            .multi_ports
            .get(handle.0)
            .ok_or(PortAccessError::InvalidHandle(handle.0))
    }

    /// Resolves a multiport handle and subport index to its backing [`NodeId`].
    fn subport_node_id(
        &self,
        handle: MultiPortHandle,
        subport: usize,
    ) -> Result<NodeId, PortAccessError> {
        self.multi_binding(handle)?
            .node_ids
            .get(subport)
            .copied()
            .ok_or(PortAccessError::InvalidSubport {
                port_index: handle.0,
                subport,
            })
    }
}

/// Builds a [`PortAccessError::KindMismatch`] comparing `expected` against `actual.kind()`.
const fn kind_mismatch(expected: NodeKind, actual: &NodeData) -> PortAccessError {
    PortAccessError::KindMismatch {
        expected,
        actual: actual.kind(),
    }
}

/// Rejects non-finite floating-point values (`NaN`, `+Inf`, `-Inf`) before publishing simulation
/// state, reporting the offending value's name and non-finite representation.
///
/// # Errors
///
/// Returns a [`MessageCollector`] with `simulation_non_finite` (including `name` and `value`
/// parameters) for the first entry in `values` that is not finite.
pub fn ensure_finite(values: &[(&str, f64)]) -> Result<(), MessageCollector> {
    for &(name, value) in values {
        if !value.is_finite() {
            return Err(MessageCollector::from(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_non_finite",
                )
                .with_param("name", name)
                .with_param("value", value.to_string())
                .build(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::SimulationComponent;
    use crate::node::{SimulationEndpoint, SimulationNode};
    use crate::traits::SignalComponent;
    use hrafnix_domain::port::PortCausality;
    use hrafnix_expression_engine::prelude::ExpressionEngine;
    use hrafnix_keys::ComponentKey;

    #[test]
    fn time_tolerance_covers_rounding_without_firing_future_events_early() {
        let t11 = 11.0_f64.mul_add(0.03, 0.0);
        let grid_ctx = SimulationContext::new(t11, 0.03, 0.0, 1.0);
        assert!(grid_ctx.is_at_or_after(0.33));

        // Nonzero origin where FMA timestamp rounds 1 ULP below the decimal on-grid target.
        let nonzero_t1 = 1.0_f64.mul_add(0.03, 0.3);
        let nonzero_ctx = SimulationContext::new(nonzero_t1, 0.03, 0.3, 1.0);
        assert!(nonzero_ctx.is_on_grid_match(0.33));
        assert!(nonzero_ctx.is_at_or_after(0.33));

        let nonzero_t2 = 1.0_f64.mul_add(0.1, 0.7);
        let nonzero_ctx2 = SimulationContext::new(nonzero_t2, 0.1, 0.7, 1.0);
        assert!(nonzero_ctx2.is_on_grid_match(0.8));
        assert!(nonzero_ctx2.is_at_or_after(0.8));

        let start = 1e12_f64;
        let large_ctx = SimulationContext::new(start, 0.01, start, start + 1.0);
        assert!(!large_ctx.is_at_or_after(start + 0.004));
        assert!(!large_ctx.is_at_or_after(start + 0.0005));

        let later_tick = 100.0_f64.mul_add(0.01, start);
        let later_ctx = SimulationContext::new(later_tick, 0.01, start, start + 2.0);
        assert!(!later_ctx.is_on_grid_match(later_tick + 0.000_244_140_625));
        assert!(!later_ctx.is_at_or_after(later_tick + 0.000_244_140_625));

        // Exact binary tick (`3 * 0.25 == 0.75`) has zero rounding error and must not match a
        // distinctly future target.
        let exact_ctx = SimulationContext::new(0.75, 0.25, 0.0, 2.0);
        assert!(!exact_ctx.is_on_grid_match(0.750_000_000_000_000_3));
        assert!(!exact_ctx.is_at_or_after(0.750_000_000_000_000_3));

        // Signed zeros must compare equal, while NaN must never match.
        let zero_ctx = SimulationContext::new(0.0, 0.1, 0.0, 1.0);
        assert!(zero_ctx.is_on_grid_match(-0.0));
        assert!(zero_ctx.is_at_or_after(-0.0));
        let nan_ctx = SimulationContext::new(f64::NAN, 0.1, 0.0, 1.0);
        assert!(!nan_ctx.is_on_grid_match(f64::NAN));
        assert!(!nan_ctx.is_at_or_after(f64::NAN));
    }

    #[derive(Debug)]
    struct GainTestComponent {
        gain: f64,
        in_port: Option<PortHandle>,
        out_port: Option<PortHandle>,
    }

    impl SignalComponent for GainTestComponent {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            self.in_port = Some(ports.port("input")?);
            self.out_port = Some(ports.port("output")?);
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            let input = ports.signal_scalar(self.in_port.unwrap())?;
            ports.set_signal_scalar(self.out_port.unwrap(), input * self.gain)?;
            Ok(())
        }
    }

    #[test]
    fn port_data_resolves_handles_and_reads_writes_typed_nodes() {
        let mut bindings = ComponentPortBindings::new();
        bindings.push_single_port(SinglePortBinding::new(
            PortKey::new("input".into()).unwrap(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        bindings.push_single_port(SinglePortBinding::new(
            PortKey::new("output".into()).unwrap(),
            NodeId::new(1),
            PortType::Output(SignalKind::Scalar),
            false,
        ));
        bindings.push_multi_port(MultiPortBinding::new(
            PortKey::new("hydraulic".into()).unwrap(),
            vec![NodeId::new(2), NodeId::new(3)],
            PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::C),
        ));

        let mut nodes = vec![
            NodeData::SignalScalar(3.5),
            NodeData::SignalScalar(0.0),
            NodeKind::Power(PowerKind::Hydraulic).default_data(),
            NodeKind::Power(PowerKind::Hydraulic).default_data(),
        ];

        let mut gain = GainTestComponent {
            gain: 2.0,
            in_port: None,
            out_port: None,
        };
        let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
        let mut ports = PortData::new(&bindings, &mut nodes);

        gain.initialize(&context, &mut ports).unwrap();
        assert!(ports.is_connected(gain.in_port.unwrap()).unwrap());
        assert!(!ports.is_connected(gain.out_port.unwrap()).unwrap());
        gain.simulate_one_timestep(&context, &mut ports).unwrap();
        assert_eq!(ports.signal_scalar(gain.out_port.unwrap()).unwrap(), 7.0);

        let hyd_multi = ports.multi_port("hydraulic").unwrap();
        assert_eq!(ports.multi_port_len(hyd_multi).unwrap(), 2);
        ports.hydraulic_subport_mut(hyd_multi, 1).unwrap().pressure = 250_000.0;
        assert_eq!(
            ports.hydraulic_subport(hyd_multi, 0).unwrap().pressure,
            100_000.0
        );
        assert_eq!(
            ports.hydraulic_subport(hyd_multi, 1).unwrap().pressure,
            250_000.0
        );
    }

    #[test]
    fn port_data_reports_unknown_role_and_kind_mismatch_errors() {
        let mut bindings = ComponentPortBindings::new();
        let scalar_handle = bindings.push_single_port(SinglePortBinding::new(
            PortKey::new("in".into()).unwrap(),
            NodeId::new(0),
            PortType::Input(SignalKind::Scalar),
            true,
        ));
        let multi_handle = bindings.push_multi_port(MultiPortBinding::new(
            PortKey::new("p".into()).unwrap(),
            vec![NodeId::new(1)],
            PortType::PowerMulti(PowerKind::Electric, PortCausality::Q),
        ));

        let mut nodes = vec![
            NodeData::SignalScalar(1.0),
            NodeKind::Power(PowerKind::Electric).default_data(),
        ];
        let ports = PortData::new(&bindings, &mut nodes);

        assert_eq!(
            ports.port("missing"),
            Err(PortAccessError::UnknownPort("missing".to_owned()))
        );
        assert_eq!(
            ports.port("p"),
            Err(PortAccessError::NotSinglePort("p".to_owned()))
        );
        assert_eq!(
            ports.multi_port("in"),
            Err(PortAccessError::NotMultiPort("in".to_owned()))
        );
        assert_eq!(
            ports.hydraulic(scalar_handle),
            Err(PortAccessError::KindMismatch {
                expected: NodeKind::Power(PowerKind::Hydraulic),
                actual: NodeKind::Signal(SignalKind::Scalar),
            })
        );
        assert_eq!(
            ports.multi_node(multi_handle, 5),
            Err(PortAccessError::InvalidSubport {
                port_index: multi_handle.index(),
                subport: 5,
            })
        );
    }

    #[test]
    fn port_data_exposes_subport_accessors_for_every_multiport_domain() {
        let mut bindings = ComponentPortBindings::new();
        let signals = bindings.push_multi_port(MultiPortBinding::new(
            PortKey::new("signals".into()).unwrap(),
            vec![NodeId::new(0)],
            PortType::InputMulti(SignalKind::TwoDimensional),
        ));
        let gas = bindings.push_multi_port(MultiPortBinding::new(
            PortKey::new("gas".into()).unwrap(),
            vec![NodeId::new(1)],
            PortType::PowerMulti(PowerKind::Pneumatic, PortCausality::Q),
        ));
        let mut nodes = vec![
            NodeData::Signal2D([1.0, 2.0]),
            NodeKind::Power(PowerKind::Pneumatic).default_data(),
        ];
        let mut ports = PortData::new(&bindings, &mut nodes);

        assert_eq!(ports.signal_2d_subport(signals, 0).unwrap(), [1.0, 2.0]);
        ports.pneumatic_subport_mut(gas, 0).unwrap().pressure = 42.0;
        assert_eq!(ports.pneumatic_subport(gas, 0).unwrap().pressure, 42.0);
        assert!(matches!(
            ports.electric_subport(gas, 0),
            Err(PortAccessError::KindMismatch { .. })
        ));
    }

    #[test]
    fn component_port_bindings_from_nodes_classifies_by_port_type() {
        let comp = ComponentPath::new(ComponentKey::new("a".into()).unwrap());
        let nodes = vec![SimulationNode::new(
            NodeKind::Signal(SignalKind::Scalar),
            vec![SimulationEndpoint::new(
                comp.clone(),
                PortKey::new("inputs".into()).unwrap(),
                None,
                PortType::InputMulti(SignalKind::Scalar),
            )],
        )];

        let bindings = ComponentPortBindings::from_nodes(&nodes);
        let comp_bindings = bindings.get(&comp).unwrap();
        assert_eq!(comp_bindings.single_ports(), []);
        assert_eq!(comp_bindings.multi_ports()[0].node_ids(), &[NodeId::new(0)]);
    }

    #[test]
    fn component_port_bindings_from_model_orders_subports_and_tracks_connectivity() {
        let engine = ExpressionEngine::new();
        let comp_a = ComponentPath::new(ComponentKey::new("a".into()).unwrap());
        let comp_b = ComponentPath::new(ComponentKey::new("b".into()).unwrap());

        let mut components = BTreeMap::new();
        components.insert(
            comp_a.clone(),
            SimulationComponent::from_signal(GainTestComponent {
                gain: 1.0,
                in_port: None,
                out_port: None,
            }),
        );
        components.insert(
            comp_b.clone(),
            SimulationComponent::from_signal(GainTestComponent {
                gain: 1.0,
                in_port: None,
                out_port: None,
            }),
        );

        let nodes = vec![
            SimulationNode::new(
                NodeKind::Power(PowerKind::Hydraulic),
                vec![
                    SimulationEndpoint::new(
                        comp_a.clone(),
                        PortKey::new("p".into()).unwrap(),
                        Some(1),
                        PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::C),
                    ),
                    SimulationEndpoint::new(
                        comp_b.clone(),
                        PortKey::new("p1".into()).unwrap(),
                        None,
                        PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                    ),
                ],
            ),
            SimulationNode::new(
                NodeKind::Power(PowerKind::Hydraulic),
                vec![
                    SimulationEndpoint::new(
                        comp_a.clone(),
                        PortKey::new("p".into()).unwrap(),
                        Some(0),
                        PortType::PowerMulti(PowerKind::Hydraulic, PortCausality::C),
                    ),
                    SimulationEndpoint::new(
                        comp_b.clone(),
                        PortKey::new("p2".into()).unwrap(),
                        None,
                        PortType::Power(PowerKind::Hydraulic, PortCausality::Q),
                    ),
                ],
            ),
            SimulationNode::new(
                NodeKind::Signal(SignalKind::Scalar),
                vec![SimulationEndpoint::new(
                    comp_a.clone(),
                    PortKey::new("unused".into()).unwrap(),
                    None,
                    PortType::Output(SignalKind::Scalar),
                )],
            ),
        ];

        let port_bindings = ComponentPortBindings::from_nodes(&nodes);
        let model = SimulationModel::new(
            "M".into(),
            engine.globals().clone(),
            components,
            nodes,
            port_bindings,
        );
        let all_bindings = ComponentPortBindings::from_model(&model);

        let a_bindings = all_bindings.get(&comp_a).unwrap();
        assert_eq!(a_bindings.multi_ports().len(), 1);
        assert_eq!(
            a_bindings.multi_ports()[0].node_ids(),
            &[NodeId::new(1), NodeId::new(0)]
        );
        assert_eq!(a_bindings.single_ports().len(), 1);
        assert!(!a_bindings.single_ports()[0].is_connected());

        let b_bindings = all_bindings.get(&comp_b).unwrap();
        assert_eq!(b_bindings.single_ports().len(), 2);
        assert!(b_bindings.single_ports()[0].is_connected());
        assert!(b_bindings.single_ports()[1].is_connected());
    }

    #[test]
    fn ensure_finite_and_set_finite_signal_scalar_reject_non_finite_values() {
        assert!(ensure_finite(&[]).is_ok());
        assert!(ensure_finite(&[("zero", 0.0), ("neg", -42.5), ("max", f64::MAX)]).is_ok());

        for (bad, expected_str) in [
            (f64::NAN, "NaN"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
        ] {
            let errors = ensure_finite(&[("ok", 1.0), ("velocity", bad)]).unwrap_err();
            assert_eq!(errors.len(), 1);
            let data = errors.first().unwrap().translate_data();
            assert_eq!(data.message_key(), "simulation_non_finite");
            assert_eq!(
                data.message_params()
                    .get("name")
                    .map(hrafnix_shareable_string::ShareableString::as_str),
                Some("velocity")
            );
            assert_eq!(
                data.message_params()
                    .get("value")
                    .map(hrafnix_shareable_string::ShareableString::as_str),
                Some(expected_str)
            );
        }

        let mut bindings = ComponentPortBindings::new();
        let output = bindings.push_single_port(SinglePortBinding::new(
            PortKey::new("output".into()).unwrap(),
            NodeId::new(0),
            PortType::Output(SignalKind::Scalar),
            true,
        ));
        let mut nodes = [NodeData::SignalScalar(0.0)];
        let mut ports = PortData::new(&bindings, &mut nodes);

        ports.set_finite_signal_scalar(output, 42.5).unwrap();
        assert_eq!(ports.signal_scalar(output).unwrap(), 42.5);

        for (bad, expected_str) in [
            (f64::NAN, "NaN"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
        ] {
            let errors = ports.set_finite_signal_scalar(output, bad).unwrap_err();
            assert_eq!(errors.len(), 1);
            let data = errors.first().unwrap().translate_data();
            assert_eq!(data.message_key(), "simulation_non_finite");
            assert_eq!(
                data.message_params()
                    .get("name")
                    .map(hrafnix_shareable_string::ShareableString::as_str),
                Some("output")
            );
            assert_eq!(
                data.message_params()
                    .get("value")
                    .map(hrafnix_shareable_string::ShareableString::as_str),
                Some(expected_str)
            );
            assert_eq!(ports.signal_scalar(output).unwrap(), 42.5);
        }
    }
}
