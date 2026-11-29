use crate::common::serialize::{serialize_project_key, serialize_shareable_string};
use crate::data::project::{ProjectFile, ProjectPackage};
use crate::data::source::PackageVersion;
use hrafnix_keys::ProjectKey;
use hrafnix_shareable_string::ShareableString;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::BTreeMap;

/// The current project file envelope.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct ProjectWriter {
    /// Version tag identifying the serialized schema.
    #[serde(serialize_with = "serialize_shareable_string")]
    file_version: ShareableString,
    /// Project package metadata under the named root table.
    package: PackageDataWriter,
    /// Exact dependency versions, omitted when no dependencies are declared.
    #[serde(
        skip_serializing_if = "BTreeMap::is_empty",
        serialize_with = "serialize_dependencies"
    )]
    dependencies: BTreeMap<ShareableString, String>,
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
            dependencies: project
                .dependencies()
                .iter()
                .map(|(name, version)| {
                    (
                        name.as_shareable_string().clone(),
                        format_package_version(*version),
                    )
                })
                .collect(),
        }
    }
}

impl From<&ProjectPackage> for PackageDataWriter {
    fn from(package: &ProjectPackage) -> Self {
        Self {
            name: package.name().clone(),
            version: format_package_version(package.version()),
        }
    }
}

/// Formats an exact package version using the project manifest representation.
fn format_package_version(version: PackageVersion) -> String {
    format!(
        "{}.{}.{}",
        version.major(),
        version.minor(),
        version.patch()
    )
}

/// Serializes dependency names as plain strings in key order.
fn serialize_dependencies<S: Serializer>(
    dependencies: &BTreeMap<ShareableString, String>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(dependencies.len()))?;
    for (name, version) in dependencies {
        map.serialize_entry(name.as_str(), version)?;
    }
    map.end()
}
