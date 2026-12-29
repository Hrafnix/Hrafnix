//! Shared simulation nodes and their attached component port endpoints.

use crate::node_data::NodeKind;
use hrafnix_domain::port::PortType;
use hrafnix_keys::{ComponentPath, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// An individual attachment to a simulation component port.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimulationEndpoint {
    /// Path to the component in [`crate::model::SimulationModel::components`].
    component: ComponentPath,
    /// Port identifier on that component.
    port: PortKey,
    /// Dense index among this multiport's surviving attachments, if applicable.
    subport: Option<usize>,
    /// Connection role, domain, and TLM causality of this endpoint's port.
    port_type: PortType,
}

impl SimulationEndpoint {
    /// Creates an endpoint referencing a single port or a specific multiport attachment.
    #[must_use]
    pub const fn new(
        component: ComponentPath,
        port: PortKey,
        subport: Option<usize>,
        port_type: PortType,
    ) -> Self {
        Self {
            component,
            port,
            subport,
            port_type,
        }
    }

    /// Returns the path to the component.
    #[must_use]
    pub const fn component(&self) -> &ComponentPath {
        &self.component
    }

    /// Returns the port identifier.
    #[must_use]
    pub const fn port(&self) -> &PortKey {
        &self.port
    }

    /// Returns the dense index among surviving multiport attachments, if applicable.
    #[must_use]
    pub const fn subport(&self) -> Option<usize> {
        self.subport
    }

    /// Returns the connection role, domain, and TLM causality of this port.
    #[must_use]
    pub const fn port_type(&self) -> PortType {
        self.port_type
    }

    /// Interns nested values without changing the endpoint's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.component.launder(store);
        self.port.launder(store);
    }
}

/// A shared simulation node linking component port attachments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationNode {
    /// Runtime domain kind for this node's storage.
    kind: NodeKind,
    /// Attachments that share this node's data.
    endpoints: Vec<SimulationEndpoint>,
}

impl SimulationNode {
    /// Creates a simulation node from its domain kind and attached endpoints.
    #[must_use]
    pub const fn new(kind: NodeKind, endpoints: Vec<SimulationEndpoint>) -> Self {
        Self { kind, endpoints }
    }

    /// Returns the runtime domain kind for this node's storage.
    #[must_use]
    pub const fn kind(&self) -> NodeKind {
        self.kind
    }

    /// Returns the attachments that share this node's data.
    #[must_use]
    pub fn endpoints(&self) -> &[SimulationEndpoint] {
        &self.endpoints
    }

    /// Returns whether this node connects two or more endpoints (false for private unconnected ports).
    #[must_use]
    pub const fn is_shared(&self) -> bool {
        self.endpoints.len() > 1
    }

    /// Interns all endpoints without changing their values.
    pub fn launder(&mut self, store: &SharedStringStore) {
        for endpoint in &mut self.endpoints {
            endpoint.launder(store);
        }
    }
}
