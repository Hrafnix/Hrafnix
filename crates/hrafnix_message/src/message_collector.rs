use crate::message::{Message, MessageCategory, MessageLevel};
use crate::path::Path;
use hrafnix_shareable_string::ShareableString;
use std::collections::{HashMap, hash_map::Entry};
use std::fmt;

/// Collects distinct diagnostics in first-seen order.
///
/// Diagnostics match when their severity, category, file and local paths, translation key and
/// parameters, and extra detail are equal. Matching diagnostics are represented
/// by the first message with their occurrence counts summed, saturating at [`u64::MAX`].
/// An identity index avoids scanning previously collected diagnostics on each insertion.
#[derive(Default, Clone, PartialEq, Eq)]
pub struct MessageCollector {
    /// The collected diagnostics in first-seen order.
    messages: Vec<Message>,
    /// Positions by diagnostic identity.
    positions: HashMap<DiagnosticKey, usize>,
}

/// The identity of a diagnostic, excluding its occurrence count.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DiagnosticKey {
    /// Source file.
    file_path: Option<Box<Path>>,
    /// Path to the object.
    object_path: Option<Box<Path>>,
    /// Path to the item.
    item_path: Option<Box<Path>>,
    /// Severity level.
    level: MessageLevel,
    /// Diagnostic category.
    category: MessageCategory,
    /// Translation lookup key.
    message_key: ShareableString,
    /// Translation parameters in name order.
    message_params: Vec<(ShareableString, ShareableString)>,
    /// Additional diagnostic detail.
    extra_detail: Option<ShareableString>,
}

impl From<&Message> for DiagnosticKey {
    fn from(message: &Message) -> Self {
        let translate_data = message.translate_data();
        let mut message_params: Vec<_> = translate_data
            .message_params()
            .iter()
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        message_params.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
        Self {
            file_path: message.file_path().cloned().map(Box::new),
            object_path: message.object_path().cloned().map(Box::new),
            item_path: message.item_path().cloned().map(Box::new),
            level: message.level(),
            category: message.category(),
            message_key: translate_data.message_key().clone(),
            message_params,
            extra_detail: message.extra_detail().cloned(),
        }
    }
}

impl fmt::Debug for MessageCollector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MessageCollector")
            .field("messages", &self.iter())
            .finish()
    }
}

impl MessageCollector {
    /// Creates an empty collector.
    #[must_use]
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            positions: HashMap::new(),
        }
    }

    /// Appends a new diagnostic or adds its occurrences to an existing match.
    pub fn push(&mut self, message: Message) {
        let key = DiagnosticKey::from(&message);
        match self.positions.entry(key) {
            Entry::Occupied(entry) => {
                let first = self.messages.get_mut(*entry.get());
                debug_assert!(
                    first.is_some(),
                    "diagnostic position must refer to a message"
                );
                if let Some(first) = first {
                    first.override_occurrence_count(
                        first
                            .occurrence_count()
                            .saturating_add(message.occurrence_count()),
                    );
                }
            }
            Entry::Vacant(entry) => {
                let position = self.messages.len();
                self.messages.push(message);
                entry.insert(position);
            }
        }
    }

    /// Adds diagnostics after prefixing their object paths, before deduplication.
    pub fn extend_with_object_path_prefix(
        &mut self,
        prefix: &Path,
        messages: impl IntoIterator<Item = Message>,
    ) {
        self.extend(messages.into_iter().map(|message| {
            let mut scoped = prefix.clone();
            if let Some(path) = message.object_path() {
                scoped = scoped.with_segment(path.object_key().clone());
                for segment in path.segments() {
                    scoped = scoped.with_segment(segment.clone());
                }
            }
            message.into_builder().with_object_path(scoped).build()
        }));
    }

    /// Adds diagnostics, attributing those without a file path to `file_path`.
    ///
    /// Diagnostics whose emitter already knew the file keep their existing path.
    pub fn extend_with_file_path(
        &mut self,
        file_path: &Path,
        messages: impl IntoIterator<Item = Message>,
    ) {
        self.extend(messages.into_iter().map(|message| {
            if message.file_path().is_some() {
                return message;
            }
            message
                .into_builder()
                .with_file_path(Some(file_path.clone()))
                .build()
        }));
    }

    /// Attributes diagnostics without a file path to `file_path`, preserving existing file paths
    /// and all object and item paths.
    #[must_use]
    pub fn with_file_path(self, file_path: &Path) -> Self {
        let mut scoped = Self::new();
        scoped.extend_with_file_path(file_path, self);
        scoped
    }

    /// Returns the number of distinct diagnostics.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.messages.len()
    }

    /// Returns whether there are no collected diagnostics.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    /// Returns whether any collected diagnostic is an error.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.iter()
            .any(|message| message.level() == MessageLevel::Error)
    }

    /// Returns the diagnostic at the given first-seen position, if present.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Message> {
        self.messages.get(index)
    }

    /// Returns the first collected diagnostic, if present.
    #[must_use]
    pub fn first(&self) -> Option<&Message> {
        self.get(0)
    }

    /// Iterates over distinct diagnostics in first-seen order.
    #[must_use]
    pub fn iter(&self) -> MessageIter<'_> {
        MessageIter {
            messages: self.messages.iter(),
        }
    }
}

impl From<Message> for MessageCollector {
    fn from(message: Message) -> Self {
        let mut collector = Self::new();
        collector.push(message);
        collector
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
    type IntoIter = MessageIntoIter;

    fn into_iter(self) -> Self::IntoIter {
        MessageIntoIter {
            messages: self.messages.into_iter(),
        }
    }
}

impl<'a> IntoIterator for &'a MessageCollector {
    type Item = &'a Message;
    type IntoIter = MessageIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Iterates over borrowed diagnostics in first-seen order.
#[derive(Clone)]
pub struct MessageIter<'a> {
    /// The remaining diagnostics.
    messages: std::slice::Iter<'a, Message>,
}

impl fmt::Debug for MessageIter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

impl<'a> Iterator for MessageIter<'a> {
    type Item = &'a Message;

    fn next(&mut self) -> Option<Self::Item> {
        self.messages.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.messages.size_hint()
    }
}

impl DoubleEndedIterator for MessageIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.messages.next_back()
    }
}

impl ExactSizeIterator for MessageIter<'_> {}
impl std::iter::FusedIterator for MessageIter<'_> {}

/// Iterates over owned diagnostics in first-seen order.
#[derive(Debug)]
pub struct MessageIntoIter {
    /// The remaining diagnostics.
    messages: std::vec::IntoIter<Message>,
}

impl Iterator for MessageIntoIter {
    type Item = Message;

    fn next(&mut self) -> Option<Self::Item> {
        self.messages.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.messages.size_hint()
    }
}

impl DoubleEndedIterator for MessageIntoIter {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.messages.next_back()
    }
}

impl ExactSizeIterator for MessageIntoIter {}
impl std::iter::FusedIterator for MessageIntoIter {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::MessageBuilder;

    #[test]
    fn prefixing_preserves_object_segments_and_other_paths() {
        let file = Path::new("models/demo.hxm");
        let item = Path::from(("parameter", "value"));
        let message = MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "test")
            .with_object_path(Path::from(("instance", "port")))
            .with_item_path(item.clone())
            .with_file_path(Some(file.clone()))
            .build();
        let mut collector = MessageCollector::new();
        collector.extend_with_object_path_prefix(&Path::new("parent"), [message]);

        let message = collector.first().unwrap();
        assert_eq!(
            message.object_path(),
            Some(&Path::from(("parent", "instance", "port")))
        );
        assert_eq!(message.file_path(), Some(&file));
        assert_eq!(message.item_path(), Some(&item));
    }

    #[test]
    fn file_path_fills_only_missing_paths_and_keeps_files_distinct() {
        let known = Path::new("components/known.hxc");
        let outer = Path::new("models/outer.hxm");
        let unknown =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "test").build();
        let attributed = unknown
            .clone()
            .into_builder()
            .with_file_path(Some(known.clone()))
            .build();

        let mut collector = MessageCollector::new();
        collector.extend_with_file_path(&outer, [unknown, attributed]);

        assert_eq!(collector.len(), 2);
        assert_eq!(collector.first().unwrap().file_path(), Some(&outer));
        assert_eq!(collector.get(1).unwrap().file_path(), Some(&known));
    }

    #[test]
    fn collector_merges_occurrences_in_first_seen_order() {
        let first =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "first").build();
        let mut summary =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "summary").build();
        summary.override_occurrence_count(37);

        let mut messages = MessageCollector::new();
        assert!(messages.is_empty());
        messages.push(summary.clone());
        messages.push(first.clone());
        messages.extend(MessageCollector::from(summary.clone()));
        messages.push(summary.clone());

        let mut combined = summary.clone();
        combined.override_occurrence_count(111);
        assert_eq!(messages.first(), Some(&combined));
        assert_eq!(messages.get(1), Some(&first));
        assert_eq!(messages.get(2), None);
        let mut borrowed = (&messages).into_iter();
        assert_eq!(borrowed.len(), 2);
        assert_eq!(borrowed.next(), Some(&combined));
        assert_eq!(borrowed.next_back(), Some(&first));
        assert_eq!(borrowed.next(), None);
        assert_eq!(
            messages,
            [summary.clone(), first.clone(), summary.clone(), summary]
                .into_iter()
                .collect::<MessageCollector>()
        );
        let mut owned = messages.into_iter();
        assert_eq!(owned.len(), 2);
        assert_eq!(owned.next_back(), Some(first));
        assert_eq!(owned.next(), Some(combined));
        assert_eq!(owned.next_back(), None);
    }

    #[test]
    fn has_errors_ignores_lower_levels() {
        let mut messages: MessageCollector = [
            MessageLevel::Debug,
            MessageLevel::Info,
            MessageLevel::Warning,
        ]
        .into_iter()
        .map(|level| MessageBuilder::new(level, MessageCategory::File, "key").build())
        .collect();
        assert!(!messages.has_errors());

        messages
            .push(MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "key").build());
        assert!(messages.has_errors());
    }

    #[test]
    fn collector_keeps_diagnostics_with_different_details_separate() {
        let base = MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "key")
            .with_param("name", "value")
            .build();
        let different_level = base
            .clone()
            .into_builder()
            .with_level(MessageLevel::Warning)
            .build();
        let different_category = base
            .clone()
            .into_builder()
            .with_category(MessageCategory::Component)
            .build();
        let different_object = base
            .clone()
            .into_builder()
            .with_object_path(Path::new("object"))
            .build();
        let different_item = base
            .clone()
            .into_builder()
            .with_item_path(Path::new("item"))
            .build();
        let different_detail = base
            .clone()
            .into_builder()
            .with_extra_detail(ShareableString::from("detail"))
            .build();
        let different_key =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "other_key")
                .with_param("name", "value")
                .build();
        let different_param =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "key")
                .with_param("name", "other_value")
                .build();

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
        assert!(messages.iter().eq(distinct.iter()));
    }

    #[test]
    fn collector_merges_equal_parameters_and_saturates_occurrence_counts() {
        let mut first = MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "key")
            .with_params([("a".into(), "1".into()), ("b".into(), "2".into())].into())
            .build();
        first.override_occurrence_count(u64::MAX);
        let duplicate = MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "key")
            .with_params([("b".into(), "2".into()), ("a".into(), "1".into())].into())
            .build();
        let messages: MessageCollector = [first.clone(), duplicate].into_iter().collect();
        assert!(messages.iter().eq([&first]));
    }

    #[test]
    fn collector_distinguishes_paths_with_the_same_display_text() {
        let mut first =
            MessageBuilder::new(MessageLevel::Error, MessageCategory::File, "key").build();
        first = first
            .into_builder()
            .with_item_path(Path::new("a/b"))
            .build();
        let mut second = first.clone();
        second = second
            .into_builder()
            .with_item_path(Path::new("a").with_segment("b"))
            .build();
        let messages: MessageCollector = [first.clone(), second.clone(), second.clone()]
            .into_iter()
            .collect();
        second.override_occurrence_count(2);
        assert!(messages.iter().eq([&first, &second]));
    }

    #[test]
    fn collector_preserves_order_and_merges_after_index_growth() {
        let distinct: Vec<_> = (0..10_000)
            .map(|id| {
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "unknown_endpoint",
                )
                .with_param("id", id.to_string())
                .build()
            })
            .collect();
        let messages: MessageCollector = distinct.iter().cloned().collect();
        assert!(messages.iter().eq(distinct.iter()));

        let mut cloned = messages.clone();
        cloned.extend(distinct.into_iter().rev());
        assert_eq!(cloned.len(), messages.len());
        for (aggregated, original) in cloned.iter().zip(messages.iter()) {
            let mut expected = original.clone();
            expected.override_occurrence_count(2);
            assert_eq!(aggregated, &expected);
        }
    }
}
