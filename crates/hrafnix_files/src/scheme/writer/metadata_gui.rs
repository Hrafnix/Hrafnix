use crate::scheme::writer::graphics::DimensionWriter;
use hrafnix_gui_common::Icon;
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use serde::Serialize;

/// The current JSON representation of GUI metadata used when writing.
#[derive(Debug, Serialize)]
pub(crate) struct GuiMetadataWriter {
    /// Dimensions in drawing coordinates.
    dimensions: DimensionWriter,
    /// Tagged unresolved icon reference.
    icon: IconWriter,
}

/// The current tagged JSON icon reference.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IconWriter {
    /// An unresolved file icon.
    File {
        /// Path retained unchanged.
        path: String,
    },
    /// A marker referring to the instance's built-in source.
    Builtin {},
}

impl From<&GuiMetadata> for GuiMetadataWriter {
    fn from(metadata: &GuiMetadata) -> Self {
        Self {
            dimensions: DimensionWriter::from(&metadata.dimensions()),
            icon: match metadata.icon() {
                Icon::File(path) => IconWriter::File {
                    path: path.as_str().to_owned(),
                },
                Icon::Builtin => IconWriter::Builtin {},
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GuiMetadataWriter;
    use crate::common::deserialize::RootObject;
    use crate::scheme::reader::v1::metadata_gui::GuiMetadataReaderV1;
    use hrafnix_gui_common::Icon;
    use hrafnix_gui_common::constant::dimension::Dimension;
    use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
    use serde_json::{Value, json};

    #[test]
    fn metadata_matches_the_nested_reader_schema() {
        for (width, height) in [(100, 50), (0, u16::MAX), (u16::MAX, 0)] {
            for path in [
                "",
                "../icons/missing \u{3b1}.svg",
                " leading and trailing spaces ",
                r"C:\icons\missing.png",
            ] {
                let metadata =
                    GuiMetadata::new(Dimension::new(width, height), Icon::File(path.into()));
                let json = serde_json::to_string(&GuiMetadataWriter::from(&metadata)).unwrap();
                assert_eq!(
                    serde_json::from_str::<Value>(&json).unwrap(),
                    json!({
                        "dimensions": {"width": width, "height": height},
                        "icon": {"type": "file", "path": path},
                    }),
                );
                let reader: RootObject<GuiMetadataReaderV1> = serde_json::from_str(&json).unwrap();
                assert_eq!(GuiMetadata::from(reader.document), metadata);
            }
        }
    }

    #[test]
    fn builtin_icons_save_only_the_marker() {
        let metadata = GuiMetadata::new(Dimension::new(10, 20), Icon::Builtin);
        let value = serde_json::to_value(GuiMetadataWriter::from(&metadata)).unwrap();
        assert_eq!(value["icon"], json!({"type": "builtin"}));
        let reader: RootObject<GuiMetadataReaderV1> = serde_json::from_value(value).unwrap();
        assert_eq!(GuiMetadata::from(reader.document), metadata);
    }
}
