use crate::data::project::ProjectPackage;
use crate::data::source::PackageVersion;
use hrafnix_keys::ProjectKey;
use hrafnix_message::message::{Message, MessageCategory};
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
            parse_package_version(&package.version)?,
        ))
    }
}

/// Parses three unsigned 16-bit version components without leading zeros.
pub(crate) fn parse_package_version(version: &str) -> Result<PackageVersion, Message> {
    let invalid_version = || {
        Message::error_with_param(
            MessageCategory::Project,
            "project_version_invalid_format",
            "version",
            version,
        )
    };
    let mut parts = version.split('.');
    let mut parse_part = || {
        let part = parts.next().ok_or_else(&invalid_version)?;
        if part.is_empty()
            || !part.bytes().all(|byte| byte.is_ascii_digit())
            || (part.len() > 1 && part.starts_with('0'))
        {
            return Err(invalid_version());
        }
        part.parse::<u16>().map_err(|_| invalid_version())
    };
    let major = parse_part()?;
    let minor = parse_part()?;
    let patch = parse_part()?;
    if parts.next().is_some() {
        return Err(invalid_version());
    }
    Ok(PackageVersion::new(major, minor, patch))
}
