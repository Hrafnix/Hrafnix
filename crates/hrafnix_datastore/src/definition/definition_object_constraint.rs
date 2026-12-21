use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::sync::Arc;

/// A single declarative boolean constraint evaluated against parameters and variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintDefinition {
    /// Boolean expression evaluated against parameters and variables.
    expression: ShareableString,
    /// Translation key (built-in definitions) or author-written text (documents) reported on failure.
    message: ShareableString,
}

impl ConstraintDefinition {
    /// Creates a new declarative constraint definition.
    #[must_use]
    pub fn new(
        expression: impl Into<ShareableString>,
        message: impl Into<ShareableString>,
    ) -> Self {
        Self {
            expression: expression.into(),
            message: message.into(),
        }
    }

    /// Returns the boolean expression string.
    #[must_use]
    pub const fn expression(&self) -> &ShareableString {
        &self.expression
    }

    /// Returns the translation key (built-ins) or author-written text (documents).
    #[must_use]
    pub const fn message(&self) -> &ShareableString {
        &self.message
    }

    /// Interns all strings in this constraint using `store`.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.expression = store.launder(&self.expression);
        self.message = store.launder(&self.message);
    }

    /// Feeds this constraint into a BLAKE3 hasher.
    fn update_hash(&self, hasher: &mut blake3::Hasher) {
        hasher.update(b"ConstraintDefinition");
        let expr_bytes = self.expression.as_str().as_bytes();
        hasher.update(
            &u64::try_from(expr_bytes.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        hasher.update(expr_bytes);
        let msg_bytes = self.message.as_str().as_bytes();
        hasher.update(
            &u64::try_from(msg_bytes.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        hasher.update(msg_bytes);
    }
}

/// Builder for creating a [`ConstraintObjectDefinition`].
#[derive(Debug, Clone, Default)]
pub struct ConstraintObjectDefinitionBuilder {
    /// Ordered constraints accumulated by this builder.
    items: Vec<ConstraintDefinition>,
}

impl ConstraintObjectDefinitionBuilder {
    /// Creates a new empty builder.
    #[must_use]
    pub const fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Appends all constraints from an existing [`ConstraintObjectDefinition`].
    #[must_use]
    pub fn inherit(mut self, definition: &ConstraintObjectDefinition) -> Self {
        self.items.extend(definition.items.iter().cloned());
        self
    }

    /// Appends a single constraint and returns the builder.
    #[must_use]
    pub fn with(mut self, constraint: ConstraintDefinition) -> Self {
        self.items.push(constraint);
        self
    }

    /// Appends a single constraint in place.
    pub fn push(&mut self, constraint: ConstraintDefinition) {
        self.items.push(constraint);
    }

    /// Builds the [`ConstraintObjectDefinition`].
    #[must_use]
    pub fn finish(self) -> ConstraintObjectDefinition {
        let mut definition = ConstraintObjectDefinition {
            items: Arc::from(self.items),
            hash: [0u8; 32],
        };
        definition.update_hash();
        definition
    }
}

/// Immutable, ordered, hashed collection of declarative constraints.
#[derive(Debug, Clone)]
pub struct ConstraintObjectDefinition {
    /// Ordered declarative constraints.
    items: Arc<[ConstraintDefinition]>,
    /// Pre-computed BLAKE3 hash of this definition.
    hash: [u8; 32],
}

impl Default for ConstraintObjectDefinition {
    fn default() -> Self {
        Self::builder().finish()
    }
}

impl PartialEq for ConstraintObjectDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.items == other.items
    }
}

impl Eq for ConstraintObjectDefinition {}

impl ConstraintObjectDefinition {
    /// Creates a new [`ConstraintObjectDefinitionBuilder`].
    #[must_use]
    pub const fn builder() -> ConstraintObjectDefinitionBuilder {
        ConstraintObjectDefinitionBuilder::new()
    }

    /// Returns the number of constraints.
    #[must_use]
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` if there are no constraints.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the ordered constraints as a slice.
    #[must_use]
    pub fn as_slice(&self) -> &[ConstraintDefinition] {
        &self.items
    }

    /// Returns an iterator over the constraints in declaration order.
    pub fn iter(&self) -> std::slice::Iter<'_, ConstraintDefinition> {
        self.items.iter()
    }

    /// Returns the pre-computed BLAKE3 hash of this definition.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    /// Interns all strings in this definition using `store`.
    pub fn launder(&mut self, store: &SharedStringStore) {
        let mut items = self.items.to_vec();
        for item in &mut items {
            item.launder(store);
        }
        self.items = Arc::from(items);
    }

    /// Recomputes the BLAKE3 hash from the ordered constraints.
    fn update_hash(&mut self) {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"ConstraintObjectDefinition");
        hasher.update(
            &u64::try_from(self.items.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        for item in self.items.iter() {
            item.update_hash(&mut hasher);
        }
        self.hash = *hasher.finalize().as_bytes();
    }
}

impl<'a> IntoIterator for &'a ConstraintObjectDefinition {
    type Item = &'a ConstraintDefinition;
    type IntoIter = std::slice::Iter<'a, ConstraintDefinition>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_preserves_order_and_hashes_deterministically() {
        let first = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("p_a <= p_b", "err_ab"))
            .with(ConstraintDefinition::new("abs(p_c) > 0.0", "err_c"))
            .finish();
        let second = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("p_a <= p_b", "err_ab"))
            .with(ConstraintDefinition::new("abs(p_c) > 0.0", "err_c"))
            .finish();
        let reordered = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("abs(p_c) > 0.0", "err_c"))
            .with(ConstraintDefinition::new("p_a <= p_b", "err_ab"))
            .finish();

        assert_eq!(first, second);
        assert_eq!(first.hash(), second.hash());
        assert_ne!(first, reordered);
        assert_ne!(first.hash(), reordered.hash());
    }

    #[test]
    fn launder_interns_strings_without_changing_hash() {
        let store = SharedStringStore::new();
        let mut definition = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("p_a <= p_b", "err_ab"))
            .finish();
        let hash_before = definition.hash();
        definition.launder(&store);
        assert_eq!(definition.hash(), hash_before);
        assert_eq!(definition.as_slice()[0].expression(), "p_a <= p_b");
        assert_eq!(definition.as_slice()[0].message(), "err_ab");
    }
}
