use super::Dimension;
use camino::{Utf8Path, Utf8PathBuf};

/// Drawing dimensions and icon associated with a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// Icon path, stored unchanged rather than opened or resolved during file I/O.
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

    /// Returns the icon path.
    #[must_use]
    pub fn icon(&self) -> &Utf8Path {
        self.icon.as_path()
    }
}

impl From<GuiMetadata> for crate::editable::GuiMetadata {
    fn from(metadata: GuiMetadata) -> Self {
        Self::new(metadata.dimensions.into(), metadata.icon)
    }
}
