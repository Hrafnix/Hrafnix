/// An immutable position in drawing coordinates.
///
/// All fields are signed 32-bit integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    /// Horizontal position.
    x: i32,
    /// Vertical position.
    y: i32,
}

impl Position {
    /// Creates a new position with the given coordinates.
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Returns the horizontal position.
    #[must_use]
    pub const fn x(&self) -> i32 {
        self.x
    }

    /// Returns the vertical position.
    #[must_use]
    pub const fn y(&self) -> i32 {
        self.y
    }
}

impl From<crate::editable::Position> for Position {
    fn from(position: crate::editable::Position) -> Self {
        Self::new(position.x(), position.y())
    }
}
