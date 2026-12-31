use crate::project::ProjectPackage;
use hrafnix_keys::BuiltinComponentKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Provenance of a component instance, stored without resolving its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentSource {
    /// A component definition stored in another package.
    ExternalFile {
        /// Package and version containing the component file.
        package: ProjectPackage,
        /// Component file name within the package's `components/` directory, stored unchanged.
        path: ShareableString,
    },
    /// A component definition stored in a file.
    File {
        /// Component file name within the project's `components/` directory, stored unchanged.
        path: ShareableString,
    },
    /// A component definition supplied by the application.
    Builtin {
        /// Plugin, component identifier, and built-in version.
        key: BuiltinComponentKey,
    },
}

impl ComponentSource {
    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        match self {
            Self::ExternalFile { package, path } => {
                package.launder(store);
                *path = store.launder(&*path);
            }
            Self::File { path } => *path = store.launder(&*path),
            Self::Builtin { key } => key.launder(store),
        }
    }
}
