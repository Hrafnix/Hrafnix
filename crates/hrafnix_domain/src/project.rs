use hrafnix_keys::ProjectKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::SharedStringStore;
use std::fmt::{self, Display};
use std::str::FromStr;

/// Package metadata declared in a project manifest's `package` table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectPackage {
    /// Validated project identifier, optionally scoped.
    name: ProjectKey,
    /// Package version parsed from the manifest.
    version: PackageVersion,
}

impl ProjectPackage {
    /// Creates project package metadata.
    #[must_use]
    pub const fn new(name: ProjectKey, version: PackageVersion) -> Self {
        Self { name, version }
    }

    /// Returns the validated project name.
    #[must_use]
    pub const fn name(&self) -> &ProjectKey {
        &self.name
    }

    /// Sets the project name.
    pub fn set_name(&mut self, name: ProjectKey) {
        self.name = name;
    }

    /// Returns the package version.
    #[must_use]
    pub const fn version(&self) -> PackageVersion {
        self.version
    }

    /// Sets the project version.
    pub const fn set_version(&mut self, version: PackageVersion) {
        self.version = version;
    }

    /// Interns the project name in `store`, preserving its value.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.name.launder(store);
    }
}

/// A semantic package version with major, minor, and patch components.
///
/// Defaults to `0.1.0`. String parsing requires exactly three unsigned 16-bit
/// decimal components without leading zeros, prerelease suffixes, or build metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageVersion {
    /// Major version component.
    major: u16,
    /// Minor version component.
    minor: u16,
    /// Patch version component.
    patch: u16,
}

impl PackageVersion {
    /// Creates the default package version, `0.1.0`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            major: 0,
            minor: 1,
            patch: 0,
        }
    }

    /// Creates a new package version with the given major, minor, and patch numbers.
    #[must_use]
    pub const fn from_parts(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Returns the major version component.
    #[must_use]
    pub const fn major(self) -> u16 {
        self.major
    }

    /// Returns the minor version component.
    #[must_use]
    pub const fn minor(self) -> u16 {
        self.minor
    }

    /// Returns the patch version component.
    #[must_use]
    pub const fn patch(self) -> u16 {
        self.patch
    }
}

impl Default for PackageVersion {
    fn default() -> Self {
        Self::new()
    }
}

impl Display for PackageVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for PackageVersion {
    type Err = Message;

    fn from_str(version: &str) -> Result<Self, Self::Err> {
        let invalid_version = || {
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "design_project_version_invalid_format",
            )
            .with_param("version", version)
            .build()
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
        Ok(Self::from_parts(major, minor, patch))
    }
}

#[cfg(test)]
mod tests {
    use super::PackageVersion;
    use hrafnix_message::message::MessageCategory;

    #[test]
    fn new_and_default_return_initial_version() {
        const VERSION: PackageVersion = PackageVersion::new();
        assert_eq!(VERSION.major(), 0);
        assert_eq!(VERSION.minor(), 1);
        assert_eq!(VERSION.patch(), 0);
        assert_eq!(PackageVersion::default(), VERSION);
    }

    #[test]
    fn from_parts_preserves_components() {
        const VERSION: PackageVersion = PackageVersion::from_parts(u16::MAX, 2, 3);
        assert_eq!(VERSION.major(), u16::MAX);
        assert_eq!(VERSION.minor(), 2);
        assert_eq!(VERSION.patch(), 3);
    }

    #[test]
    fn parses_exact_versions() {
        for (text, expected) in [
            ("0.1.0", PackageVersion::new()),
            ("0.0.0", PackageVersion::from_parts(0, 0, 0)),
            ("1.2.3", PackageVersion::from_parts(1, 2, 3)),
            (
                "65535.65535.65535",
                PackageVersion::from_parts(u16::MAX, u16::MAX, u16::MAX),
            ),
        ] {
            assert_eq!(text.parse::<PackageVersion>(), Ok(expected), "{text}");
            assert_eq!(expected.to_string(), text);
        }
    }

    #[test]
    fn invalid_versions_preserve_localized_error() {
        for text in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.3.",
            ".2.3",
            "1..3",
            "1.2.",
            "+1.2.3",
            "-1.2.3",
            "1.+2.3",
            "1.2.-3",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "65536.2.3",
            "1.65536.3",
            "1.2.65536",
            "1.2.3-alpha",
            "1.2.3+build",
            " 1.2.3",
            "1.2.3 ",
            "1. 2.3",
            "1.2.a",
            "1.2.\0",
            "*",
            "^1.2.3",
            "~1.2.3",
            ">=1.2.3",
            "1.2.*",
            ">=1.0.0, <2.0.0",
        ] {
            let Err(error) = text.parse::<PackageVersion>() else {
                panic!("invalid version {text:?} was accepted");
            };
            assert_eq!(error.category(), MessageCategory::Project, "{text}");
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "design_project_version_invalid_format",
                "{text}"
            );
            assert_eq!(error.translate_data().message_params()["version"], text);
        }
    }
}
