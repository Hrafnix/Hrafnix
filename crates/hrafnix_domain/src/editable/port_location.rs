/// An editable nonnegative location in icon-local drawing coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortLocation {
    /// Horizontal coordinate.
    x: u16,
    /// Vertical coordinate.
    y: u16,
}

impl PortLocation {
    /// Creates a new port location with the given coordinates.
    #[must_use]
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }

    /// Returns the horizontal coordinate.
    #[must_use]
    pub const fn x(&self) -> u16 {
        self.x
    }

    /// Returns the vertical coordinate.
    #[must_use]
    pub const fn y(&self) -> u16 {
        self.y
    }

    /// Sets the horizontal coordinate.
    pub const fn set_x(&mut self, x: u16) {
        self.x = x;
    }

    /// Sets the vertical coordinate.
    pub const fn set_y(&mut self, y: u16) {
        self.y = y;
    }
}

impl From<crate::constant::PortLocation> for PortLocation {
    fn from(location: crate::constant::PortLocation) -> Self {
        Self::new(location.x(), location.y())
    }
}

#[cfg(test)]
mod tests {
    use super::PortLocation;

    #[test]
    fn coordinates_are_preserved_at_numeric_bounds() {
        for (x, y) in [(0, 0), (0, u16::MAX), (u16::MAX, 0), (123, 456)] {
            let location = PortLocation::new(x, y);
            assert_eq!(location.x(), x);
            assert_eq!(location.y(), y);
        }
    }

    #[test]
    fn coordinates_can_be_updated() {
        let mut location = PortLocation::new(0, u16::MAX);
        location.set_x(u16::MAX);
        location.set_y(0);
        assert_eq!(location, PortLocation::new(u16::MAX, 0));
    }
}
