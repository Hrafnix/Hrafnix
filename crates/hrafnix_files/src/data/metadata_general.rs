use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Descriptive information shared by model and component files.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MetadataFile {
    /// Name shown to users.
    display_name: ShareableString,
    /// Free-form description.
    description: ShareableString,
    /// Author of the file.
    author: ShareableString,
    /// Minimum Hrafnix version required by the file and its saved child instances.
    ///
    /// Model and component files derive this value; instance snapshots keep the child's.
    minimum_version: MinimumVersion,
}

impl MetadataFile {
    /// Creates new descriptive metadata for a model or component file.
    #[must_use]
    pub(crate) const fn new(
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

    /// Returns the display name shown to users.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns the free-form description.
    #[must_use]
    pub const fn description(&self) -> &ShareableString {
        &self.description
    }

    /// Returns the author of the file.
    #[must_use]
    pub const fn author(&self) -> &ShareableString {
        &self.author
    }

    /// Returns the minimum Hrafnix version required by the file and its saved children.
    #[must_use]
    pub const fn minimum_version(&self) -> MinimumVersion {
        self.minimum_version
    }

    /// Replaces the minimum Hrafnix version with a derived requirement.
    pub(crate) const fn set_minimum_version(&mut self, minimum_version: MinimumVersion) {
        self.minimum_version = minimum_version;
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.display_name = store.launder(&self.display_name);
        self.description = store.launder(&self.description);
        self.author = store.launder(&self.author);
    }
}
