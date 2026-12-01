use crate::data::project::ProjectPackage;
use hrafnix_keys::ProjectKey;
use hrafnix_message::message::Message;
use serde::Deserialize;

/// The version 1 TOML representation of the required `package` table.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PackageReaderV1 {
    /// Plain-string project identifier, validated during conversion.
    name: String,
    /// Plain-string package version, validated during conversion.
    version: String,
}

impl TryFrom<PackageReaderV1> for ProjectPackage {
    type Error = Message;

    fn try_from(package: PackageReaderV1) -> Result<Self, Self::Error> {
        Ok(Self::new(
            ProjectKey::new(package.name.into())?,
            package.version.parse()?,
        ))
    }
}
