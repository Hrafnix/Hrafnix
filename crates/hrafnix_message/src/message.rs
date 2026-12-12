use crate::path::Path;
use hrafnix_shareable_string::{ShareableString, SharedStringTranslationMap, TranslateMessage};
use std::collections::HashMap;
use std::fmt;
use std::ops::Deref;

/// An enumeration representing the level of message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
        };
        f.write_str(s)
    }
}

/// A message with detailed information, including its path, level, category, and content.
///
/// Messages represent one occurrence by default. A [`MessageCollector`] combines
/// occurrences of matching diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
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
    /// Creates an error message without parameters.
    #[must_use]
    pub fn error(category: MessageCategory, message_key: impl Into<ShareableString>) -> Self {
        Self::new_with_params(
            MessageLevel::Error,
            category,
            message_key.into(),
            HashMap::new(),
            None,
        )
    }

    /// Creates an error message with one named parameter.
    #[must_use]
    pub fn error_with_param(
        category: MessageCategory,
        message_key: impl Into<ShareableString>,
        parameter: impl Into<ShareableString>,
        value: impl Into<ShareableString>,
    ) -> Self {
        Self::new_with_params(
            MessageLevel::Error,
            category,
            message_key.into(),
            HashMap::from([(parameter.into(), value.into())]),
            None,
        )
    }

    /// Creates a new `Message` with the specified details.
    #[must_use]
    pub fn new(
        level: MessageLevel,
        category: MessageCategory,
        translate_data: TranslateMessage,
        extra_detail: Option<ShareableString>,
    ) -> Self {
        Self {
            object_path: None,
            item_path: None,
            level,
            category,
            occurrence_count: 1,
            translate_data: Box::new(translate_data),
            extra_detail,
        }
    }

    /// Creates a new `Message` with the specified details, using a message key and parameters.
    #[must_use]
    pub fn new_with_params(
        level: MessageLevel,
        category: MessageCategory,
        message_key: ShareableString,
        message_params: HashMap<ShareableString, ShareableString>,
        extra_detail: Option<ShareableString>,
    ) -> Self {
        let translate_data = TranslateMessage::new(message_key, message_params);
        Self::new(level, category, translate_data, extra_detail)
    }

    /// Overrides the number of diagnostic occurrences represented by this message.
    ///
    /// Does not merge messages or change their translation data.
    pub const fn override_occurrence_count(&mut self, occurrence_count: u64) {
        self.occurrence_count = occurrence_count;
    }

    /// Overrides the object path of the message with a new path.
    pub fn override_object_path(&mut self, new_object_path: Option<Path>) {
        self.object_path = new_object_path.map(Box::new);
    }

    /// Overrides the item path of the message with a new path.
    pub fn override_item_path(&mut self, new_item_path: Option<Path>) {
        self.item_path = new_item_path.map(Box::new);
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

    /// Compares diagnostic identity without comparing occurrence counts.
    fn matches_diagnostic(&self, other: &Self) -> bool {
        let Self {
            object_path,
            item_path,
            level,
            category,
            occurrence_count: _,
            translate_data,
            extra_detail,
        } = self;
        *level == other.level
            && *category == other.category
            && *object_path == other.object_path
            && *item_path == other.item_path
            && *translate_data == other.translate_data
            && *extra_detail == other.extra_detail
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

/// Collects distinct diagnostics in first-seen order.
///
/// Diagnostics match when their severity, category, paths, translation key and
/// parameters, and extra detail are equal. Matching diagnostics are represented
/// by the first message with their occurrence counts summed, saturating at [`u64::MAX`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MessageCollector {
    /// The collected diagnostics.
    messages: Vec<Message>,
}

impl MessageCollector {
    /// Creates an empty collector.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            messages: Vec::new(),
        }
    }

    /// Appends a new diagnostic or adds its occurrences to an existing match.
    pub fn push(&mut self, message: Message) {
        if let Some(first) = self
            .messages
            .iter_mut()
            .find(|first| first.matches_diagnostic(&message))
        {
            first.occurrence_count = first
                .occurrence_count
                .saturating_add(message.occurrence_count);
        } else {
            self.messages.push(message);
        }
    }

    /// Returns all collected diagnostics as a slice.
    #[must_use]
    pub const fn as_slice(&self) -> &[Message] {
        self.messages.as_slice()
    }
}

impl Deref for MessageCollector {
    type Target = [Message];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl From<Message> for MessageCollector {
    fn from(message: Message) -> Self {
        Self {
            messages: vec![message],
        }
    }
}

impl Extend<Message> for MessageCollector {
    fn extend<T: IntoIterator<Item = Message>>(&mut self, iter: T) {
        for message in iter {
            self.push(message);
        }
    }
}

impl FromIterator<Message> for MessageCollector {
    fn from_iter<T: IntoIterator<Item = Message>>(iter: T) -> Self {
        let mut messages = Self::new();
        messages.extend(iter);
        messages
    }
}

impl IntoIterator for MessageCollector {
    type Item = Message;
    type IntoIter = std::vec::IntoIter<Message>;

    fn into_iter(self) -> Self::IntoIter {
        self.messages.into_iter()
    }
}

impl<'a> IntoIterator for &'a MessageCollector {
    type Item = &'a Message;
    type IntoIter = std::slice::Iter<'a, Message>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_shareable_string::SharedStringStore;

    #[test]
    fn collector_merges_occurrences_in_first_seen_order() {
        let first = Message::error(MessageCategory::File, "first");
        let mut summary = Message::error(MessageCategory::File, "summary");
        summary.override_occurrence_count(37);

        let mut messages = MessageCollector::new();
        assert!(messages.is_empty());
        messages.push(summary.clone());
        messages.push(first.clone());
        messages.extend(MessageCollector::from(summary.clone()));
        messages.push(summary.clone());

        let mut combined = summary.clone();
        combined.override_occurrence_count(111);
        let mut borrowed = (&messages).into_iter();
        assert_eq!(borrowed.next(), Some(&combined));
        assert_eq!(borrowed.next(), Some(&first));
        assert_eq!(borrowed.next(), None);
        assert_eq!(
            messages,
            [summary.clone(), first.clone(), summary.clone(), summary]
                .into_iter()
                .collect::<MessageCollector>()
        );
        assert_eq!(messages.into_iter().collect::<Vec<_>>(), [combined, first]);
    }

    #[test]
    fn collector_keeps_diagnostics_with_different_details_separate() {
        let base = Message::error_with_param(MessageCategory::File, "key", "name", "value");
        let mut different_level = base.clone();
        different_level.level = MessageLevel::Warning;
        let mut different_category = base.clone();
        different_category.category = MessageCategory::Component;
        let mut different_object = base.clone();
        different_object.override_object_path(Some(Path::new("object")));
        let mut different_item = base.clone();
        different_item.override_item_path(Some(Path::new("item")));
        let mut different_detail = base.clone();
        different_detail.extra_detail = Some("detail".into());
        let different_key =
            Message::error_with_param(MessageCategory::File, "other_key", "name", "value");
        let different_param =
            Message::error_with_param(MessageCategory::File, "key", "name", "other_value");

        let distinct = [
            base,
            different_level,
            different_category,
            different_object,
            different_item,
            different_detail,
            different_key,
            different_param,
        ];
        let messages: MessageCollector = distinct.iter().cloned().collect();
        assert_eq!(messages.as_slice(), &distinct);
    }

    #[test]
    fn collector_merges_equal_parameters_and_saturates_occurrence_counts() {
        let mut first = Message::new_with_params(
            MessageLevel::Error,
            MessageCategory::File,
            "key".into(),
            [("a".into(), "1".into()), ("b".into(), "2".into())].into(),
            None,
        );
        first.override_occurrence_count(u64::MAX);
        let duplicate = Message::new_with_params(
            MessageLevel::Error,
            MessageCategory::File,
            "key".into(),
            [("b".into(), "2".into()), ("a".into(), "1".into())].into(),
            None,
        );
        let messages: MessageCollector = [first.clone(), duplicate].into_iter().collect();
        assert_eq!(messages.as_slice(), &[first]);
    }

    #[test]
    fn all_constructors_default_to_one_occurrence() {
        let messages = [
            Message::new(
                MessageLevel::Warning,
                MessageCategory::File,
                TranslateMessage::new("message".into(), HashMap::new()),
                None,
            ),
            Message::new_with_params(
                MessageLevel::Info,
                MessageCategory::File,
                "message".into(),
                HashMap::new(),
                None,
            ),
            Message::error(MessageCategory::File, "message"),
            Message::error_with_param(MessageCategory::File, "message", "key", "value"),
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
            Message::error_with_param(MessageCategory::File, "message", "key", "value");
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
    fn laundering_interns_message_paths_parameters_and_detail_in_place() {
        let store = SharedStringStore::new();
        for text in [
            "message",
            "parameter",
            "value",
            "detail",
            "object",
            "item",
            "segment",
        ] {
            store.get(text);
        }
        let mut message = Message::new_with_params(
            MessageLevel::Error,
            MessageCategory::Datastore,
            ShareableString::new("message"),
            HashMap::from([(
                ShareableString::new("parameter"),
                ShareableString::new("value"),
            )]),
            Some(ShareableString::new("detail")),
        );
        message.override_occurrence_count(37);
        message.override_object_path(Some(Path::new("object").with_segment("segment")));
        message.override_item_path(Some(Path::new("item").with_segment("segment")));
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
        for path in [message.object_path().unwrap(), message.item_path().unwrap()] {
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

        let mut empty = Message::error(MessageCategory::File, "message");
        let original = empty.clone();
        empty.launder(&store);
        assert_eq!(empty, original);
    }
}
