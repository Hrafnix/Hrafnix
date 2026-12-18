use crate::message::{Message, MessageCategory, MessageLevel};
use crate::path::Path;
use hrafnix_shareable_string::{ShareableString, TranslateMessage};
use std::collections::HashMap;

/// Configures a diagnostic before constructing a [`Message`].
#[derive(Debug, Clone)]
#[must_use]
pub struct MessageBuilder {
    /// Source file, if known.
    file_path: Option<Path>,
    /// Object within the file.
    object_path: Option<Path>,
    /// Item within the object.
    item_path: Option<Path>,
    /// Diagnostic severity.
    level: MessageLevel,
    /// Diagnostic category.
    category: MessageCategory,
    /// Number of occurrences represented by the diagnostic.
    occurrence_count: u64,
    /// Translation key.
    message_key: ShareableString,
    /// Named translation parameters.
    message_params: HashMap<ShareableString, ShareableString>,
    /// Additional diagnostic detail.
    extra_detail: Option<ShareableString>,
}

impl MessageBuilder {
    /// Starts a diagnostic with its required severity, category, and translation key.
    pub fn new<S: Into<ShareableString>>(
        level: MessageLevel,
        category: MessageCategory,
        message_key: S,
    ) -> Self {
        Self {
            file_path: None,
            object_path: None,
            item_path: None,
            level,
            category,
            occurrence_count: 1,
            message_key: message_key.into(),
            message_params: HashMap::new(),
            extra_detail: None,
        }
    }

    /// Adds or replaces one named translation parameter.
    pub fn with_param(
        mut self,
        name: impl Into<ShareableString>,
        value: impl Into<ShareableString>,
    ) -> Self {
        self.message_params.insert(name.into(), value.into());
        self
    }

    /// Replaces all named translation parameters.
    pub fn with_params(mut self, params: HashMap<ShareableString, ShareableString>) -> Self {
        self.message_params = params;
        self
    }

    /// Sets or clears the source file path.
    pub fn with_file_path(mut self, path: impl Into<Option<Path>>) -> Self {
        self.file_path = path.into();
        self
    }

    /// Sets or clears the file-local object path.
    pub fn with_object_path(mut self, path: impl Into<Option<Path>>) -> Self {
        self.object_path = path.into();
        self
    }

    /// Sets or clears the object-local item path.
    pub fn with_item_path(mut self, path: impl Into<Option<Path>>) -> Self {
        self.item_path = path.into();
        self
    }

    /// Sets the diagnostic severity.
    pub const fn with_level(mut self, level: MessageLevel) -> Self {
        self.level = level;
        self
    }

    /// Sets the diagnostic category.
    pub const fn with_category(mut self, category: MessageCategory) -> Self {
        self.category = category;
        self
    }

    /// Sets the number of occurrences, which defaults to one.
    pub const fn with_occurrence_count(mut self, count: u64) -> Self {
        self.occurrence_count = count;
        self
    }

    /// Replaces the translation key and parameters.
    pub fn with_translate_data(mut self, translate_data: TranslateMessage) -> Self {
        (self.message_key, self.message_params) = translate_data.into_parts();
        self
    }

    /// Sets or clears additional diagnostic detail.
    pub fn with_extra_detail(mut self, detail: impl Into<Option<ShareableString>>) -> Self {
        self.extra_detail = detail.into();
        self
    }

    /// Builds the configured [`Message`].
    #[must_use]
    pub fn build(self) -> Message {
        Message::new(
            self.level,
            self.category,
            TranslateMessage::new(self.message_key, self.message_params),
            self.extra_detail,
            self.occurrence_count,
            self.file_path,
            self.object_path,
            self.item_path,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_all_configured_fields_and_preserves_them_when_reopened() {
        let file = Path::new("models/example.hxm");
        let object = Path::new("gain");
        let item = Path::new("input");
        let translation = TranslateMessage::new(
            "invalid_input".into(),
            HashMap::from([("value".into(), "high".into())]),
        );
        let detail = ShareableString::from("expected a number");
        let message =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "placeholder")
                .with_level(MessageLevel::Warning)
                .with_category(MessageCategory::Component)
                .with_file_path(file.clone())
                .with_object_path(object.clone())
                .with_item_path(item.clone())
                .with_occurrence_count(3)
                .with_translate_data(translation.clone())
                .with_extra_detail(detail.clone())
                .build();

        assert_eq!(message.level(), MessageLevel::Warning);
        assert_eq!(message.category(), MessageCategory::Component);
        assert_eq!(message.file_path(), Some(&file));
        assert_eq!(message.object_path(), Some(&object));
        assert_eq!(message.item_path(), Some(&item));
        assert_eq!(message.occurrence_count(), 3);
        assert_eq!(message.translate_data(), &translation);
        assert_eq!(message.extra_detail(), Some(&detail));
        assert_eq!(message.clone().into_builder().build(), message);
    }
}
