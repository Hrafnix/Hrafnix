use crate::project::ProjectPackage;
use camino::Utf8PathBuf;
use hrafnix_keys::BuiltinComponentKey;
use hrafnix_shareable_string::SharedStringStore;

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
        /// Plugin, component identifier, and built-in version.
        key: BuiltinComponentKey,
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
            Self::Builtin { key } => key.launder(store),
        }
    }
}
