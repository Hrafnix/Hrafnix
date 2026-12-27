//! Shared simulation nodes and their attached component port endpoints.

use hrafnix_keys::{ComponentPath, PortKey};
use hrafnix_shareable_string::SharedStringStore;

/// An individual attachment to a simulation component port.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimulationEndpoint {
    /// Path to the component in [`crate::model::SimulationModel::components`].
    component: ComponentPath,
    /// Port identifier on that component.
    port: PortKey,
    /// Dense index among this multiport's surviving attachments, if applicable.
    subport: Option<usize>,
}

impl SimulationEndpoint {
    /// Creates an endpoint referencing a single port or a specific multiport attachment.
    #[must_use]
    pub const fn new(component: ComponentPath, port: PortKey, subport: Option<usize>) -> Self {
        Self {
            component,
            port,
            subport,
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

    /// Interns nested values without changing the endpoint's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.component.launder(store);
        self.port.launder(store);
    }
}

/// A shared simulation node linking component port attachments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationNode {
    /// Attachments that share this node's data.
    endpoints: Vec<SimulationEndpoint>,
}

impl SimulationNode {
    /// Creates a simulation node from its attached endpoints.
    #[must_use]
    pub const fn new(endpoints: Vec<SimulationEndpoint>) -> Self {
        Self { endpoints }
    }

    /// Returns the attachments that share this node's data.
    #[must_use]
    pub fn endpoints(&self) -> &[SimulationEndpoint] {
        &self.endpoints
    }

    /// Interns all endpoints without changing their values.
    pub fn launder(&mut self, store: &SharedStringStore) {
        for endpoint in &mut self.endpoints {
            endpoint.launder(store);
        }
    }
}
