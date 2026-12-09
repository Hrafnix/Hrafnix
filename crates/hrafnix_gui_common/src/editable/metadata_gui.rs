use super::{Dimension, Rotation};
use camino::{Utf8Path, Utf8PathBuf};

/// Editable drawing dimensions, rotation, and icon associated with a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// Clockwise rotation of the icon and ports about the center of their bounds.
    rotation: Rotation,
    /// Unresolved icon path.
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

    /// Returns the unresolved icon path.
    #[must_use]
    pub fn icon(&self) -> &Utf8Path {
        self.icon.as_path()
    }

    /// Sets the unrotated dimensions.
    pub const fn set_dimensions(&mut self, dimensions: Dimension) {
        self.dimensions = dimensions;
    }

    /// Sets the clockwise rotation.
    pub const fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
    }

    /// Sets the unresolved icon path.
    pub fn set_icon(&mut self, icon: Utf8PathBuf) {
        self.icon = icon;
    }
}

impl From<GuiMetadata> for crate::constant::GuiMetadata {
    fn from(metadata: GuiMetadata) -> Self {
        Self::new(
            metadata.dimensions.into(),
            metadata.rotation.into(),
            metadata.icon,
        )
    }
}
