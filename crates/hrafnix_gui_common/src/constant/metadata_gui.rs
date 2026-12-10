use super::Dimension;
use crate::Icon;

/// Drawing dimensions and icon associated with a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// Icon reference, retained without resolution.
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
}

impl From<GuiMetadata> for crate::editable::GuiMetadata {
    fn from(metadata: GuiMetadata) -> Self {
        Self::new(metadata.dimensions.into(), metadata.icon)
    }
}
