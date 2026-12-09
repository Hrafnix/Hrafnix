use crate::common::serialize::serialize_shareable_string;
use crate::scheme::writer::graphics::{DimensionWriter, FontSizeWriter, PositionWriter};
use hrafnix_gui_common::constant::decoration_foreground::{
    ForegroundDecoration, ForegroundDecorationKind, ImageDecoration, ImageFit, TextDecoration,
};
use hrafnix_shareable_string::ShareableString;
use serde::Serialize;

/// The current JSON representation of a foreground decoration used when writing.
#[derive(Debug, Serialize)]
pub(crate) struct ForegroundDecorationWriter {
    /// Identifier of the decoration.
    #[serde(serialize_with = "serialize_shareable_string")]
    id: ShareableString,
    /// Position.
    position: PositionWriter,
    /// Dimensions.
    dimensions: DimensionWriter,
    /// The applicable text or image payload.
    kind: ForegroundDecorationKindWriter,
}

impl From<&ForegroundDecoration> for ForegroundDecorationWriter {
    fn from(decoration: &ForegroundDecoration) -> Self {
        let position = decoration.position();
        let dimensions = decoration.dimensions();
        Self {
            id: decoration.id().clone(),
            position: PositionWriter::from(&position),
            dimensions: DimensionWriter::from(&dimensions),
            kind: ForegroundDecorationKindWriter::from(decoration.kind()),
        }
    }
}

/// The current JSON representation of foreground content variants.
#[derive(Debug, Serialize)]
enum ForegroundDecorationKindWriter {
    /// Text content.
    Text(TextDecorationWriter),
    /// Image content and fitting mode.
    Image(ImageDecorationWriter),
}

impl From<&ForegroundDecorationKind> for ForegroundDecorationKindWriter {
    fn from(kind: &ForegroundDecorationKind) -> Self {
        match kind {
            ForegroundDecorationKind::Text(text) => Self::Text(text.into()),
            ForegroundDecorationKind::Image(image) => Self::Image(image.into()),
        }
    }
}
/// The current JSON representation of text content and styling.
#[derive(Debug, Serialize)]
struct TextDecorationWriter {
    /// Displayed text.
    #[serde(serialize_with = "serialize_shareable_string")]
    text: ShareableString,
    /// Font size in stored hundredths.
    font_size: FontSizeWriter,
}

impl From<&TextDecoration> for TextDecorationWriter {
    fn from(text: &TextDecoration) -> Self {
        let font_size = text.font_size();
        Self {
            text: text.text().clone(),
            font_size: FontSizeWriter::from(&font_size),
        }
    }
}

/// The current JSON representation of an image source and fitting mode.
#[derive(Debug, Serialize)]
struct ImageDecorationWriter {
    /// Path stored unchanged.
    path: String,
    /// Fitting mode.
    fit: ImageFitWriter,
}

impl From<&ImageDecoration> for ImageDecorationWriter {
    fn from(image: &ImageDecoration) -> Self {
        Self {
            path: image.path().as_str().to_owned(),
            fit: ImageFitWriter::from(image.fit()),
        }
    }
}

/// The current JSON representation of image fitting modes.
#[derive(Debug, Serialize)]
enum ImageFitWriter {
    /// Show the whole image.
    Contain,
    /// Cover the bounds.
    Cover,
    /// Stretch to the bounds.
    Fill,
}

impl From<ImageFit> for ImageFitWriter {
    fn from(fit: ImageFit) -> Self {
        match fit {
            ImageFit::Contain => Self::Contain,
            ImageFit::Cover => Self::Cover,
            ImageFit::Fill => Self::Fill,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ForegroundDecorationWriter;
    use crate::common::deserialize::RootObject;
    use crate::scheme::reader::v1::decoration_foreground::ForegroundDecorationReaderV1;
    use hrafnix_gui_common::constant::decoration_foreground::{
        ForegroundDecoration, ForegroundDecorationKind, ImageDecoration, ImageFit, TextDecoration,
    };
    use hrafnix_gui_common::constant::{
        dimension::Dimension, font_size::FontSize, position::Position,
    };
    use serde_json::{Value, json};

    /// Checks the exact wire format and reads it back through the independent reader.
    fn assert_round_trip(decoration: &ForegroundDecoration, expected: &Value) {
        let json = serde_json::to_string(&ForegroundDecorationWriter::from(decoration)).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&json).unwrap(), *expected);
        let reader: RootObject<ForegroundDecorationReaderV1> = serde_json::from_str(&json).unwrap();
        assert_eq!(ForegroundDecoration::from(reader.document), *decoration);
    }

    #[test]
    fn text_matches_the_nested_reader_schema() {
        let decoration = ForegroundDecoration::new(
            "label".into(),
            Position::new(-10, 20),
            Dimension::new(100, 50),
            ForegroundDecorationKind::Text(TextDecoration::new(
                "Title \u{3b1}".into(),
                FontSize::new(2050),
            )),
        );
        assert_round_trip(
            &decoration,
            &json!({
                "id": "label",
                "position": {"x": -10, "y": 20},
                "dimensions": {"width": 100, "height": 50},
                "kind": {
                    "Text": {
                        "text": "Title \u{3b1}",
                        "font_size": 2050,
                    },
                },
            }),
        );
    }

    #[test]
    fn images_match_the_nested_reader_schema() {
        for (fit, encoded) in [
            (ImageFit::Contain, "Contain"),
            (ImageFit::Cover, "Cover"),
            (ImageFit::Fill, "Fill"),
        ] {
            let decoration = ForegroundDecoration::new(
                "image".into(),
                Position::new(-10, -20),
                Dimension::new(100, 50),
                ForegroundDecorationKind::Image(ImageDecoration::new(
                    "../images/missing \u{3b1}.svg".into(),
                    fit,
                )),
            );
            assert_round_trip(
                &decoration,
                &json!({
                    "id": "image",
                    "position": {"x": -10, "y": -20},
                    "dimensions": {"width": 100, "height": 50},
                    "kind": {
                        "Image": {
                            "path": "../images/missing \u{3b1}.svg",
                            "fit": encoded,
                        },
                    },
                }),
            );
        }
    }
}
