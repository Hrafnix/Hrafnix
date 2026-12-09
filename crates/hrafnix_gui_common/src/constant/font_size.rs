use std::ops::Div;

/// An immutable font size stored in hundredths (1234 means 12.34).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSize {
    /// Size in hundredths.
    size: u16,
}

impl FontSize {
    /// Creates a new font size with the given size.
    #[must_use]
    pub const fn new(size: u16) -> Self {
        Self { size }
    }

    /// Returns the size.
    #[must_use]
    pub const fn size(&self) -> u16 {
        self.size
    }

    /// Returns the size as a decimal value.
    #[must_use]
    pub fn to_float(&self) -> f32 {
        Div::div(f32::from(self.size), 100.0)
    }
}

impl From<crate::editable::FontSize> for FontSize {
    fn from(font_size: crate::editable::FontSize) -> Self {
        Self::new(font_size.size())
    }
}
