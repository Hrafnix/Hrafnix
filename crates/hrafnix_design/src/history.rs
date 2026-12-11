use hrafnix_message::message::Message;
use parking_lot::RwLock;
use std::collections::VecDeque;

/// Maximum number of undoable edits retained by each open document.
pub const HISTORY_LIMIT: usize = 100;

/// Coherent revision, persistence, and history status for frontend polling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentStatus {
    /// Monotonic revision shared by cloned handles.
    revision: u64,
    /// Whether current state differs from the last successful save.
    dirty: bool,
    /// Available undo steps.
    undo_count: usize,
    /// Available redo steps.
    redo_count: usize,
}

impl DocumentStatus {
    /// Changes on edits, undo/redo, and successful saves that clear dirty state.
    #[must_use]
    pub const fn revision(self) -> u64 {
        self.revision
    }

    /// Returns whether the current editing state is not the last successfully saved state.
    #[must_use]
    pub const fn is_dirty(self) -> bool {
        self.dirty
    }

    /// Returns the number of retained undo steps, at most [`HISTORY_LIMIT`].
    #[must_use]
    pub const fn undo_count(self) -> usize {
        self.undo_count
    }

    /// Returns the number of retained redo steps.
    #[must_use]
    pub const fn redo_count(self) -> usize {
        self.redo_count
    }
}

/// Identity of a history state within one open document and its clones.
///
/// Unlike the current revision, this identity stays the same when revisiting a
/// state with undo or redo. Do not reuse IDs across opens, copies, or forks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HistoryStateId(u64);

impl HistoryStateId {
    /// Returns the revision at which the state was first created.
    #[must_use]
    pub const fn creation_revision(self) -> u64 {
        self.0
    }
}

/// One reachable undo or redo destination and the action that leads to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryEntry {
    /// State after taking this step.
    target: HistoryStateId,
    /// Display key of the action being undone or redone.
    label_key: &'static str,
}

impl HistoryEntry {
    /// Returns the state reached by taking this step.
    #[must_use]
    pub const fn target(self) -> HistoryStateId {
        self.target
    }

    /// Returns the action's display key for the project's translation map.
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        self.label_key
    }
}

/// Coherent view of the current status and both reachable history stacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentHistory {
    /// Status at the time the stacks were sampled.
    status: DocumentStatus,
    /// State shared by both stacks' starting points.
    current: HistoryStateId,
    /// Undo destinations in execution order.
    undo: Vec<HistoryEntry>,
    /// Redo destinations in execution order.
    redo: Vec<HistoryEntry>,
}

impl DocumentHistory {
    /// Returns the status sampled with these stacks.
    #[must_use]
    pub const fn status(&self) -> DocumentStatus {
        self.status
    }

    /// Returns the identity of the current editing state.
    #[must_use]
    pub const fn current(&self) -> HistoryStateId {
        self.current
    }

    /// Returns undo steps in execution order, nearest state first.
    #[must_use]
    pub fn undo(&self) -> &[HistoryEntry] {
        &self.undo
    }

    /// Returns redo steps in execution order, nearest state first.
    #[must_use]
    pub fn redo(&self) -> &[HistoryEntry] {
        &self.redo
    }
}

/// One reversible edit and the identity of the state it restores.
#[derive(Debug)]
struct Entry<C> {
    /// Value to swap into the document.
    change: C,
    /// Identity of the state before this change.
    state: u64,
}

/// A bounded swap-based history; its mutex also serializes mutations and persistence.
#[derive(Debug)]
pub(crate) struct History<C> {
    /// Frontend-visible monotonic change counter.
    revision: u64,
    /// Identity of the current editing state.
    state: u64,
    /// Identity of the last successfully saved state, or none for an unsaved copy.
    saved: Option<u64>,
    /// Most recent undoable edits.
    undo: VecDeque<Entry<C>>,
    /// Edits undone since the last new mutation.
    redo: Vec<Entry<C>>,
}

impl<C> History<C> {
    /// Starts with a clean, persisted document.
    pub(crate) const fn new() -> Self {
        Self {
            revision: 0,
            state: 0,
            saved: Some(0),
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    /// Starts an unsaved document with fresh revisions and empty history.
    pub(crate) const fn unsaved() -> Self {
        Self {
            revision: 0,
            state: 0,
            saved: None,
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    /// Starts an unsaved document using the main editing API's constructor.
    pub(crate) const fn new_unsaved() -> Self {
        Self::unsaved()
    }

    /// Distinguishes first-save exclusive creation from replacing a bound document.
    pub(crate) const fn has_saved_state(&self) -> bool {
        self.saved.is_some()
    }

    /// Returns a coherent view while holding the document mutation lock.
    pub(crate) fn status(&self) -> DocumentStatus {
        DocumentStatus {
            revision: self.revision,
            dirty: self.saved != Some(self.state),
            undo_count: self.undo.len(),
            redo_count: self.redo.len(),
        }
    }

    /// Lists reachable states without copying or exposing their edit payloads.
    pub(crate) fn snapshot(&self, label_key: impl Fn(&C) -> &'static str) -> DocumentHistory {
        let entry = |entry: &Entry<C>| HistoryEntry {
            target: HistoryStateId(entry.state),
            label_key: label_key(&entry.change),
        };
        DocumentHistory {
            status: self.status(),
            current: HistoryStateId(self.state),
            undo: self.undo.iter().rev().map(&entry).collect(),
            redo: self.redo.iter().rev().map(entry).collect(),
        }
    }

    /// Advances the counter; exhausting it would require centuries of edits per nanosecond.
    #[expect(
        clippy::expect_used,
        reason = "Exhaustion is an unrecoverable document invariant failure."
    )]
    const fn advance(&mut self) {
        self.revision = self
            .revision
            .checked_add(1)
            .expect("document revision exhausted");
    }

    /// Records a changed value; no-op and failed edits must not call this method.
    pub(crate) fn record(&mut self, change: C) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(Entry {
            change,
            state: self.state,
        });
        self.redo.clear();
        self.advance();
        self.state = self.revision;
    }

    /// Applies a one-field edit and records its previous value only when changed.
    pub(crate) fn edit<T: Clone + PartialEq, R>(
        &mut self,
        field: &RwLock<T>,
        update: impl FnOnce(&mut T) -> R,
        change: impl FnOnce(T) -> C,
    ) -> R {
        let mut value = field.write();
        let before = value.clone();
        let result = update(&mut value);
        if *value != before {
            self.record(change(before));
        }
        result
    }

    /// Applies a fallible edit, rolling back failures without changing history or revision.
    pub(crate) fn try_edit<T: Clone + PartialEq, R>(
        &mut self,
        field: &RwLock<T>,
        update: impl FnOnce(&mut T) -> Result<R, Message>,
        change: impl FnOnce(T) -> C,
    ) -> Result<R, Message> {
        let mut value = field.write();
        let before = value.clone();
        match update(&mut value) {
            Ok(result) => {
                if *value != before {
                    self.record(change(before));
                }
                Ok(result)
            }
            Err(error) => {
                *value = before;
                Err(error)
            }
        }
    }

    /// Reverses one edit. Empty history is an expected no-op.
    pub(crate) fn undo(&mut self, swap: impl FnOnce(C) -> C) -> bool {
        if !self.undo_step(swap) {
            return false;
        }
        self.advance();
        true
    }

    /// Moves one undo entry without publishing a revision.
    fn undo_step(&mut self, swap: impl FnOnce(C) -> C) -> bool {
        let Some(entry) = self.undo.pop_back() else {
            return false;
        };
        let inverse = swap(entry.change);
        self.redo.push(Entry {
            change: inverse,
            state: self.state,
        });
        self.state = entry.state;
        true
    }

    /// Reapplies one undone edit. Empty history is an expected no-op.
    pub(crate) fn redo(&mut self, swap: impl FnOnce(C) -> C) -> bool {
        if !self.redo_step(swap) {
            return false;
        }
        self.advance();
        true
    }

    /// Moves one redo entry without publishing a revision.
    fn redo_step(&mut self, swap: impl FnOnce(C) -> C) -> bool {
        let Some(entry) = self.redo.pop() else {
            return false;
        };
        let inverse = swap(entry.change);
        self.undo.push_back(Entry {
            change: inverse,
            state: self.state,
        });
        self.state = entry.state;
        true
    }

    /// Validates reachability before applying any swaps; publishes one new revision.
    pub(crate) fn navigate(
        &mut self,
        target: HistoryStateId,
        undo: bool,
        mut swap: impl FnMut(C) -> C,
    ) -> Option<bool> {
        if self.state == target.0 {
            return Some(false);
        }
        let depth = if undo {
            self.undo
                .iter()
                .rev()
                .position(|entry| entry.state == target.0)
        } else {
            self.redo
                .iter()
                .rev()
                .position(|entry| entry.state == target.0)
        }?;
        for _ in 0..=depth {
            if undo {
                self.undo_step(&mut swap);
            } else {
                self.redo_step(&mut swap);
            }
        }
        self.advance();
        Some(true)
    }

    /// Marks exactly the serialized state as saved; failures leave this untouched.
    pub(crate) const fn mark_saved(&mut self) {
        if !matches!(self.saved, Some(saved) if saved == self.state) {
            self.saved = Some(self.state);
            self.advance();
        }
    }
}

/// Swaps an owned constant snapshot without running another edit command.
pub(crate) fn swap<T>(field: &RwLock<T>, value: T) -> T {
    std::mem::replace(&mut *field.write(), value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_message::message::MessageCategory;

    #[test]
    fn unsaved_documents_stay_dirty_until_their_first_successful_save() {
        let field = RwLock::new(0);
        let mut history = History::unsaved();
        assert_eq!(history.status().revision(), 0);
        assert_eq!(history.status().undo_count(), 0);
        assert_eq!(history.status().redo_count(), 0);
        assert!(history.status().is_dirty());
        assert!(!history.has_saved_state());
        assert!(!history.undo(|value| swap(&field, value)));
        assert!(!history.redo(|value| swap(&field, value)));
        history.edit(&field, |value| *value = 1, |before| before);
        assert!(history.undo(|value| swap(&field, value)));
        assert_eq!(*field.read(), 0);
        assert!(history.status().is_dirty());
        history.mark_saved();
        assert!(history.has_saved_state());
        assert!(!history.status().is_dirty());
        assert_eq!(history.status().revision(), 3);
        assert!(history.redo(|value| swap(&field, value)));
        assert!(history.status().is_dirty());
        assert!(history.undo(|value| swap(&field, value)));
        assert!(!history.status().is_dirty());
    }

    #[test]
    fn noops_and_failed_edits_keep_revision_and_redo_history() {
        let field = RwLock::new(0);
        let mut history = History::new();
        history.edit(&field, |value| *value = 1, |before| before);
        assert!(history.undo(|value| swap(&field, value)));
        let before = history.status();
        history.edit(&field, |value| *value = 0, |before| before);
        let result: Result<(), Message> = history.try_edit(
            &field,
            |value| {
                *value = 99;
                Err(Message::error(
                    MessageCategory::Component,
                    "files_connection_duplicate",
                ))
            },
            |before| before,
        );
        assert!(result.is_err());
        assert_eq!(*field.read(), 0);
        assert_eq!(history.status(), before);
        assert!(history.redo(|value| swap(&field, value)));
        assert_eq!(*field.read(), 1);
        assert_eq!(history.status().revision(), 3);
    }

    #[test]
    fn saved_state_identity_survives_undo_redo_and_branching() {
        let field = RwLock::new(0);
        let mut history = History::new();
        assert!(!history.status().is_dirty());
        assert!(!history.undo(|value| swap(&field, value)));
        assert!(!history.redo(|value| swap(&field, value)));
        assert_eq!(history.status().revision(), 0);
        history.edit(&field, |value| *value = 1, |before| before);
        history.mark_saved();
        assert_eq!(history.status().revision(), 2);
        assert!(!history.status().is_dirty());
        assert!(history.undo(|value| swap(&field, value)));
        assert!(history.status().is_dirty());
        assert!(history.redo(|value| swap(&field, value)));
        assert!(!history.status().is_dirty());
        assert!(history.undo(|value| swap(&field, value)));
        history.edit(&field, |value| *value = 2, |before| before);
        assert!(history.status().is_dirty());
        assert_eq!(history.status().redo_count(), 0);
        assert!(!history.redo(|value| swap(&field, value)));
    }

    #[test]
    fn history_retains_exactly_the_latest_hundred_effective_edits() {
        let field = RwLock::new(0);
        let mut history = History::new();
        for value in 1..=101 {
            history.edit(&field, |current| *current = value, |before| before);
        }
        assert_eq!(history.status().undo_count(), HISTORY_LIMIT);
        assert_eq!(history.status().revision(), 101);
        for _ in 0..HISTORY_LIMIT {
            assert!(history.undo(|value| swap(&field, value)));
        }
        assert_eq!(*field.read(), 1);
        assert!(!history.undo(|value| swap(&field, value)));
        assert_eq!(history.status().redo_count(), HISTORY_LIMIT);
        for _ in 0..HISTORY_LIMIT {
            assert!(history.redo(|value| swap(&field, value)));
        }
        assert_eq!(*field.read(), 101);
        assert!(!history.redo(|value| swap(&field, value)));
        assert_eq!(history.status().undo_count(), HISTORY_LIMIT);
        assert_eq!(history.status().revision(), 301);
    }
}
