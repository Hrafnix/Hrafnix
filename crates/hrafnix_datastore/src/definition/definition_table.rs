use crate::definition::{NumberDefinition, TableColumnRequirement};
use crate::traits::TreePrint;
use hrafnix_keys::store_key::StoreKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Definition for a table, which is a collection of named number columns.
#[derive(Debug, Clone)]
pub struct TableDefinition {
    /// Human-readable description of this table parameter.
    description: ShareableString,
    /// Column keys in insertion order, used to preserve deterministic iteration.
    ordered_keys: Vec<StoreKey>,
    /// Column definitions keyed by a column name.
    columns: Arc<BTreeMap<StoreKey, NumberDefinition>>,
    /// Relationships required between adjacent rows, independent of numeric bounds.
    column_requirements: Arc<BTreeMap<StoreKey, TableColumnRequirement>>,
    /// Optional default row data.
    default_table: Option<Vec<Vec<ShareableString>>>,
    /// Pre-computed BLAKE3 hash of this definition.
    hash: [u8; 32],
}

impl TableDefinition {
    /// Creates a new `TableDefinition` with a description and a list of columns.
    ///
    /// If duplicate keys are provided, the last occurrence will be used, and the order of the keys will
    /// reflect the order of their last occurrence.
    pub fn new<S1: Into<ShareableString>, K: Into<StoreKey>>(
        description: S1,
        columns: Vec<(K, NumberDefinition)>,
    ) -> Self {
        Self::new_with_column_requirements(
            description,
            columns
                .into_iter()
                .map(|(key, definition)| (key, definition, TableColumnRequirement::None))
                .collect(),
        )
    }

    /// Creates a table with each column's adjacent-row requirement fixed at construction.
    ///
    /// Duplicate keys use the last definition and requirement, in last-occurrence order.
    pub fn new_with_column_requirements<S: Into<ShareableString>, K: Into<StoreKey>>(
        description: S,
        columns: Vec<(K, NumberDefinition, TableColumnRequirement)>,
    ) -> Self {
        let mut items = BTreeMap::new();
        let mut ordered_keys = Vec::new();
        let mut column_requirements = BTreeMap::new();
        for (k, v, requirement) in columns {
            let key = k.into();
            if items.contains_key(&key) {
                ordered_keys.retain(|existing_key| existing_key != &key);
            }
            ordered_keys.push(key.clone());
            if requirement == TableColumnRequirement::None {
                column_requirements.remove(&key);
            } else {
                column_requirements.insert(key.clone(), requirement);
            }
            items.insert(key, v);
        }
        let mut s = Self {
            description: description.into(),
            ordered_keys,
            columns: Arc::new(items),
            column_requirements: Arc::new(column_requirements),
            default_table: None,
            hash: [0u8; 32],
        };
        s.update_hash();
        s
    }

    /// Creates a new `TableDefinition` with a default table.
    pub fn new_with_default<
        S1: Into<ShareableString>,
        S2: Into<ShareableString>,
        K: Into<StoreKey>,
    >(
        description: S1,
        columns: Vec<(K, NumberDefinition)>,
        default_table: Vec<Vec<S2>>,
    ) -> Self {
        Self::new_with_column_requirements_and_default(
            description,
            columns
                .into_iter()
                .map(|(key, definition)| (key, definition, TableColumnRequirement::None))
                .collect(),
            default_table,
        )
    }

    /// Creates a table with fixed column requirements and default rows.
    ///
    /// Duplicate keys use the last definition and requirement, in last-occurrence order.
    /// Default rows are padded or truncated to the resulting column count.
    pub fn new_with_column_requirements_and_default<
        S1: Into<ShareableString>,
        S2: Into<ShareableString>,
        K: Into<StoreKey>,
    >(
        description: S1,
        columns: Vec<(K, NumberDefinition, TableColumnRequirement)>,
        default_table: Vec<Vec<S2>>,
    ) -> Self {
        let mut definition = Self::new_with_column_requirements(description, columns);
        let column_count = definition.count();
        definition.default_table = Some(
            default_table
                .into_iter()
                .map(|row| {
                    let mut row: Vec<_> = row.into_iter().map(Into::into).collect();
                    row.resize(column_count, ShareableString::default());
                    row
                })
                .collect(),
        );
        definition.update_hash();
        definition
    }

    /// Computes and stores the BLAKE3 hash of this definition.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    fn update_hash(&mut self) {
        debug_assert_eq!(self.ordered_keys.len(), self.columns.len());
        debug_assert!(
            self.ordered_keys
                .iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .eq(self.columns.keys()),
            "ordered table keys must contain every column key exactly once",
        );
        debug_assert!(
            self.column_requirements.iter().all(|(key, requirement)| {
                self.columns.contains_key(key) && *requirement != TableColumnRequirement::None
            }),
            "stored requirements must refer to existing columns and be nontrivial",
        );
        debug_assert!(
            self.default_table
                .iter()
                .flatten()
                .all(|row| row.len() == self.columns.len()),
            "default rows must be normalized to the column count",
        );
        let mut h = blake3::Hasher::new();

        h.update(&[0x01]);
        h.update(b"TableDefinition");
        h.update(&self.description.current_blake3_hash());
        h.update(
            &u64::try_from(self.ordered_keys.len())
                .unwrap_or(u64::MAX)
                .to_le_bytes(),
        );
        for (key, column) in self.iter() {
            h.update(&key.current_blake3_hash());
            h.update(&column.hash());
            let requirement = self
                .column_requirements
                .get(key)
                .copied()
                .unwrap_or(TableColumnRequirement::None);
            h.update(&[requirement.hash_discriminant()]);
        }

        match &self.default_table {
            None => {
                h.update(&[0x00]);
            }
            Some(rows) => {
                h.update(&[0x01]);
                h.update(&u64::try_from(rows.len()).unwrap_or(u64::MAX).to_le_bytes());
                for row in rows {
                    h.update(&u64::try_from(row.len()).unwrap_or(u64::MAX).to_le_bytes());
                    for cell in row {
                        h.update(&cell.current_blake3_hash());
                    }
                }
            }
        }

        self.hash = *h.finalize().as_bytes();
    }

    /// Returns the pre-calculated BLAKE3 hash of the definition.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    /// Returns the description of the table.
    #[must_use]
    pub fn description(&self) -> ShareableString {
        self.description.clone()
    }

    /// Returns true if the table contains a column with the specified key.
    pub fn contains_key<S: Into<ShareableString>>(&self, key: S) -> bool {
        let key = key.into();
        self.columns.contains_key(&key)
    }

    /// Returns a reference to the column definition for the specified key.
    pub fn get<S: Into<ShareableString>>(&self, key: S) -> Option<&NumberDefinition> {
        let key = key.into();
        self.columns.get(&key)
    }

    /// Returns a reference to the column definition for the specified index.
    #[must_use]
    pub fn get_by_index(&self, index: usize) -> Option<&NumberDefinition> {
        self.ordered_keys
            .get(index)
            .and_then(|key| self.columns.get(key))
    }

    /// Returns the requirement, or `None` for an unknown column.
    ///
    /// A known column without a requirement returns `Some(TableColumnRequirement::None)`.
    pub fn column_requirement<S: Into<ShareableString>>(
        &self,
        key: S,
    ) -> Option<TableColumnRequirement> {
        let key = key.into();
        self.columns.contains_key(&key).then(|| {
            self.column_requirements
                .get(&key)
                .copied()
                .unwrap_or(TableColumnRequirement::None)
        })
    }

    /// Returns the requirement in insertion order, or `None` for an unknown index.
    #[must_use]
    pub fn column_requirement_by_index(&self, index: usize) -> Option<TableColumnRequirement> {
        self.ordered_keys
            .get(index)
            .and_then(|key| self.column_requirement(key.as_str()))
    }

    /// Returns the index of the column with the specified key.
    pub fn get_column_index_by_name<S: Into<ShareableString>>(&self, key: S) -> Option<usize> {
        let key = key.into();
        for (index, column_key) in self.ordered_keys.iter().enumerate() {
            if column_key == &key {
                return Some(index);
            }
        }
        None
    }

    /// Returns true if the table contains a column with the specified key string.
    #[must_use]
    pub fn contains_key_str(&self, key: &str) -> bool {
        self.columns.contains_key(key)
    }

    /// Returns a reference to the column definition for the specified key string.
    #[must_use]
    pub fn get_str(&self, key: &str) -> Option<&NumberDefinition> {
        self.columns.get(key)
    }

    /// Returns an iterator over the keys of the columns.
    pub fn keys(&self) -> impl Iterator<Item = &StoreKey> {
        self.ordered_keys.iter()
    }

    /// Returns an iterator over the column definitions.
    pub fn iter(&self) -> impl Iterator<Item = (&StoreKey, &NumberDefinition)> {
        self.ordered_keys
            .iter()
            .filter_map(move |key| self.columns.get(key).map(|v| (key, v)))
    }

    /// Returns each column's adjacent-row requirement in insertion order.
    pub fn column_requirements(&self) -> impl Iterator<Item = (&StoreKey, TableColumnRequirement)> {
        self.ordered_keys.iter().map(move |key| {
            (
                key,
                self.column_requirements
                    .get(key)
                    .copied()
                    .unwrap_or(TableColumnRequirement::None),
            )
        })
    }

    /// Returns the number of columns in the table.
    #[must_use]
    pub fn count(&self) -> usize {
        self.columns.len()
    }

    /// Returns a reference to the description.
    #[must_use]
    pub const fn description_ref(&self) -> &ShareableString {
        &self.description
    }

    /// Returns the default table rows, if configured.
    #[must_use]
    pub fn default_table(&self) -> Option<&[Vec<ShareableString>]> {
        self.default_table.as_deref()
    }

    /// Returns true if values of `other` can safely replace values of `self` during a merge.
    ///
    /// Descriptions, defaults, and numeric bounds are ignored; column keys must match in
    /// order and each column's row requirement must match, since merged rows are kept under
    /// `self`'s definition without re-validation.
    #[must_use]
    pub fn is_merge_compatible(&self, other: &Self) -> bool {
        self.ordered_keys == other.ordered_keys
            && self.column_requirements == other.column_requirements
    }

    /// Interns all strings in `store` in place, preserving values, hashes, and ordering.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.description = store.launder(&self.description);
        for value in &mut self.ordered_keys {
            value.launder(store);
        }
        let columns = Arc::make_mut(&mut self.columns);
        *columns = std::mem::take(columns)
            .into_iter()
            .map(|(mut key, mut value)| {
                key.launder(store);
                value.launder(store);
                (key, value)
            })
            .collect();
        let column_requirements = Arc::make_mut(&mut self.column_requirements);
        *column_requirements = std::mem::take(column_requirements)
            .into_iter()
            .map(|(mut key, value)| {
                key.launder(store);
                (key, value)
            })
            .collect();
        if let Some(rows) = &mut self.default_table {
            for row in rows {
                for value in row {
                    *value = store.launder(&*value);
                }
            }
        }
    }
}

impl PartialEq for TableDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
            && self.description == other.description
            && self.ordered_keys == other.ordered_keys
            && self.columns == other.columns
            && self.column_requirements == other.column_requirements
            && self.default_table == other.default_table
    }
}

impl PartialEq<&TableDefinition> for TableDefinition {
    fn eq(&self, other: &&TableDefinition) -> bool {
        self == *other
    }
}

impl PartialEq<TableDefinition> for &TableDefinition {
    fn eq(&self, other: &TableDefinition) -> bool {
        *self == other
    }
}

impl TreePrint for TableDefinition {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}{}{} ({}) Table",
            prefix,
            Self::branch_char(last),
            label,
            self.description(),
        )?;

        let child_prefix = Self::child_prefix(prefix, last);

        let mut column_iter = self.columns.iter().peekable();

        while let Some((key, column)) = column_iter.next() {
            let is_last = column_iter.peek().is_none();
            let label = match self.column_requirements.get(key) {
                Some(requirement) => format!("{key} [{requirement}]"),
                None => key.as_str().to_string(),
            };
            column.tree_print(f, &label, &child_prefix, is_last)?;
        }

        Ok(())
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use hrafnix_keys::store_key;

    #[test]
    #[should_panic(expected = "ordered table keys must contain every column key exactly once")]
    fn hashing_rejects_duplicate_ordered_keys() {
        let mut definition = TableDefinition::new(
            "",
            vec![
                (store_key!("first"), NumberDefinition::new("")),
                (store_key!("second"), NumberDefinition::new("")),
            ],
        );
        definition.ordered_keys = vec![store_key!("first").into(), store_key!("first").into()];
        definition.update_hash();
    }

    #[test]
    #[should_panic(expected = "ordered table keys must contain every column key exactly once")]
    fn hashing_rejects_ordered_keys_missing_from_columns() {
        let mut definition =
            TableDefinition::new("", vec![(store_key!("first"), NumberDefinition::new(""))]);
        definition.ordered_keys = vec![store_key!("second").into()];
        definition.update_hash();
    }

    #[test]
    #[should_panic(
        expected = "stored requirements must refer to existing columns and be nontrivial"
    )]
    fn hashing_rejects_requirements_for_missing_columns() {
        let mut definition =
            TableDefinition::new("", vec![(store_key!("first"), NumberDefinition::new(""))]);
        Arc::make_mut(&mut definition.column_requirements).insert(
            store_key!("second").into(),
            TableColumnRequirement::Increasing,
        );
        definition.update_hash();
    }

    #[test]
    #[should_panic(expected = "default rows must be normalized to the column count")]
    fn hashing_rejects_unnormalized_default_rows() {
        let mut definition =
            TableDefinition::new("", vec![(store_key!("first"), NumberDefinition::new(""))]);
        definition.default_table = Some(vec![vec![]]);
        definition.update_hash();
    }
}
