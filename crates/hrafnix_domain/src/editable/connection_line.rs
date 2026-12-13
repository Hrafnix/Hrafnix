use super::position::Position;

/// Editable intermediate points along a connection's drawing path.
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

    /// Replaces the ordered midpoints, removing consecutive repeats of the same point.
    pub fn set_midpoints(&mut self, midpoints: Vec<Position>) {
        *self = Self::new(midpoints);
    }
}

impl From<ConnectionLine> for crate::constant::ConnectionLine {
    fn from(line: ConnectionLine) -> Self {
        Self::new(line.midpoints.into_iter().map(Into::into).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectionLine;
    use crate::editable::Position;

    #[test]
    fn empty_and_single_point_paths_are_preserved() {
        assert_eq!(ConnectionLine::new(vec![]).midpoints(), &[]);

        let point = Position::new(i32::MIN, i32::MAX);
        assert_eq!(ConnectionLine::new(vec![point]).midpoints(), &[point]);
    }

    #[test]
    fn only_consecutive_repeated_midpoints_are_removed() {
        let first = Position::new(0, 0);
        let second = Position::new(10, -10);
        let line = ConnectionLine::new(vec![first, first, second, second, first, first]);
        assert_eq!(line.midpoints(), &[first, second, first]);
    }

    #[test]
    fn editing_midpoints_preserves_normalization() {
        let first = Position::new(0, 0);
        let second = Position::new(10, -10);
        let mut line = ConnectionLine::new(vec![]);
        line.set_midpoints(vec![first, first, second, second, first]);
        assert_eq!(line.midpoints(), &[first, second, first]);
        line.set_midpoints(vec![]);
        assert_eq!(line.midpoints(), &[]);
    }
}
