use super::Dimension;
use camino::{Utf8Path, Utf8PathBuf};

/// Editable drawing dimensions and icon associated with a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// Unresolved icon path.
    icon: Utf8PathBuf,
}

impl GuiMetadata {
    /// Creates new GUI metadata with the given dimensions and icon path.
    #[must_use]
    pub const fn new(dimensions: Dimension, icon: Utf8PathBuf) -> Self {
        Self { dimensions, icon }
    }

    /// Returns the unrotated dimensions in drawing coordinates.
    #[must_use]
    pub const fn dimensions(&self) -> Dimension {
        self.dimensions
    }

    /// Returns the unresolved icon path.
    #[must_use]
    pub fn icon(&self) -> &Utf8Path {
        self.icon.as_path()
    }

    /// Sets the unrotated dimensions.
    pub const fn set_dimensions(&mut self, dimensions: Dimension) {
        self.dimensions = dimensions;
    }

    /// Sets the unresolved icon path.
    pub fn set_icon(&mut self, icon: Utf8PathBuf) {
        self.icon = icon;
    }
}

impl From<GuiMetadata> for crate::constant::GuiMetadata {
    fn from(metadata: GuiMetadata) -> Self {
        Self::new(metadata.dimensions.into(), metadata.icon)
    }
}
