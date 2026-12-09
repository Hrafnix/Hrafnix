/// An immutable clockwise quarter-turn rotation about the center of unrotated drawing bounds.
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
    pub const fn from_degrees(degrees: u16) -> Self {
        match degrees % 360 {
            45..=134 => Self::Degrees90,
            135..=224 => Self::Degrees180,
            225..=314 => Self::Degrees270,
            _ => Self::Degrees0,
        }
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

impl From<crate::editable::Rotation> for Rotation {
    fn from(rotation: crate::editable::Rotation) -> Self {
        match rotation {
            crate::editable::Rotation::Degrees0 => Self::Degrees0,
            crate::editable::Rotation::Degrees90 => Self::Degrees90,
            crate::editable::Rotation::Degrees180 => Self::Degrees180,
            crate::editable::Rotation::Degrees270 => Self::Degrees270,
        }
    }
}
