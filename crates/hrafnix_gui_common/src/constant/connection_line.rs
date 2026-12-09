use super::position::Position;

/// Immutable intermediate points along a connection's drawing path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionLine {
    /// Ordered midpoints in signed 32-bit drawing coordinates.
    midpoints: Vec<Position>,
}

impl ConnectionLine {
    /// Creates a new connection line with the given ordered midpoints, removing
    /// consecutive repeats of the same point.
    #[must_use]
    pub fn new(mut midpoints: Vec<Position>) -> Self {
        midpoints.dedup();
        debug_assert!(
            midpoints
                .windows(2)
                .all(|pair| matches!(pair, [first, second] if first != second)),
            "normalized connection lines must not contain consecutive duplicate midpoints",
        );
        Self { midpoints }
    }

    /// Returns the ordered midpoints along the connection's drawing path.
    #[must_use]
    pub fn midpoints(&self) -> &[Position] {
        &self.midpoints
    }
}

impl From<ConnectionLine> for crate::editable::ConnectionLine {
    fn from(line: ConnectionLine) -> Self {
        Self::new(line.midpoints.into_iter().map(Into::into).collect())
    }
}
