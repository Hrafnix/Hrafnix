use std::ops::{Div, Mul};

/// An editable font size stored in hundredths (1234 means 12.34).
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

    /// Sets the size.
    pub const fn set_size(&mut self, size: u16) {
        self.size = size;
    }

    /// Returns the size as a decimal value.
    #[must_use]
    pub fn to_float(&self) -> f32 {
        Div::div(f32::from(self.size), 100.0)
    }

    /// Sets the font size from a decimal value, rounded to hundredths and
    /// clamped to the `u16` range. NaN converts to zero.
    pub fn set_from_float(&mut self, value: f32) {
        self.size = hundredths_from_float(value);
    }
}

impl From<crate::constant::FontSize> for FontSize {
    fn from(font_size: crate::constant::FontSize) -> Self {
        Self::new(font_size.size())
    }
}

/// Rounds a decimal value to hundredths and clamps it to the `u16` range.
fn hundredths_from_float(value: f32) -> u16 {
    let value = Mul::mul(value, 100.0).round();

    if value.is_nan() || value <= 0.0 {
        return 0;
    }

    // Every u16 is exactly representable as a f32, so setting each bit from
    // the most significant down finds the largest u16 not above the value.
    (0..u16::BITS).rev().fold(0, |result, bit| {
        let candidate = result | (1 << bit);
        if f32::from(candidate) <= value {
            candidate
        } else {
            result
        }
    })
}

#[cfg(test)]
mod tests {
    use super::FontSize;
    use std::ops::Div;

    #[test]
    fn hundredths_accessors() {
        for value in [0, 1234, u16::MAX] {
            let mut font_size = FontSize::new(value);
            assert_eq!(font_size.size(), value);
            let expected = Div::div(f32::from(value), 100.0).to_bits();
            assert_eq!(font_size.to_float().to_bits(), expected);
            font_size.set_size(4321);
            assert_eq!(font_size.size(), 4321);
        }
    }

    #[test]
    fn decimal_values_are_rounded_and_clamped_to_hundredths() {
        for (value, expected) in [
            (0.0, 0),
            (12.34, 1234),
            (12.344, 1234),
            (12.345, 1235),
            (655.35, u16::MAX),
            (655.36, u16::MAX),
            (-1.0, 0),
            (f32::NAN, 0),
            (f32::NEG_INFINITY, 0),
            (f32::INFINITY, u16::MAX),
        ] {
            let mut font_size = FontSize::new(1);
            font_size.set_from_float(value);
            assert_eq!(font_size.size(), expected, "FontSize from {value}");
        }
    }
}
