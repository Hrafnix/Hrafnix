use crate::common::deserialize::deserialize_object;
use crate::scheme::reader::v1::graphics::{DimensionReaderV1, RotationReaderV1};
use hrafnix_gui_common::constant::metadata_gui::GuiMetadata;
use serde::Deserialize;

/// The version 1 JSON representation of GUI metadata.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GuiMetadataReaderV1 {
    /// Dimensions in drawing coordinates.
    #[serde(deserialize_with = "deserialize_object")]
    dimensions: DimensionReaderV1,
    /// Clockwise unsigned integer degrees, rounded to the nearest quarter turn.
    rotation: RotationReaderV1,
    /// Icon path, stored unchanged rather than opened or resolved during file I/O.
    icon: String,
}

impl From<GuiMetadataReaderV1> for GuiMetadata {
    fn from(metadata: GuiMetadataReaderV1) -> Self {
        Self::new(
            metadata.dimensions.into(),
            metadata.rotation.into(),
            metadata.icon.into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::GuiMetadataReaderV1;
    use crate::common::deserialize::RootObject;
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
            "rotation": 0,
            "icon": "../icons/missing.svg",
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
            value["icon"] = json!(path);
            let metadata = read(&value).unwrap();
            assert_eq!(metadata.dimensions().width(), 100);
            assert_eq!(metadata.dimensions().height(), 50);
            assert_eq!(metadata.icon().as_str(), path);
        }
    }

    #[test]
    fn fields_are_required_and_unknown_fields_are_rejected() {
        for field in ["dimensions", "rotation", "icon"] {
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
    }

    #[test]
    fn icon_rejects_non_string_values() {
        for invalid in [Value::Null, json!(123), json!(false), json!([]), json!({})] {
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
            json!([{"width": 100, "height": 50}, 0, "icon.svg"]),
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
            r#"{"dimensions":{"width":100,"height":50},"rotation":0,"icon":"a.svg","icon":"b.svg"}"#,
            r#"{"dimensions":{"width":100,"height":50},"rotation":0,"dimensions":{"width":1,"height":2},"icon":""}"#,
            r#"{"dimensions":{"width":100,"width":1,"height":50},"rotation":0,"icon":""}"#,
            r#"{"dimensions":{"width":100,"height":50,"height":1},"rotation":0,"icon":""}"#,
            r#"{"dimensions":{"width":100,"height":50},"rotation":0,"rotation":90,"icon":""}"#,
        ] {
            let error = serde_json::from_str::<RootObject<GuiMetadataReaderV1>>(json).unwrap_err();
            assert!(error.is_data(), "{json}: {error}");
            assert!(error.line() > 0, "{json}: {error}");
            assert!(error.column() > 0, "{json}: {error}");
        }
    }
}
