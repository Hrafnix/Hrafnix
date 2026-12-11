use std::fmt;

/// Minimum Hrafnix major/minor version required by a file or component.
///
/// Versions are ordered by major first, then minor; component registry versions
/// and package versions are separate identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MinimumVersion {
    /// Major Hrafnix version.
    major: u16,
    /// Minor Hrafnix version.
    minor: u16,
}

impl MinimumVersion {
    /// Major/minor version of this Hrafnix build, taken from the workspace version.
    pub const CURRENT: Self = Self::new(
        parse_version_part(env!("CARGO_PKG_VERSION_MAJOR")),
        parse_version_part(env!("CARGO_PKG_VERSION_MINOR")),
    );

    /// Creates a minimum Hrafnix version.
    #[must_use]
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// Returns the major version.
    #[must_use]
    pub const fn major(self) -> u16 {
        self.major
    }

    /// Returns the minor version.
    #[must_use]
    pub const fn minor(self) -> u16 {
        self.minor
    }

    /// Returns whether this version is newer than `other`, comparing major first.
    #[must_use]
    pub const fn is_newer_than(self, other: Self) -> bool {
        self.major > other.major || (self.major == other.major && self.minor > other.minor)
    }
}

impl fmt::Display for MinimumVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.major, self.minor)
    }
}

/// Parses a Cargo version component at compile time, failing the build if it is
/// not a decimal `u16`.
const fn parse_version_part(text: &str) -> u16 {
    let parsed = u16::from_str_radix(text, 10);
    assert!(parsed.is_ok(), "version component must be a decimal u16");
    match parsed {
        Ok(value) => value,
        Err(_) => 0,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::MinimumVersion;

    #[test]
    fn preserves_unsigned_version_parts() {
        const VERSION: MinimumVersion = MinimumVersion::new(u16::MAX, u16::MAX);
        assert_eq!(VERSION.major(), u16::MAX);
        assert_eq!(VERSION.minor(), u16::MAX);
        assert_eq!(MinimumVersion::new(0, 0).major(), 0);
        assert_eq!(MinimumVersion::new(0, 0).minor(), 0);
    }

    #[test]
    fn current_matches_the_workspace_version() {
        let mut parts = env!("CARGO_PKG_VERSION").split('.');
        assert_eq!(
            MinimumVersion::CURRENT,
            MinimumVersion::new(
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            )
        );
    }

    #[test]
    fn newer_than_matches_ordering_and_displays_major_dot_minor() {
        for (first, second) in [
            (MinimumVersion::new(2, 0), MinimumVersion::new(1, u16::MAX)),
            (MinimumVersion::new(1, 3), MinimumVersion::new(1, 2)),
            (MinimumVersion::new(1, 2), MinimumVersion::new(1, 2)),
            (MinimumVersion::new(0, 0), MinimumVersion::new(0, 1)),
        ] {
            assert_eq!(first.is_newer_than(second), first > second);
            assert_eq!(second.is_newer_than(first), second > first);
        }
        assert_eq!(MinimumVersion::new(12, 3).to_string(), "12.3");
    }

    #[test]
    fn orders_complete_versions_instead_of_individual_parts() {
        assert!(MinimumVersion::new(2, 0) > MinimumVersion::new(1, u16::MAX));
        assert!(MinimumVersion::new(1, 3) > MinimumVersion::new(1, 2));
        assert_eq!(
            MinimumVersion::new(1, u16::MAX).max(MinimumVersion::new(2, 0)),
            MinimumVersion::new(2, 0)
        );
    }
}
