/// An immutable nonnegative location in icon-local drawing coordinates.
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
}

impl From<crate::editable::PortLocation> for PortLocation {
    fn from(location: crate::editable::PortLocation) -> Self {
        Self::new(location.x(), location.y())
    }
}
