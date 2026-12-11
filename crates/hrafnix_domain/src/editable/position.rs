/// An editable position in drawing coordinates.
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

    /// Sets the horizontal position.
    pub const fn set_x(&mut self, x: i32) {
        self.x = x;
    }

    /// Sets the vertical position.
    pub const fn set_y(&mut self, y: i32) {
        self.y = y;
    }
}

impl From<crate::constant::Position> for Position {
    fn from(position: crate::constant::Position) -> Self {
        Self::new(position.x(), position.y())
    }
}

#[cfg(test)]
mod tests {
    use super::Position;

    #[test]
    fn coordinates_can_be_read_and_updated() {
        let mut position = Position::new(i32::MIN, i32::MAX);
        assert_eq!(position.x(), i32::MIN);
        assert_eq!(position.y(), i32::MAX);

        position.set_x(123);
        position.set_y(-456);
        assert_eq!(position, Position::new(123, -456));
    }
}
