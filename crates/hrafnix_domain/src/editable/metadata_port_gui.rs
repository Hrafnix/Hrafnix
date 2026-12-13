use super::PortLocation;

/// Editable drawing metadata for a port on a component's icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortGuiMetadata {
    /// Location within the icon's drawing dimensions.
    location: PortLocation,
}

impl PortGuiMetadata {
    /// Creates port drawing metadata with the given icon-local location.
    #[must_use]
    pub const fn new(location: PortLocation) -> Self {
        Self { location }
    }

    /// Returns the location within the icon's drawing dimensions.
    #[must_use]
    pub const fn location(&self) -> PortLocation {
        self.location
    }

    /// Sets the icon-local location.
    pub const fn set_location(&mut self, location: PortLocation) {
        self.location = location;
    }
}

impl From<PortGuiMetadata> for crate::constant::PortGuiMetadata {
    fn from(metadata: PortGuiMetadata) -> Self {
        Self::new(metadata.location.into())
    }
}
