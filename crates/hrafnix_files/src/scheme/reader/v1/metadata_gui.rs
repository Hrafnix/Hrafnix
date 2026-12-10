use crate::common::deserialize::{StringTagDeserializer, deserialize_object};
use crate::scheme::reader::v1::graphics::DimensionReaderV1;
use hrafnix_gui_common::Icon;
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use serde::{Deserialize, Deserializer};

/// The version 1 JSON representation of GUI metadata.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GuiMetadataReaderV1 {
    /// Dimensions in drawing coordinates.
    #[serde(deserialize_with = "deserialize_object")]
    dimensions: DimensionReaderV1,
    /// Tagged file or built-in icon reference.
    #[serde(deserialize_with = "deserialize_object")]
    icon: IconReaderV1,
}

/// The version 1 JSON representation of an unresolved icon reference.
#[derive(Debug, Deserialize)]
#[serde(
    remote = "Self",
    tag = "type",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum IconReaderV1 {
    /// An unresolved file icon.
    File {
        /// Path retained without filesystem access.
        path: String,
    },
    /// A marker referring to the instance's built-in source.
    Builtin {},
}

impl<'de> Deserialize<'de> for IconReaderV1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::deserialize(StringTagDeserializer(deserializer))
    }
}

impl From<GuiMetadataReaderV1> for GuiMetadata {
    fn from(metadata: GuiMetadataReaderV1) -> Self {
        let icon = match metadata.icon {
            IconReaderV1::File { path } => Icon::File(path.into()),
            IconReaderV1::Builtin {} => Icon::Builtin,
        };
        Self::new(metadata.dimensions.into(), icon)
    }
}

#[cfg(test)]
mod tests {
    use super::GuiMetadataReaderV1;
    use crate::common::deserialize::RootObject;
    use hrafnix_gui_common::Icon;
    use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
    use serde_json::{Value, json};

    /// Reads GUI metadata from serialized text so JSON errors keep positions.
    fn read(value: &Value) -> Result<GuiMetadata, serde_json::Error> {
        let text = serde_json::to_string(value).unwrap();
        serde_json::from_str::<RootObject<GuiMetadataReaderV1>>(&text)
            .map(|reader| reader.document.into())
    }

    /// Checks that reading fails with a positioned JSON data error.
    fn assert_data_error(value: &Value) {
        let error = read(value).unwrap_err();
        assert!(error.is_data(), "{value}: {error}");
        assert!(error.line() > 0, "{value}: {error}");
        assert!(error.column() > 0, "{value}: {error}");
    }

    /// Creates GUI metadata with explicit dimensions and an unresolved icon path.
    fn metadata_json() -> Value {
        json!({
            "dimensions": {"width": 100, "height": 50},
            "icon": {"type": "file", "path": "../icons/missing.svg"},
        })
    }

    #[test]
    fn dimensions_and_icon_paths_are_preserved() {
        for path in [
            "",
            "../icons/missing \u{3b1}.svg",
            " leading and trailing spaces ",
            r"C:\icons\missing.png",
        ] {
            let mut value = metadata_json();
            value["icon"] = json!({"type": "file", "path": path});
            let metadata = read(&value).unwrap();
            assert_eq!(metadata.dimensions().width(), 100);
            assert_eq!(metadata.dimensions().height(), 50);
            assert_eq!(metadata.icon(), &Icon::File(path.into()));
        }
    }

    #[test]
    fn fields_are_required_and_unknown_fields_are_rejected() {
        for field in ["dimensions", "icon"] {
            let mut value = metadata_json();
            value.as_object_mut().unwrap().remove(field);
            assert_data_error(&value);
        }
        for field in ["ports", "extra"] {
            let mut value = metadata_json();
            value[field] = json!([]);
            assert_data_error(&value);
        }
        let mut value = metadata_json();
        value["dimensions"]["extra"] = json!(1);
        assert_data_error(&value);
        let mut value = metadata_json();
        value["rotation"] = json!(0);
        assert_data_error(&value);
    }

    #[test]
    fn icon_requires_a_tagged_reference_without_svg() {
        let mut value = metadata_json();
        value["icon"] = json!({"type": "builtin"});
        assert_eq!(read(&value).unwrap().icon(), &Icon::Builtin);
        for invalid in [
            Value::Null,
            json!(123),
            json!(false),
            json!([]),
            json!({}),
            json!("icon.svg"),
            json!({"type": "file"}),
            json!({"type": "file", "path": null}),
            json!({"type": "file", "path": 1}),
            json!({"type": "svg", "data": "<svg/>"}),
            json!({"type": "builtin", "path": "icon.svg"}),
            json!({"type": "builtin", "svg": "<svg/>"}),
            json!({"type": "file", "path": "", "extra": true}),
            json!({"type": 0, "path": "icon.svg"}),
            json!({"type": 1}),
            json!({"type": "File", "path": "icon.svg"}),
            json!(["file", "icon.svg"]),
        ] {
            let mut value = metadata_json();
            value["icon"] = invalid;
            assert_data_error(&value);
        }
    }

    #[test]
    fn dimensions_require_unsigned_16_bit_integers() {
        for size in [0, u16::MAX] {
            let mut value = metadata_json();
            value["dimensions"] = json!({"width": size, "height": size});
            let metadata = read(&value).unwrap();
            assert_eq!(metadata.dimensions().width(), size);
            assert_eq!(metadata.dimensions().height(), size);
        }
        for field in ["width", "height"] {
            let mut missing = metadata_json();
            missing["dimensions"].as_object_mut().unwrap().remove(field);
            assert_data_error(&missing);
            for invalid in [
                json!(-1),
                json!(65536),
                json!(1.5),
                json!(100.0),
                json!("100"),
                Value::Null,
                json!(true),
                json!([]),
                json!({}),
            ] {
                let mut value = metadata_json();
                value["dimensions"][field] = invalid;
                assert_data_error(&value);
            }
        }
    }

    #[test]
    fn structs_require_json_objects() {
        for invalid in [
            json!([{"width": 100, "height": 50}, {"type": "file", "path": "icon.svg"}]),
            Value::Null,
            json!(false),
            json!(100),
            json!("metadata"),
        ] {
            let error = read(&invalid).unwrap_err();
            // Root-level type errors can be reported before any column advances.
            assert!(error.is_data(), "{invalid}: {error}");
            assert!(error.line() > 0, "{invalid}: {error}");
        }
        for invalid in [
            json!([100, 50]),
            Value::Null,
            json!(false),
            json!(100),
            json!("dimensions"),
        ] {
            let mut value = metadata_json();
            value["dimensions"] = invalid;
            assert_data_error(&value);
        }
    }

    #[test]
    fn duplicate_fields_are_rejected() {
        for json in [
            r#"{"dimensions":{"width":100,"height":50},"icon":{"type":"file","path":"a.svg"},"icon":{"type":"builtin"}}"#,
            r#"{"dimensions":{"width":100,"height":50},"dimensions":{"width":1,"height":2},"icon":{"type":"builtin"}}"#,
            r#"{"dimensions":{"width":100,"width":1,"height":50},"icon":{"type":"builtin"}}"#,
            r#"{"dimensions":{"width":100,"height":50,"height":1},"icon":{"type":"builtin"}}"#,
            r#"{"dimensions":{"width":100,"height":50},"icon":{"type":"file","path":"a.svg","path":"b.svg"}}"#,
            r#"{"dimensions":{"width":100,"height":50},"icon":{"type":"builtin","type":"file"}}"#,
        ] {
            let error = serde_json::from_str::<RootObject<GuiMetadataReaderV1>>(json).unwrap_err();
            assert!(error.is_data(), "{json}: {error}");
            assert!(error.line() > 0, "{json}: {error}");
            assert!(error.column() > 0, "{json}: {error}");
        }
    }
}
