use hrafnix_keys::ProjectKey;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

pub use hrafnix_domain::project::{PackageVersion, ProjectPackage};

/// Project information stored in a Hrafnix TOML manifest.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectFile {
    /// Package metadata declared by the project.
    package: ProjectPackage,
    /// Unresolved dependencies mapped to their exact package versions.
    dependencies: BTreeMap<ProjectKey, PackageVersion>,
}

impl ProjectFile {
    /// Creates project file data, dropping any self-dependency.
    #[must_use]
    pub fn new(
        package: ProjectPackage,
        mut dependencies: BTreeMap<ProjectKey, PackageVersion>,
    ) -> Self {
        dependencies.remove(package.name());
        Self {
            package,
            dependencies,
        }
    }

    /// Validates this snapshot without modifying it or accessing disk.
    ///
    /// # Errors
    ///
    /// No errors are currently possible. The result type matches component and
    /// model validation for a consistent file-data API.
    #[allow(
        clippy::unused_self,
        clippy::unnecessary_wraps,
        reason = "Projects are valid by construction; keep the same validation API as other files."
    )]
    pub const fn validate(&self) -> Result<(), MessageCollector> {
        Ok(())
    }

    /// Returns the project's package metadata.
    #[must_use]
    pub const fn package(&self) -> &ProjectPackage {
        &self.package
    }

    /// Returns dependency names and their exact versions in key order.
    #[must_use]
    pub const fn dependencies(&self) -> &BTreeMap<ProjectKey, PackageVersion> {
        &self.dependencies
    }

    /// Interns the project's strings in `store`, preserving their values.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.package.launder(store);
        self.dependencies = self
            .dependencies
            .iter()
            .map(|(name, version)| {
                let mut name = name.clone();
                name.launder(store);
                (name, *version)
            })
            .collect();
    }
}
