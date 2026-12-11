use super::{Dimension, FontSize, Position};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// Text or an image in front of a model's or component's contents.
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

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.id = store.launder(&self.id);
        self.kind.launder(store);
    }
}

/// The content allowed in a foreground layer.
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

/// Text content and styling for a foreground decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextDecoration {
    /// The displayed text.
    text: ShareableString,
    /// Font size in hundredths of a drawing unit: `2000` represents `20.00`.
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

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.text = store.launder(&self.text);
    }
}

/// Image content and fitting for a foreground decoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageDecoration {
    /// Image path, stored unchanged rather than opened or resolved during file I/O.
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

    /// Returns the image path.
    #[must_use]
    pub fn path(&self) -> &Utf8Path {
        self.path.as_path()
    }

    /// Returns how the image fits within the decoration's bounds.
    #[must_use]
    pub const fn fit(&self) -> ImageFit {
        self.fit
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

impl From<ForegroundDecoration> for crate::editable::ForegroundDecoration {
    fn from(decoration: ForegroundDecoration) -> Self {
        Self::new(
            decoration.id,
            decoration.position.into(),
            decoration.dimensions.into(),
            decoration.kind.into(),
        )
    }
}

impl From<ForegroundDecorationKind> for crate::editable::ForegroundDecorationKind {
    fn from(kind: ForegroundDecorationKind) -> Self {
        match kind {
            ForegroundDecorationKind::Text(text) => Self::Text(text.into()),
            ForegroundDecorationKind::Image(image) => Self::Image(image.into()),
        }
    }
}

impl From<TextDecoration> for crate::editable::TextDecoration {
    fn from(text: TextDecoration) -> Self {
        Self::new(text.text, text.font_size.into())
    }
}

impl From<ImageDecoration> for crate::editable::ImageDecoration {
    fn from(image: ImageDecoration) -> Self {
        Self::new(image.path, image.fit.into())
    }
}

impl From<ImageFit> for crate::editable::ImageFit {
    fn from(fit: ImageFit) -> Self {
        match fit {
            ImageFit::Contain => Self::Contain,
            ImageFit::Cover => Self::Cover,
            ImageFit::Fill => Self::Fill,
        }
    }
}
