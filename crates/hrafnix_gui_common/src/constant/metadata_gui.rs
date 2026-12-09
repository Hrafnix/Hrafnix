use super::{Dimension, Rotation};
use camino::{Utf8Path, Utf8PathBuf};

/// Drawing dimensions, rotation, and icon associated with a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// Clockwise rotation of the icon and ports about the center of their bounds.
    rotation: Rotation,
    /// Icon path, stored unchanged rather than opened or resolved during file I/O.
    icon: Utf8PathBuf,
}

impl GuiMetadata {
    /// Creates new GUI metadata with the given dimensions, rotation, and icon path.
    #[must_use]
    pub const fn new(dimensions: Dimension, rotation: Rotation, icon: Utf8PathBuf) -> Self {
        Self {
            dimensions,
            rotation,
            icon,
        }
    }

    /// Returns the unrotated dimensions in drawing coordinates.
    #[must_use]
    pub const fn dimensions(&self) -> Dimension {
        self.dimensions
    }

    /// Returns the clockwise rotation about the center of the unrotated icon bounds.
    #[must_use]
    pub const fn rotation(&self) -> Rotation {
        self.rotation
    }

    /// Returns the icon path.
    #[must_use]
    pub fn icon(&self) -> &Utf8Path {
        self.icon.as_path()
    }
}

impl From<GuiMetadata> for crate::editable::GuiMetadata {
    fn from(metadata: GuiMetadata) -> Self {
        Self::new(
            metadata.dimensions.into(),
            metadata.rotation.into(),
            metadata.icon,
        )
    }
}
