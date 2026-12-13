use crate::minimum_version::MinimumVersion;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Editable descriptive metadata for a model or component.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Metadata {
    /// Name shown to users.
    display_name: ShareableString,
    /// Free-form description.
    description: ShareableString,
    /// Author of the document.
    author: ShareableString,
    /// Minimum version from the source snapshot, derived again when saved.
    minimum_version: MinimumVersion,
}

impl From<Metadata> for crate::constant::Metadata {
    fn from(metadata: Metadata) -> Self {
        Self::new(
            metadata.display_name,
            metadata.description,
            metadata.author,
            metadata.minimum_version,
        )
    }
}

impl Metadata {
    /// Creates descriptive metadata with the source's minimum version requirement.
    #[must_use]
    pub const fn new(
        display_name: ShareableString,
        description: ShareableString,
        author: ShareableString,
        minimum_version: MinimumVersion,
    ) -> Self {
        Self {
            display_name,
            description,
            author,
            minimum_version,
        }
    }

    /// Returns the name shown to users.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns the description.
    #[must_use]
    pub const fn description(&self) -> &ShareableString {
        &self.description
    }

    /// Returns the author.
    #[must_use]
    pub const fn author(&self) -> &ShareableString {
        &self.author
    }

    /// Returns the minimum version requirement of the source snapshot.
    #[must_use]
    pub const fn minimum_version(&self) -> MinimumVersion {
        self.minimum_version
    }

    /// Sets the name shown to users.
    pub fn set_display_name(&mut self, display_name: ShareableString) {
        self.display_name = display_name;
    }

    /// Sets the description.
    pub fn set_description(&mut self, description: ShareableString) {
        self.description = description;
    }

    /// Sets the author.
    pub fn set_author(&mut self, author: ShareableString) {
        self.author = author;
    }

    /// Interns this value's strings while preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.display_name = store.launder(&self.display_name);
        self.description = store.launder(&self.description);
        self.author = store.launder(&self.author);
    }
}
