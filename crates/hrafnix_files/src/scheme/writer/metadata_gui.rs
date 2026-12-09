use crate::scheme::writer::graphics::{DimensionWriter, RotationWriter};
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use serde::Serialize;

/// The current JSON representation of GUI metadata used when writing.
#[derive(Debug, Serialize)]
pub(crate) struct GuiMetadataWriter {
    /// Dimensions in drawing coordinates.
    dimensions: DimensionWriter,
    /// Clockwise quarter-turn rotation in integer degrees.
    rotation: RotationWriter,
    /// Icon path stored unchanged.
    icon: String,
}

impl From<&GuiMetadata> for GuiMetadataWriter {
    fn from(metadata: &GuiMetadata) -> Self {
        Self {
            dimensions: DimensionWriter::from(&metadata.dimensions()),
            rotation: RotationWriter::from(&metadata.rotation()),
            icon: metadata.icon().as_str().to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GuiMetadataWriter;
    use crate::common::deserialize::RootObject;
    use crate::scheme::reader::v1::metadata_gui::GuiMetadataReaderV1;
    use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
    use hrafnix_gui_common::constant::{dimension::Dimension, rotation::Rotation};
    use serde_json::{Value, json};

    #[test]
    fn metadata_matches_the_nested_reader_schema() {
        for (width, height) in [(100, 50), (0, u16::MAX), (u16::MAX, 0)] {
            for (path, rotation) in [
                ("", Rotation::Degrees0),
                ("../icons/missing \u{3b1}.svg", Rotation::Degrees90),
                (" leading and trailing spaces ", Rotation::Degrees180),
                (r"C:\icons\missing.png", Rotation::Degrees270),
            ] {
                let metadata =
                    GuiMetadata::new(Dimension::new(width, height), rotation, path.into());
                let json = serde_json::to_string(&GuiMetadataWriter::from(&metadata)).unwrap();
                assert_eq!(
                    serde_json::from_str::<Value>(&json).unwrap(),
                    json!({
                        "dimensions": {"width": width, "height": height},
                        "rotation": rotation.degrees(),
                        "icon": path,
                    }),
                );
                let reader: RootObject<GuiMetadataReaderV1> = serde_json::from_str(&json).unwrap();
                assert_eq!(GuiMetadata::from(reader.document), metadata);
            }
        }
    }
}
