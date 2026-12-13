use super::{Dimension, FontSize, Position};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Editable text or an image in front of a model's or component's contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundDecoration {
    /// Identifier of the decoration.
    id: ShareableString,
    /// Position in drawing coordinates.
    position: Position,
    /// Dimensions in drawing coordinates.
    dimensions: Dimension,
    /// The content of the decoration, including its type-specific style.
    kind: ForegroundDecorationKind,
}

impl ForegroundDecoration {
    /// Creates a new foreground decoration with the given identifier, bounds, and content.
    #[must_use]
    pub const fn new(
        id: ShareableString,
        position: Position,
        dimensions: Dimension,
        kind: ForegroundDecorationKind,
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

    /// Returns the content of the decoration, including its type-specific style.
    #[must_use]
    pub const fn kind(&self) -> &ForegroundDecorationKind {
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

    /// Replaces the content and its type-specific style.
    pub fn set_kind(&mut self, kind: ForegroundDecorationKind) {
        self.kind = kind;
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id = store.launder(&self.id);
        self.kind.launder(store);
    }
}

/// The editable content allowed in a foreground layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForegroundDecorationKind {
    /// Text displayed within the decoration's bounds.
    Text(TextDecoration),
    /// An image displayed within the decoration's bounds.
    Image(ImageDecoration),
}

impl ForegroundDecorationKind {
    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        match self {
            Self::Text(text) => text.launder(store),
            Self::Image(_) => {}
        }
    }
}

/// Editable text content and styling for a foreground decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextDecoration {
    /// The displayed text.
    text: ShareableString,
    /// Font size in hundredths of a drawing unit.
    font_size: FontSize,
}

impl TextDecoration {
    /// Creates new text decoration content with the given text and font size.
    #[must_use]
    pub const fn new(text: ShareableString, font_size: FontSize) -> Self {
        Self { text, font_size }
    }

    /// Returns the displayed text.
    #[must_use]
    pub const fn text(&self) -> &ShareableString {
        &self.text
    }

    /// Returns the font size in hundredths of a drawing unit.
    #[must_use]
    pub const fn font_size(&self) -> FontSize {
        self.font_size
    }

    /// Sets the displayed text.
    pub fn set_text(&mut self, text: ShareableString) {
        self.text = text;
    }

    /// Sets the font size in hundredths of a drawing unit.
    pub const fn set_font_size(&mut self, font_size: FontSize) {
        self.font_size = font_size;
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.text = store.launder(&self.text);
    }
}

/// Editable image content and fitting for a foreground decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageDecoration {
    /// Unresolved image path.
    path: Utf8PathBuf,
    /// How the image fits within the decoration's bounds.
    fit: ImageFit,
}

impl ImageDecoration {
    /// Creates new image decoration content with the given path and fit mode.
    #[must_use]
    pub const fn new(path: Utf8PathBuf, fit: ImageFit) -> Self {
        Self { path, fit }
    }

    /// Returns the unresolved image path.
    #[must_use]
    pub fn path(&self) -> &Utf8Path {
        self.path.as_path()
    }

    /// Returns how the image fits within the decoration's bounds.
    #[must_use]
    pub const fn fit(&self) -> ImageFit {
        self.fit
    }

    /// Sets the unresolved image path.
    pub fn set_path(&mut self, path: Utf8PathBuf) {
        self.path = path;
    }

    /// Sets how the image fits within its bounds.
    pub const fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }
}

/// How an image fits within its decoration's bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFit {
    /// Preserve the aspect ratio and show the whole image within the bounds.
    Contain,
    /// Preserve the aspect ratio and cover the bounds, cropping if necessary.
    Cover,
    /// Stretch the image to fill the bounds.
    Fill,
}

impl From<ForegroundDecoration> for crate::constant::ForegroundDecoration {
    fn from(decoration: ForegroundDecoration) -> Self {
        Self::new(
            decoration.id,
            decoration.position.into(),
            decoration.dimensions.into(),
            decoration.kind.into(),
        )
    }
}

impl From<ForegroundDecorationKind> for crate::constant::ForegroundDecorationKind {
    fn from(kind: ForegroundDecorationKind) -> Self {
        match kind {
            ForegroundDecorationKind::Text(text) => Self::Text(text.into()),
            ForegroundDecorationKind::Image(image) => Self::Image(image.into()),
        }
    }
}

impl From<TextDecoration> for crate::constant::TextDecoration {
    fn from(text: TextDecoration) -> Self {
        Self::new(text.text, text.font_size.into())
    }
}

impl From<ImageDecoration> for crate::constant::ImageDecoration {
    fn from(image: ImageDecoration) -> Self {
        Self::new(image.path, image.fit.into())
    }
}

impl From<ImageFit> for crate::constant::ImageFit {
    fn from(fit: ImageFit) -> Self {
        match fit {
            ImageFit::Contain => Self::Contain,
            ImageFit::Cover => Self::Cover,
            ImageFit::Fill => Self::Fill,
        }
    }
}
