use crate::message::{Message, MessageCategory, MessageLevel};
use crate::path::Path;
use hrafnix_shareable_string::ShareableString;
use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt;

/// Collects distinct diagnostics in first-seen order.
///
/// Diagnostics match when their severity, category, paths, translation key and
/// parameters, and extra detail are equal. Matching diagnostics are represented
/// by the first message with their occurrence counts summed, saturating at [`u64::MAX`].
/// An identity index avoids scanning previously collected diagnostics on each insertion.
#[derive(Default, Clone, PartialEq, Eq)]
pub struct MessageCollector {
    /// Diagnostic keys in first-seen order.
    ordered_keys: Vec<DiagnosticKey>,
    /// The collected diagnostics keyed by identity.
    messages: BTreeMap<DiagnosticKey, Message>,
}

/// The identity of a diagnostic, excluding its occurrence count.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct DiagnosticKey {
    /// Severity level.
    level: MessageLevel,
    /// Diagnostic category.
    category: MessageCategory,
    /// Path to the object.
    object_path: Option<Box<Path>>,
    /// Path to the item.
    item_path: Option<Box<Path>>,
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
            level: message.level(),
            category: message.category(),
            object_path: message.object_path().cloned().map(Box::new),
            item_path: message.item_path().cloned().map(Box::new),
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
    pub const fn new() -> Self {
        Self {
            ordered_keys: Vec::new(),
            messages: BTreeMap::new(),
        }
    }

    /// Appends a new diagnostic or adds its occurrences to an existing match.
    pub fn push(&mut self, message: Message) {
        match self.messages.entry(DiagnosticKey::from(&message)) {
            Entry::Occupied(mut entry) => {
                let first = entry.get_mut();
                first.override_occurrence_count(
                    first
                        .occurrence_count()
                        .saturating_add(message.occurrence_count()),
                );
            }
            Entry::Vacant(entry) => {
                self.ordered_keys.push(entry.key().clone());
                entry.insert(message);
            }
        }
    }

    /// Returns the number of distinct diagnostics.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.ordered_keys.len()
    }

    /// Returns whether there are no collected diagnostics.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ordered_keys.is_empty()
    }

    /// Returns the diagnostic at the given first-seen position, if present.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Message> {
        self.ordered_keys
            .get(index)
            .and_then(|key| self.messages.get(key))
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
            keys: self.ordered_keys.iter(),
            messages: &self.messages,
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
            keys: self.ordered_keys.into_iter(),
            messages: self.messages,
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
    /// The remaining ordered keys.
    keys: std::slice::Iter<'a, DiagnosticKey>,
    /// The diagnostics keyed by identity.
    messages: &'a BTreeMap<DiagnosticKey, Message>,
}

impl fmt::Debug for MessageIter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.clone()).finish()
    }
}

impl<'a> Iterator for MessageIter<'a> {
    type Item = &'a Message;

    fn next(&mut self) -> Option<Self::Item> {
        self.keys.next().and_then(|key| self.messages.get(key))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl DoubleEndedIterator for MessageIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.keys.next_back().and_then(|key| self.messages.get(key))
    }
}

impl ExactSizeIterator for MessageIter<'_> {}
impl std::iter::FusedIterator for MessageIter<'_> {}

/// Iterates over owned diagnostics in first-seen order.
#[derive(Debug)]
pub struct MessageIntoIter {
    /// The remaining ordered keys.
    keys: std::vec::IntoIter<DiagnosticKey>,
    /// The remaining diagnostics keyed by identity.
    messages: BTreeMap<DiagnosticKey, Message>,
}

impl Iterator for MessageIntoIter {
    type Item = Message;

    fn next(&mut self) -> Option<Self::Item> {
        self.keys.next().and_then(|key| self.messages.remove(&key))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl DoubleEndedIterator for MessageIntoIter {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.keys
            .next_back()
            .and_then(|key| self.messages.remove(&key))
    }
}

impl ExactSizeIterator for MessageIntoIter {}
impl std::iter::FusedIterator for MessageIntoIter {}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn collector_keeps_diagnostics_with_different_details_separate() {
        let base = Message::error_with_param(MessageCategory::File, "key", "name", "value");
        let different_level = Message::new(
            MessageLevel::Warning,
            base.category(),
            base.translate_data().clone(),
            None,
        );
        let different_category = Message::new(
            base.level(),
            MessageCategory::Component,
            base.translate_data().clone(),
            None,
        );
        let mut different_object = base.clone();
        different_object.override_object_path(Some(Path::new("object")));
        let mut different_item = base.clone();
        different_item.override_item_path(Some(Path::new("item")));
        let different_detail = Message::new(
            base.level(),
            base.category(),
            base.translate_data().clone(),
            Some("detail".into()),
        );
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
        assert!(messages.iter().eq(distinct.iter()));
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
        assert!(messages.iter().eq([&first]));
    }

    #[test]
    fn collector_distinguishes_paths_with_the_same_display_text() {
        let mut first = Message::error(MessageCategory::File, "key");
        first.override_item_path(Some(Path::new("a/b")));
        let mut second = first.clone();
        second.override_item_path(Some(Path::new("a").with_segment("b")));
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
                Message::error_with_param(
                    MessageCategory::File,
                    "unknown_endpoint",
                    "id",
                    id.to_string(),
                )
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
