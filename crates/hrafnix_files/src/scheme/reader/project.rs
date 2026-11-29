use crate::common::deserialize::deserialize_object;
use crate::data::project::ProjectFile;
use crate::scheme::reader::v1::package::PackageReaderV1;
use hrafnix_message::message::Message;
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
    },
}

impl TryFrom<ProjectReader> for ProjectFile {
    type Error = Message;

    fn try_from(reader: ProjectReader) -> Result<Self, Self::Error> {
        match reader {
            ProjectReader::V1 { package } => Ok(Self::new(package.try_into()?)),
        }
    }
}
