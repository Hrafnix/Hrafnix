use crate::path::Path;
use hrafnix_shareable_string::{ShareableString, SharedStringTranslationMap, TranslateMessage};
use std::fmt;

pub use crate::message_builder::MessageBuilder;

/// An enumeration representing the level of message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MessageLevel {
    /// A message that is for debugging purposes.
    Debug,
    /// A message that is informational in nature.
    Info,
    /// A message that is a warning.
    Warning,
    /// A message that is an error.
    Error,
}

impl fmt::Display for MessageLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            MessageLevel::Debug => "Debug",
            MessageLevel::Info => "Info",
            MessageLevel::Warning => "Warning",
            MessageLevel::Error => "Error",
        };
        f.write_str(s)
    }
}

/// A message that is associated with a specific category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MessageCategory {
    /// A message related to reading or writing files.
    File,
    /// A message related to the datastore.
    Datastore,
    /// A message related to a component.
    Component,
    /// A message related to a project.
    Project,
    /// A message related to expression parsing.
    ExpressionParsing,
    /// A message related to expression evaluation.
    ExpressionEvaluation,
    /// A message reporting a violated or invalid constraint.
    Constraint,
}

impl fmt::Display for MessageCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            MessageCategory::File => "File",
            MessageCategory::Datastore => "Datastore",
            MessageCategory::Component => "Component",
            MessageCategory::Project => "Project",
            MessageCategory::ExpressionParsing => "Expression Parsing",
            MessageCategory::ExpressionEvaluation => "Expression Evaluation",
            MessageCategory::Constraint => "Constraint",
        };
        f.write_str(s)
    }
}

/// A message with detailed information, including its path, level, category, and content.
///
/// Messages represent one occurrence by default. A
/// [`MessageCollector`](crate::message_collector::MessageCollector) combines occurrences of
/// matching diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The path of the file associated with this message.
    file_path: Option<Box<Path>>,
    /// The path of the object associated with this message.
    object_path: Option<Box<Path>>,
    /// The path of the item associated with this message.
    item_path: Option<Box<Path>>,
    /// The severity level of this message.
    level: MessageLevel,
    /// The category of this message.
    category: MessageCategory,
    /// The number of diagnostic occurrences represented by this message.
    occurrence_count: u64,
    /// The key/params for the message.
    translate_data: Box<TranslateMessage>,
    /// The translated message, if available.
    extra_detail: Option<ShareableString>,
}

impl Message {
    /// Constructs a diagnostic from its finalized fields.
    #[allow(
        clippy::too_many_arguments,
        reason = "Internal constructor for the fluent builder"
    )]
    pub(crate) fn new(
        level: MessageLevel,
        category: MessageCategory,
        translate_data: TranslateMessage,
        extra_detail: Option<ShareableString>,
        occurrence_count: u64,
        file_path: Option<Path>,
        object_path: Option<Path>,
        item_path: Option<Path>,
    ) -> Self {
        Self {
            file_path: file_path.map(Box::new),
            object_path: object_path.map(Box::new),
            item_path: item_path.map(Box::new),
            level,
            category,
            occurrence_count,
            translate_data: Box::new(translate_data),
            extra_detail,
        }
    }

    /// Reopens this diagnostic for rebuilding, preserving all its fields.
    pub fn into_builder(self) -> MessageBuilder {
        let (message_key, message_params) = self.translate_data.into_parts();
        MessageBuilder::new(self.level, self.category, message_key)
            .with_params(message_params)
            .with_extra_detail(self.extra_detail)
            .with_occurrence_count(self.occurrence_count)
            .with_file_path(self.file_path.map(|path| *path))
            .with_object_path(self.object_path.map(|path| *path))
            .with_item_path(self.item_path.map(|path| *path))
    }

    /// Overrides the number of diagnostic occurrences represented by this message.
    ///
    /// Does not merge messages or change their translation data.
    pub const fn override_occurrence_count(&mut self, occurrence_count: u64) {
        self.occurrence_count = occurrence_count;
    }

    /// Returns the source file, if known.
    #[must_use]
    pub const fn file_path(&self) -> Option<&Path> {
        match &self.file_path {
            Some(path) => Some(path),
            None => None,
        }
    }

    /// Returns the path of the object associated with this message.
    #[must_use]
    pub const fn object_path(&self) -> Option<&Path> {
        match &self.object_path {
            Some(path) => Some(path),
            None => None,
        }
    }

    /// Returns the path of the item associated with this message.
    #[must_use]
    pub const fn item_path(&self) -> Option<&Path> {
        match &self.item_path {
            Some(path) => Some(path),
            None => None,
        }
    }

    /// Returns the level of this message.
    #[must_use]
    pub const fn level(&self) -> MessageLevel {
        self.level
    }

    /// Returns the category of this message.
    #[must_use]
    pub const fn category(&self) -> MessageCategory {
        self.category
    }

    /// Returns the number of diagnostic occurrences represented by this message.
    #[must_use]
    pub const fn occurrence_count(&self) -> u64 {
        self.occurrence_count
    }

    /// Translates the message using the provided translation map and language.
    ///
    /// The occurrence count is separate metadata and is not included in the translated text.
    #[must_use]
    pub fn translated_message(
        &self,
        translation_map: &SharedStringTranslationMap,
        lang: &str,
    ) -> Option<ShareableString> {
        self.translate_data.translate(translation_map, lang)
    }

    /// Returns the translation message associated with this message.
    #[must_use]
    pub const fn translate_data(&self) -> &TranslateMessage {
        &self.translate_data
    }

    /// Returns the extra detail associated with this message, if available.
    #[must_use]
    pub const fn extra_detail(&self) -> Option<&ShareableString> {
        self.extra_detail.as_ref()
    }

    /// Determines if this message should be displayed based on the provided minimum level.
    #[must_use]
    pub const fn should_display(&self, min_level: MessageLevel) -> bool {
        matches!(
            (self.level, min_level),
            (
                MessageLevel::Debug | MessageLevel::Info | MessageLevel::Warning,
                MessageLevel::Debug
            ) | (
                MessageLevel::Info | MessageLevel::Warning,
                MessageLevel::Info
            ) | (MessageLevel::Warning, MessageLevel::Warning)
                | (
                    MessageLevel::Error,
                    MessageLevel::Debug
                        | MessageLevel::Info
                        | MessageLevel::Warning
                        | MessageLevel::Error
                )
        )
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &hrafnix_shareable_string::SharedStringStore) {
        if let Some(path) = &mut self.file_path {
            path.launder(store);
        }
        if let Some(path) = &mut self.object_path {
            path.launder(store);
        }
        if let Some(path) = &mut self.item_path {
            path.launder(store);
        }
        self.translate_data.launder(store);
        if let Some(detail) = &mut self.extra_detail {
            *detail = store.launder(&*detail);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_shareable_string::SharedStringStore;
    use std::collections::HashMap;

    #[test]
    fn all_constructors_default_to_one_occurrence() {
        let messages = [
            MessageBuilder::new(MessageLevel::Warning, MessageCategory::File, "message").build(),
            MessageBuilder::new(MessageLevel::Info, MessageCategory::File, "message").build(),
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "message").build(),
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "message")
                .with_param("key", "value")
                .build(),
        ];
        for message in messages {
            assert_eq!(message.occurrence_count(), 1);
        }
    }

    #[test]
    fn occurrence_count_is_explicit_metadata_and_part_of_equality() {
        let map = SharedStringTranslationMap::new();
        map.set_translation("message", "en", "Example '%{key}'");
        let mut message =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "message")
                .with_param("key", "value")
                .build();
        let original = message.clone();
        for count in [2, u64::MAX] {
            message.override_occurrence_count(count);
            assert_eq!(message.occurrence_count(), count);
            assert_ne!(message, original);
            assert_eq!(message.clone(), message);
            assert_eq!(message.translate_data(), original.translate_data());
            assert_eq!(
                message.translated_message(&map, "en"),
                original.translated_message(&map, "en")
            );
            assert_eq!(
                message.translated_message(&map, "en").unwrap().as_str(),
                "Example 'value'"
            );
        }
        message.override_occurrence_count(1);
        assert_eq!(message, original);
    }

    #[test]
    fn error_constructor_sets_both_paths_and_params() {
        let object = Path::from(("gain", "input"));
        let message = MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "test")
            .with_params(HashMap::from([("component".into(), "gain".into())]))
            .with_object_path(object.clone())
            .with_file_path(Some(Path::new("models/demo.hxm")))
            .build();
        assert_eq!(message.level(), MessageLevel::Error);
        assert_eq!(message.category(), MessageCategory::File);
        assert_eq!(message.translate_data().message_key(), "test");
        assert_eq!(
            message.translate_data().message_params()["component"],
            "gain"
        );
        assert_eq!(message.file_path(), Some(&Path::new("models/demo.hxm")));
        assert_eq!(message.object_path(), Some(&object));
        assert!(message.item_path().is_none());
    }

    #[test]
    fn file_path_can_be_bound_without_changing_the_diagnostic() {
        let file = Path::new("models/demo.hxm");
        let object = Path::new("gain");
        let item = Path::new("value");
        let builder = MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "test")
            .with_object_path(object.clone())
            .with_item_path(item.clone());
        let without_file = builder.clone().build();
        let message = builder.with_file_path(Some(file.clone())).build();
        assert_eq!(message.file_path(), Some(&file));
        assert_eq!(message.object_path(), Some(&object));
        assert_eq!(message.item_path(), Some(&item));

        assert_eq!(
            message.into_builder().with_file_path(None).build(),
            without_file
        );
    }

    #[test]
    fn laundering_interns_message_paths_parameters_and_detail_in_place() {
        let store = SharedStringStore::new();
        for text in [
            "message",
            "parameter",
            "value",
            "detail",
            "file",
            "object",
            "item",
            "segment",
        ] {
            store.get(text);
        }
        let mut message = MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Datastore,
            ShareableString::new("message"),
        )
        .with_params(HashMap::from([(
            ShareableString::new("parameter"),
            ShareableString::new("value"),
        )]))
        .with_extra_detail(Some(ShareableString::new("detail")))
        .with_file_path(Path::new("file").with_segment("segment"))
        .with_object_path(Path::new("object").with_segment("segment"))
        .with_item_path(Path::new("item").with_segment("segment"))
        .build();
        message.override_occurrence_count(37);
        let original = message.clone();
        message.launder(&store);
        assert_eq!(message, original);
        assert_eq!(message.occurrence_count(), 37);
        assert!(
            message
                .translate_data()
                .message_key()
                .ptr_eq(&store.get("message"))
        );
        for (key, value) in message.translate_data().message_params() {
            assert!(key.ptr_eq(&store.get("parameter")));
            assert!(value.ptr_eq(&store.get("value")));
        }
        assert!(message.extra_detail().unwrap().ptr_eq(&store.get("detail")));
        for path in [
            message.file_path().unwrap(),
            message.object_path().unwrap(),
            message.item_path().unwrap(),
        ] {
            assert!(path.object_key().ptr_eq(&store.get(path.object_key())));
            for segment in path.segments() {
                assert!(segment.ptr_eq(&store.get("segment")));
            }
        }
        assert!(
            !original
                .translate_data()
                .message_key()
                .ptr_eq(&store.get("message"))
        );
        message.launder(&store);
        assert_eq!(message, original);

        let mut empty =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "message").build();
        let original = empty.clone();
        empty.launder(&store);
        assert_eq!(empty, original);
    }
}
