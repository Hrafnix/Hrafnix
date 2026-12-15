use crate::common::deserialize::{StringTagDeserializer, deserialize_object};
use crate::data::project::ProjectPackage;
use hrafnix_domain::project::PackageVersion;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey, ProjectKey};
use hrafnix_message::message::Message;
use serde::{Deserialize, Deserializer};

/// Version 1 source reference selected by a plain-string type tag.
#[derive(Debug, Deserialize)]
#[serde(
    remote = "Self",
    tag = "type",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub(crate) enum ComponentSourceReaderV1 {
    /// Unresolved external file reference.
    ExternalFile {
        /// Required package name and version.
        #[serde(deserialize_with = "deserialize_object")]
        package: ProjectPackageReaderV1,
        /// Unresolved component path.
        path: String,
    },
    /// Unresolved local file reference.
    File {
        /// Unresolved component path.
        path: String,
    },
    /// Unresolved built-in reference.
    Builtin {
        /// Plain-string plugin identifier, validated during conversion.
        plugin: String,
        /// Plain-string component identifier, validated during conversion.
        component_key: String,
        /// Built-in version.
        version: u32,
    },
}

impl<'de> Deserialize<'de> for ComponentSourceReaderV1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(StringTagDeserializer(deserializer))
    }
}

impl TryFrom<ComponentSourceReaderV1> for ComponentSource {
    type Error = Message;

    fn try_from(source: ComponentSourceReaderV1) -> Result<Self, Self::Error> {
        Ok(match source {
            ComponentSourceReaderV1::ExternalFile { package, path } => Self::ExternalFile {
                package: package.try_into()?,
                path: path.into(),
            },
            ComponentSourceReaderV1::File { path } => Self::File { path: path.into() },
            ComponentSourceReaderV1::Builtin {
                plugin,
                component_key,
                version,
            } => Self::Builtin {
                key: BuiltinComponentKey::new(
                    PluginKey::new(plugin.into())?,
                    ComponentKey::new(component_key.into())?,
                    version,
                ),
            },
        })
    }
}

/// Version 1 package reference with a required name and version.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectPackageReaderV1 {
    /// Plain-string project identifier, validated during conversion.
    name: String,
    /// Package version.
    #[serde(deserialize_with = "deserialize_object")]
    version: PackageVersionReaderV1,
}

impl TryFrom<ProjectPackageReaderV1> for ProjectPackage {
    type Error = Message;

    fn try_from(package: ProjectPackageReaderV1) -> Result<Self, Self::Error> {
        Ok(Self::new(
            ProjectKey::new(package.name.into())?,
            package.version.into(),
        ))
    }
}

/// Version 1 package version with required major, minor, and patch integers.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PackageVersionReaderV1 {
    /// Major version component.
    major: u16,
    /// Minor version component.
    minor: u16,
    /// Patch version component.
    patch: u16,
}

impl From<PackageVersionReaderV1> for PackageVersion {
    fn from(version: PackageVersionReaderV1) -> Self {
        Self::from_parts(version.major, version.minor, version.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentSourceReaderV1;
    use crate::common::deserialize::RootObject;
    use crate::data::project::ProjectPackage;
    use hrafnix_domain::project::PackageVersion;
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_keys::{builtin_component_key, project_key};
    use serde_json::json;

    #[test]
    fn reads_loose_packaged_and_builtin_sources_without_resolution() {
        for (value, expected) in [
            (
                json!({"type": "file", "path": "../missing.hxc"}),
                ComponentSource::File {
                    path: "../missing.hxc".into(),
                },
            ),
            (
                json!({
                    "type": "external_file", "path": "components/example.hxc",
                    "package": {"name": "@example/package", "version": {"major": 1, "minor": 2, "patch": 65535}},
                }),
                ComponentSource::ExternalFile {
                    package: ProjectPackage::new(
                        project_key!("@example/package").into(),
                        PackageVersion::from_parts(1, 2, u16::MAX),
                    ),
                    path: "components/example.hxc".into(),
                },
            ),
            (
                json!({"type": "builtin", "plugin": "builtin", "component_key": "example", "version": u32::MAX}),
                ComponentSource::Builtin {
                    key: builtin_component_key!("builtin", "example", u32::MAX).into(),
                },
            ),
        ] {
            let reader: RootObject<ComponentSourceReaderV1> =
                serde_json::from_value(value).unwrap();
            assert_eq!(
                ComponentSource::try_from(reader.document).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn rejects_invalid_package_names() {
        for (name, message_key) in [
            ("", "keys_project_key_empty"),
            ("example.package", "keys_project_key_invalid_format"),
            ("@scope/Invalid", "keys_project_key_invalid_format"),
            ("con", "keys_project_key_invalid_format"),
        ] {
            let reader: RootObject<ComponentSourceReaderV1> = serde_json::from_value(json!({
                "type": "external_file", "path": "example.hxc",
                "package": {"name": name, "version": {"major": 1, "minor": 2, "patch": 3}},
            }))
            .unwrap();
            let error = ComponentSource::try_from(reader.document).unwrap_err();
            assert_eq!(error.translate_data().message_key().as_str(), message_key);
        }
    }

    #[test]
    fn rejects_invalid_builtin_keys_with_localized_errors() {
        for field in ["plugin", "component_key"] {
            for (key, message_key) in [
                ("", "keys_identifier_empty"),
                ("true", "keys_identifier_reserved"),
                ("false", "keys_identifier_reserved"),
                ("a_key", "keys_identifier_invalid_prefix"),
                ("z_key", "keys_identifier_invalid_prefix"),
                ("Invalid", "keys_identifier_invalid_character"),
                ("@scope/name", "keys_identifier_invalid_character"),
                ("builtin.example", "keys_identifier_invalid_character"),
            ] {
                let mut value = json!({
                    "type": "builtin", "plugin": "builtin", "component_key": "example", "version": 0
                });
                value[field] = json!(key);
                let reader: RootObject<ComponentSourceReaderV1> =
                    serde_json::from_value(value).unwrap();
                let error = ComponentSource::try_from(reader.document).unwrap_err();
                assert_eq!(error.translate_data().message_key().as_str(), message_key);
            }
        }
    }

    #[test]
    fn rejects_invalid_tags_fields_and_versions() {
        for value in [
            json!({"type": 0, "path": "example.hxc"}),
            json!({"type": "unknown", "path": "example.hxc"}),
            json!({"type": "file"}),
            json!({"type": "file", "path": "", "package": null}),
            json!({"type": "external_file", "path": "example.hxc"}),
            json!({"type": "file", "path": "", "extra": 1}),
            json!({"type": "builtin", "name": "builtin.example", "version": 1}),
            json!({"type": "builtin", "component_key": "example", "version": 1}),
            json!({"type": "builtin", "plugin": "builtin", "version": 1}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "example"}),
            json!({"type": "builtin", "plugin": 0, "component_key": "example", "version": 1}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": 0, "version": 1}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "example", "version": -1}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "example", "version": 4294967296_u64}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "example", "version": 1.0}),
            json!({"type": "builtin", "plugin": "builtin", "component_key": "example", "version": 1, "name": "builtin.example"}),
            json!({"type": "external_file", "path": "", "package": {"name": "example", "version": [1, 2, 3]}}),
            json!({"type": "external_file", "path": "", "package": {"name": "example", "version": {"major": 1, "minor": 2}}}),
            json!({"type": "external_file", "path": "", "package": {"name": "example", "version": {"major": 65536, "minor": 2, "patch": 3}}}),
        ] {
            assert!(
                serde_json::from_value::<RootObject<ComponentSourceReaderV1>>(value.clone())
                    .is_err(),
                "{value}"
            );
        }
    }
}
