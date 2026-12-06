use crate::project::ProjectPackage;
use camino::Utf8PathBuf;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Provenance of a component instance, stored without resolving its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentSource {
    /// A component definition stored in another package.
    ExternalFile {
        /// Package and version containing the component file.
        package: ProjectPackage,
        /// Component file name within the package's `components/` directory, stored unchanged.
        path: Utf8PathBuf,
    },
    /// A component definition stored in a file.
    File {
        /// Component file name within the project's `components/` directory, stored unchanged.
        path: Utf8PathBuf,
    },
    /// A component definition supplied by the application.
    Builtin {
        /// Built-in component name, such as `builtin.clock`.
        name: ShareableString,
        /// Built-in component version.
        version: u32,
    },
}

impl ComponentSource {
    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        match self {
            Self::ExternalFile { package, .. } => {
                package.launder(store);
            }
            Self::File { .. } => {}
            Self::Builtin { name, .. } => *name = store.launder(&*name),
        }
    }
}
