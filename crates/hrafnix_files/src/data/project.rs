use crate::data::source::PackageVersion;
use hrafnix_keys::ProjectKey;
use hrafnix_shareable_string::SharedStringStore;

/// Project information stored in a Hrafnix TOML manifest.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectFile {
    /// Package metadata declared by the project.
    package: ProjectPackage,
}

impl ProjectFile {
    /// Creates project file data.
    #[must_use]
    pub(crate) const fn new(package: ProjectPackage) -> Self {
        Self { package }
    }

    /// Returns the project's package metadata.
    #[must_use]
    pub const fn package(&self) -> &ProjectPackage {
        &self.package
    }

    /// Interns the project's strings in `store`, preserving their values.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.package.launder(store);
    }
}

/// Package metadata declared in a project manifest's `package` table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectPackage {
    /// Validated project identifier, optionally scoped.
    name: ProjectKey,
    /// Package version parsed from the manifest.
    version: PackageVersion,
}

impl ProjectPackage {
    /// Creates project package metadata.
    #[must_use]
    pub(crate) const fn new(name: ProjectKey, version: PackageVersion) -> Self {
        Self { name, version }
    }

    /// Returns the validated project name.
    #[must_use]
    pub const fn name(&self) -> &ProjectKey {
        &self.name
    }

    /// Returns the package version.
    #[must_use]
    pub const fn version(&self) -> PackageVersion {
        self.version
    }

    /// Interns the project name in `store`, preserving its value.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.name.launder(store);
    }
}
