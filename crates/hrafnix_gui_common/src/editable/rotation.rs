/// An editable clockwise quarter-turn rotation about the center of unrotated drawing bounds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Rotation {
    /// No rotation.
    #[default]
    Degrees0 = 0,
    /// A 90-degree rotation.
    Degrees90 = 90,
    /// A 180-degree rotation.
    Degrees180 = 180,
    /// A 270-degree rotation.
    Degrees270 = 270,
}

impl Rotation {
    /// Rounds clockwise degrees to the nearest quarter turn, wrapping full turns.
    ///
    /// Ties round clockwise.
    #[must_use]
    pub fn from_degrees(degrees: u16) -> Self {
        crate::constant::Rotation::from_degrees(degrees).into()
    }

    /// Returns the rotation in degrees.
    #[must_use]
    pub const fn degrees(self) -> u16 {
        match self {
            Self::Degrees0 => 0,
            Self::Degrees90 => 90,
            Self::Degrees180 => 180,
            Self::Degrees270 => 270,
        }
    }
}

impl From<crate::constant::Rotation> for Rotation {
    fn from(rotation: crate::constant::Rotation) -> Self {
        match rotation {
            crate::constant::Rotation::Degrees0 => Self::Degrees0,
            crate::constant::Rotation::Degrees90 => Self::Degrees90,
            crate::constant::Rotation::Degrees180 => Self::Degrees180,
            crate::constant::Rotation::Degrees270 => Self::Degrees270,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Rotation;

    #[test]
    fn rotations_report_their_degrees() {
        assert_eq!(Rotation::default(), Rotation::Degrees0);
        for (rotation, degrees) in [
            (Rotation::Degrees0, 0),
            (Rotation::Degrees90, 90),
            (Rotation::Degrees180, 180),
            (Rotation::Degrees270, 270),
        ] {
            assert_eq!(rotation.degrees(), degrees);
        }
    }
}
