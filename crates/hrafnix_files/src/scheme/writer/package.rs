use crate::common::serialize::{serialize_project_key, serialize_shareable_string};
use crate::data::project::{ProjectFile, ProjectPackage};
use hrafnix_keys::ProjectKey;
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;

/// The current project file envelope.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct ProjectWriter {
    /// Version tag identifying the serialized schema.
    #[serde(serialize_with = "serialize_shareable_string")]
    file_version: ShareableString,
    /// Project package metadata under the named root table.
    package: PackageDataWriter,
}

/// The current TOML representation of project package metadata.
#[derive(Debug, Serialize)]
struct PackageDataWriter {
    /// Validated project identifier, serialized as a plain string.
    #[serde(serialize_with = "serialize_project_key")]
    name: ProjectKey,
    /// Package version serialized as major.minor.patch.
    version: String,
}

impl From<ProjectFile> for ProjectWriter {
    fn from(project: ProjectFile) -> Self {
        Self {
            file_version: "1".into(),
            package: project.package().into(),
        }
    }
}

impl From<&ProjectPackage> for PackageDataWriter {
    fn from(package: &ProjectPackage) -> Self {
        let version = package.version();
        Self {
            name: package.name().clone(),
            version: format!(
                "{}.{}.{}",
                version.major(),
                version.minor(),
                version.patch()
            ),
        }
    }
}
