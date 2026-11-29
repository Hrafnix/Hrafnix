use crate::common::deserialize::{deserialize_entries, deserialize_object};
use crate::common::validate::unique_entries;
use crate::data::project::{ProjectFile, ProjectPackage};
use crate::scheme::reader::v1::package::PackageReaderV1;
use hrafnix_common::project::PackageVersion;
use hrafnix_keys::ProjectKey;
use hrafnix_message::message::{Message, MessageCategory};
use serde::Deserialize;

/// Project data selected by the `file-version` tag.
#[derive(Debug, Deserialize)]
#[serde(tag = "file-version", deny_unknown_fields)]
pub(crate) enum ProjectReader {
    /// Version 1 project data.
    #[serde(rename = "1")]
    V1 {
        /// Project package metadata under the named root table.
        #[serde(deserialize_with = "deserialize_object")]
        package: PackageReaderV1,
        /// Optional dependency names mapped to exact version strings.
        #[serde(default, deserialize_with = "deserialize_entries")]
        dependencies: Vec<(String, String)>,
    },
}

impl TryFrom<ProjectReader> for ProjectFile {
    type Error = Message;

    fn try_from(reader: ProjectReader) -> Result<Self, Self::Error> {
        match reader {
            ProjectReader::V1 {
                package,
                dependencies,
            } => {
                let package: ProjectPackage = package.try_into()?;
                let dependencies = unique_entries(dependencies, "files_duplicate_dependency_key")?
                    .into_iter()
                    .map(|(name, version)| {
                        let name = ProjectKey::new(name.into())?;
                        if &name == package.name() {
                            return Err(Message::error_with_param(
                                MessageCategory::Project,
                                "project_self_dependency",
                                "key",
                                name.as_str(),
                            ));
                        }
                        Ok((name, version.parse::<PackageVersion>()?))
                    })
                    .collect::<Result<_, Message>>()?;
                Ok(Self::new(package, dependencies))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectReader;
    use crate::common::test_support::read_str;
    use crate::data::project::ProjectFile;

    #[test]
    fn duplicate_dependencies_are_rejected_during_conversion() {
        for dependencies in [
            r#"{"sensors":"1.2.3","sensors":"2.0.0"}"#,
            r#"{"sensors":"1.2.3","\u0073ensors":"2.0.0"}"#,
        ] {
            let document = format!(
                r#"{{"file-version":"1","package":{{"name":"example","version":"3.2.1"}},"dependencies":{dependencies}}}"#
            );
            let error = read_str::<ProjectReader, ProjectFile>(&document)
                .unwrap_err()
                .message();
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_duplicate_dependency_key"
            );
            assert_eq!(error.translate_data().message_params()["key"], "sensors");
        }
    }
}
