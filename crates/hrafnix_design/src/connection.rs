use crate::DocumentStatus;
use crate::common;
use hrafnix_domain::constant::{Connection, ConnectionLine, Position};
use hrafnix_keys::ComponentKey;
use hrafnix_message::message::{Message, MessageCategory};

/// Selects one wire by its index in a coherent document snapshot.
///
/// Use the status and the index from the same `snapshot_with_status()` call, and
/// submit the selection to that document or a clone. A new revision invalidates it.
/// In a batch, earlier operations may move the selected wire's index but cannot
/// retarget the selection; if they remove the selected wire, the batch fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionSelection {
    /// Revision of the original snapshot.
    revision: u64,
    /// Index in the original snapshot's full connection list.
    index: usize,
}

impl ConnectionSelection {
    /// Selects a connection by index in the snapshot paired with `status`.
    #[must_use]
    pub const fn new(status: DocumentStatus, index: usize) -> Self {
        Self {
            revision: status.revision(),
            index,
        }
    }

    /// Checks the selection against the document's current revision and list size.
    pub(crate) fn resolve(self, revision: u64, len: usize) -> Result<usize, Message> {
        if self.revision != revision {
            return Err(Message::error_with_param(
                MessageCategory::Component,
                "design_connection_stale_revision",
                "revision",
                self.revision.to_string(),
            ));
        }
        if self.index >= len {
            return Err(common::connection_index_out_of_bounds(
                self.index,
                "model_connection_index_out_of_bounds",
            ));
        }
        Ok(self.index)
    }
}

/// Keeps original indices usable even when earlier operations remove or append wires.
pub(crate) struct ConnectionSlots(Vec<bool>);

impl ConnectionSlots {
    /// Starts with every original wire present.
    pub(crate) fn new(len: usize) -> Self {
        Self(vec![true; len])
    }

    /// Maps a surviving original slot to its current staged index.
    pub(crate) fn resolve(
        &self,
        selection: ConnectionSelection,
        revision: u64,
    ) -> Result<usize, Message> {
        let original = selection.resolve(revision, self.0.len())?;
        if self.0.get(original) == Some(&true) {
            Ok(self.0.iter().take(original).filter(|live| **live).count())
        } else {
            Err(common::connection_index_out_of_bounds(
                original,
                "design_connection_removed_in_edit",
            ))
        }
    }

    /// Marks an original wire removed by its current staged index.
    pub(crate) fn remove(&mut self, index: usize) {
        // Appended wires follow all surviving originals and have no snapshot slot.
        if let Some(live) = self.0.iter_mut().filter(|live| **live).nth(index) {
            *live = false;
        }
    }

    /// Removes incident wires and marks their original slots dead.
    pub(crate) fn remove_incident(&mut self, connections: &mut Vec<Connection>, id: &ComponentKey) {
        for (live, wire) in self
            .0
            .iter_mut()
            .filter(|live| **live)
            .zip(connections.iter())
        {
            *live = !is_incident(wire, id);
        }
        connections.retain(|wire| !is_incident(wire, id));
    }

    /// Marks original wires removed when an updated instance loses a port.
    pub(crate) fn remove_dangling(
        &mut self,
        connections: &mut Vec<Connection>,
        instance: &hrafnix_domain::constant::ComponentInstance,
    ) {
        let keep = |wire: &Connection| {
            let has_port = |id| instance.ports().iter().any(|port| port.id() == id);
            (wire.from_component() != instance.id() || has_port(wire.from_port()))
                && (wire.to_component() != instance.id() || has_port(wire.to_port()))
        };
        for (live, wire) in self
            .0
            .iter_mut()
            .filter(|live| **live)
            .zip(connections.iter())
        {
            *live = keep(wire);
        }
        connections.retain(keep);
    }
}

/// Checks whether either endpoint belongs to the node.
pub(crate) fn is_incident(wire: &Connection, id: &ComponentKey) -> bool {
    wire.from_component() == id || wire.to_component() == id
}

/// Rebuilds a wire with its original endpoints and new bend points.
fn set_route(wire: &mut Connection, points: Vec<Position>) {
    if wire.line().midpoints() != points {
        *wire = Connection::new(
            wire.from_component().clone(),
            wire.from_port().clone(),
            wire.to_component().clone(),
            wire.to_port().clone(),
            ConnectionLine::new(points),
        );
    }
}

/// Changes the bend points at a checked connection index.
pub(crate) fn reroute(
    connections: &mut [Connection],
    index: usize,
    points: Vec<Position>,
) -> Result<(), Message> {
    let wire = connections.get_mut(index).ok_or_else(|| {
        common::connection_index_out_of_bounds(index, "model_connection_index_out_of_bounds")
    })?;
    set_route(wire, points);
    Ok(())
}
