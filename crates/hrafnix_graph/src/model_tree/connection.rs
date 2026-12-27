use hrafnix_domain::constant::ConnectionEndpoint;
use hrafnix_keys::{ComponentKey, PortKey};
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;

/// A resolved directed connection between ports, without its drawing path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Connection {
    /// Source endpoint.
    source: ConnectionEndpoint,
    /// Destination endpoint.
    destination: ConnectionEndpoint,
}

impl Connection {
    /// Creates a resolved directed connection.
    #[must_use]
    pub(crate) const fn new(
        source_component: ComponentKey,
        source_port: PortKey,
        destination_component: ComponentKey,
        destination_port: PortKey,
    ) -> Self {
        Self {
            source: ConnectionEndpoint::new(source_component, source_port),
            destination: ConnectionEndpoint::new(destination_component, destination_port),
        }
    }

    /// Returns the source endpoint.
    #[must_use]
    pub(crate) const fn source(&self) -> &ConnectionEndpoint {
        &self.source
    }

    /// Returns the destination endpoint.
    #[must_use]
    pub(crate) const fn destination(&self) -> &ConnectionEndpoint {
        &self.destination
    }

    /// Interns both endpoints without changing their values.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
        self.source.launder(store);
        self.destination.launder(store);
    }
}
