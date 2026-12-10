use super::Dimension;
use crate::Icon;

/// Editable drawing dimensions and icon associated with a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// Unresolved icon reference.
    icon: Icon,
}

impl GuiMetadata {
    /// Creates new GUI metadata with the given dimensions and icon reference.
    #[must_use]
    pub const fn new(dimensions: Dimension, icon: Icon) -> Self {
        Self { dimensions, icon }
    }

    /// Returns the unrotated dimensions in drawing coordinates.
    #[must_use]
    pub const fn dimensions(&self) -> Dimension {
        self.dimensions
    }

    /// Returns the unresolved icon reference.
    #[must_use]
    pub const fn icon(&self) -> &Icon {
        &self.icon
    }

    /// Sets the unrotated dimensions.
    pub const fn set_dimensions(&mut self, dimensions: Dimension) {
        self.dimensions = dimensions;
    }

    /// Sets the unresolved icon reference.
    pub fn set_icon(&mut self, icon: Icon) {
        self.icon = icon;
    }
}

impl From<GuiMetadata> for crate::constant::GuiMetadata {
    fn from(metadata: GuiMetadata) -> Self {
        Self::new(metadata.dimensions.into(), metadata.icon)
    }
}
