use hrafnix_domain::constant::Dimension;

/// Re-exports [`MINIMUM_COMPONENT_SIZE`](hrafnix_domain::MINIMUM_COMPONENT_SIZE) for use in [`icon_definition!`].
#[allow(unused_imports)]
pub(crate) use hrafnix_domain::MINIMUM_COMPONENT_SIZE as __MINIMUM_COMPONENT_SIZE;
/// Re-exports [`Dimension`] for use in [`icon_definition!`].
#[allow(unused_imports)]
pub(crate) use hrafnix_domain::constant::Dimension as __Dimension;

/// Static icon metadata for a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconDefinition {
    /// SVG data for the icon image.
    svg_image: &'static str,
    /// Dimensions of the icon in canvas units.
    dimensions: Dimension,
}

impl IconDefinition {
    /// Backing constructor for [`icon_definition!`].
    #[must_use]
    pub(crate) const fn __new(svg_image: &'static str, dimensions: Dimension) -> Self {
        Self {
            svg_image,
            dimensions,
        }
    }

    /// Returns the SVG image data for this icon.
    #[must_use]
    pub const fn svg_image(&self) -> &'static str {
        self.svg_image
    }

    /// Returns the dimensions of the icon in canvas units.
    #[must_use]
    pub const fn dimensions(&self) -> Dimension {
        self.dimensions
    }
}

/// Creates an [`IconDefinition`] containing the static image and dimensions for a
/// component icon.
///
/// Expansion is wrapped in a `const` block, so every argument must be a const-compatible
/// (`'static`) expression. The dimensions are validated at compile time even when the
/// result is bound with a plain `let` instead of `const`.
///
/// # Syntax
/// ```text
/// icon_definition!(svg_image, (width, height))
/// ```
///
/// # Arguments
/// - `svg_image`: `&'static str` containing the SVG image data.
/// - `(width, height)`: `(u16, u16)` tuple containing the width and height of the icon in canvas units.
///
/// Both dimensions must be at least 10 canvas units.
///
/// # Examples
/// ```text
/// const ICON: IconDefinition = icon_definition!("<svg></svg>", (32, 24));
///
/// assert_eq!(ICON.svg_image(), "<svg></svg>");
/// assert_eq!(ICON.dimensions(), Dimension::new(32, 24));
/// ```
macro_rules! icon_definition {
    ($svg_image:expr, ($width:expr, $height:expr) $(,)?) => {
        const {
            let width: u16 = $width;
            let height: u16 = $height;
            assert!(
                width >= $crate::definitions::icon_definition::__MINIMUM_COMPONENT_SIZE
                    && height >= $crate::definitions::icon_definition::__MINIMUM_COMPONENT_SIZE,
                "icon width and height must be at least 10 canvas units"
            );
            #[allow(clippy::disallowed_methods)]
            $crate::definitions::icon_definition::IconDefinition::__new(
                $svg_image,
                $crate::definitions::icon_definition::__Dimension::new(width, height),
            )
        }
    };
}
pub(crate) use icon_definition;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macro_creates_icon_definition() {
        const ICON: IconDefinition = icon_definition!("<svg></svg>", (32, 24));
        const MINIMUM_SIZE_ICON: IconDefinition = icon_definition!("<svg></svg>", (10, 10));

        assert_eq!(ICON.svg_image(), "<svg></svg>");
        assert_eq!(ICON.dimensions(), Dimension::new(32, 24));
        assert_eq!(MINIMUM_SIZE_ICON.dimensions(), Dimension::new(10, 10));
    }
}
