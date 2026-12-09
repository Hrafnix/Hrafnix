/// Editable dimensions in drawing coordinates.
///
/// All fields are unsigned 16-bit integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dimension {
    /// Width in drawing coordinates.
    width: u16,
    /// Height in drawing coordinates.
    height: u16,
}

impl Dimension {
    /// Creates new dimensions with the given width and height.
    #[must_use]
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    /// Returns the width.
    #[must_use]
    pub const fn width(&self) -> u16 {
        self.width
    }

    /// Returns the height.
    #[must_use]
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// Sets the width.
    pub const fn set_width(&mut self, width: u16) {
        self.width = width;
    }

    /// Sets the height.
    pub const fn set_height(&mut self, height: u16) {
        self.height = height;
    }
}

impl From<crate::constant::Dimension> for Dimension {
    fn from(dimensions: crate::constant::Dimension) -> Self {
        Self::new(dimensions.width(), dimensions.height())
    }
}

#[cfg(test)]
mod tests {
    use super::Dimension;

    #[test]
    fn dimensions_can_be_read_and_updated() {
        let mut dimensions = Dimension::new(0, u16::MAX);
        assert_eq!(dimensions.width(), 0);
        assert_eq!(dimensions.height(), u16::MAX);

        dimensions.set_width(123);
        dimensions.set_height(456);
        assert_eq!(dimensions, Dimension::new(123, 456));
    }
}
