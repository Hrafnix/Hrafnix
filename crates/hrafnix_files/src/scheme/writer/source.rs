use crate::common::serialize::{serialize_project_key, serialize_shareable_string};
use crate::data::project::ProjectPackage;
use hrafnix_common::project::PackageVersion;
use hrafnix_common::source::ComponentSource;
use hrafnix_keys::ProjectKey;
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;

/// Current JSON representation of an unresolved source reference.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ComponentSourceWriter {
    /// External file-defined component provenance.
    ExternalFile {
        /// Package containing the component.
        package: ProjectPackageWriter,
        /// Unresolved component path.
        #[serde(serialize_with = "serialize_shareable_string")]
        path: ShareableString,
    },
    /// Local file-defined component provenance.
    File {
        /// Unresolved component path.
        #[serde(serialize_with = "serialize_shareable_string")]
        path: ShareableString,
    },
    /// Built-in component provenance.
    Builtin {
        /// Built-in name.
        #[serde(serialize_with = "serialize_shareable_string")]
        name: ShareableString,
        /// Built-in version.
        version: u32,
    },
}

impl From<&ComponentSource> for ComponentSourceWriter {
    fn from(source: &ComponentSource) -> Self {
        match source {
            ComponentSource::ExternalFile { package, path } => Self::ExternalFile {
                package: package.into(),
                path: path.as_str().into(),
            },
            ComponentSource::File { path } => Self::File {
                path: path.as_str().into(),
            },
            ComponentSource::Builtin { name, version } => Self::Builtin {
                name: name.clone(),
                version: *version,
            },
        }
    }
}

/// Current JSON representation of a package name and version.
#[derive(Debug, Serialize)]
pub(crate) struct ProjectPackageWriter {
    /// Validated project identifier, serialized as a plain string.
    #[serde(serialize_with = "serialize_project_key")]
    name: ProjectKey,
    /// Package version.
    version: PackageVersionWriter,
}

impl From<&ProjectPackage> for ProjectPackageWriter {
    fn from(package: &ProjectPackage) -> Self {
        Self {
            name: package.name().clone(),
            version: package.version().into(),
        }
    }
}

/// Current JSON representation of a package version.
#[derive(Debug, Serialize)]
pub(crate) struct PackageVersionWriter {
    /// Major version component.
    major: u16,
    /// Minor version component.
    minor: u16,
    /// Patch version component.
    patch: u16,
}

impl From<PackageVersion> for PackageVersionWriter {
    fn from(version: PackageVersion) -> Self {
        Self {
            major: version.major(),
            minor: version.minor(),
            patch: version.patch(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentSourceWriter;
    use crate::data::project::ProjectPackage;
    use hrafnix_common::project::PackageVersion;
    use hrafnix_common::source::ComponentSource;
    use hrafnix_keys::project_key;
    use serde_json::json;

    #[test]
    fn writes_loose_files_without_a_package_or_standalone_version() {
        let source = ComponentSource::File {
            path: "../missing.hxc".into(),
        };
        assert_eq!(
            serde_json::to_value(ComponentSourceWriter::from(&source)).unwrap(),
            json!({"type": "file", "path": "../missing.hxc"}),
        );
    }

    #[test]
    fn writes_packaged_files_and_builtins_with_their_distinct_version_shapes() {
        let source = ComponentSource::ExternalFile {
            package: ProjectPackage::new(
                project_key!("@example/package").into(),
                PackageVersion::from_parts(1, 2, u16::MAX),
            ),
            path: "components/example.hxc".into(),
        };
        assert_eq!(
            serde_json::to_value(ComponentSourceWriter::from(&source)).unwrap(),
            json!({
                "type": "external_file", "path": "components/example.hxc",
                "package": {"name": "@example/package", "version": {"major": 1, "minor": 2, "patch": 65535}},
            }),
        );
        let source = ComponentSource::Builtin {
            name: "builtin.example".into(),
            version: u32::MAX,
        };
        assert_eq!(
            serde_json::to_value(ComponentSourceWriter::from(&source)).unwrap(),
            json!({"type": "builtin", "name": "builtin.example", "version": u32::MAX}),
        );
    }
}
