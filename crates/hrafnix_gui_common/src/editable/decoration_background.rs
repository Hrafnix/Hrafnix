use super::{Dimension, Position};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// An editable shape behind a model's or component's contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundDecoration {
    /// Identifier of the decoration.
    id: ShareableString,
    /// Position in drawing coordinates.
    position: Position,
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// The shape of the decoration.
    kind: BackgroundDecorationKind,
}

impl BackgroundDecoration {
    /// Creates a new background decoration with the given identifier, bounds, and shape.
    #[must_use]
    pub const fn new(
        id: ShareableString,
        position: Position,
        dimensions: Dimension,
        kind: BackgroundDecorationKind,
    ) -> Self {
        Self {
            id,
            position,
            dimensions,
            kind,
        }
    }

    /// Returns the identifier of the decoration.
    #[must_use]
    pub const fn id(&self) -> &ShareableString {
        &self.id
    }

    /// Returns the position in drawing coordinates.
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the dimensions in drawing coordinates.
    #[must_use]
    pub const fn dimensions(&self) -> Dimension {
        self.dimensions
    }

    /// Returns the shape of the decoration.
    #[must_use]
    pub const fn kind(&self) -> &BackgroundDecorationKind {
        &self.kind
    }

    /// Sets the identifier.
    pub fn set_id(&mut self, id: ShareableString) {
        self.id = id;
    }

    /// Sets the position.
    pub const fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    /// Sets the dimensions.
    pub const fn set_dimensions(&mut self, dimensions: Dimension) {
        self.dimensions = dimensions;
    }

    /// Sets the shape.
    pub const fn set_kind(&mut self, kind: BackgroundDecorationKind) {
        self.kind = kind;
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id = store.launder(&self.id);
    }
}

/// The shapes allowed in a background layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackgroundDecorationKind {
    /// A rectangular outline.
    Frame,
}

impl From<BackgroundDecoration> for crate::constant::BackgroundDecoration {
    fn from(decoration: BackgroundDecoration) -> Self {
        Self::new(
            decoration.id,
            decoration.position.into(),
            decoration.dimensions.into(),
            decoration.kind.into(),
        )
    }
}

impl From<BackgroundDecorationKind> for crate::constant::BackgroundDecorationKind {
    fn from(kind: BackgroundDecorationKind) -> Self {
        match kind {
            BackgroundDecorationKind::Frame => Self::Frame,
        }
    }
}
