use crate::compile_time::NumberCompileTime;
use crate::compile_time::compile_time_common::{assert_unique_keys, const_str_eq};
use crate::definition::{TableColumnRequirement, TableDefinition};
use hrafnix_keys::store_key::ConstStoreKey;

/// Compile-time representation of a table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TableCompileTime {
    /// Human-readable description for this compile-time value.
    description: &'static str,
    /// Keyed columns contained in this compile-time table.
    columns: &'static [(ConstStoreKey, NumberCompileTime)],
    /// Adjacent-row requirements keyed by column; columns absent here have no requirement.
    column_requirements: &'static [(ConstStoreKey, TableColumnRequirement)],
    /// Optional default table rows in column order.
    default_table: Option<&'static [&'static [&'static str]]>,
}

impl TableCompileTime {
    /// Hidden backing constructor for `const_table!(description, columns)`.
    ///
    /// This is an implementation detail; call `const_table!` instead.
    /// `description` names the table and `columns` is the ordered slice of
    /// `(ConstStoreKey, NumberCompileTime)` column key/definition pairs, typically built
    /// with the `store_key!` macro and `const_number!`.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(
        description: &'static str,
        columns: &'static [(ConstStoreKey, NumberCompileTime)],
    ) -> Self {
        Self::__new_with_column_requirements(description, columns, &[])
    }

    /// Hidden backing constructor for `const_table!(description, columns, default = default_table)`.
    ///
    /// This is an implementation detail; call `const_table!` instead.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_default(
        description: &'static str,
        columns: &'static [(ConstStoreKey, NumberCompileTime)],
        default_table: &'static [&'static [&'static str]],
    ) -> Self {
        Self::__new_with_column_requirements_and_default(description, columns, &[], default_table)
    }

    /// Hidden backing constructor for
    /// `const_table!(description, columns, column_requirements)`.
    ///
    /// This is an implementation detail; call `const_table!` instead. Every key in
    /// `column_requirements` must be unique and name a column in `columns`.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_column_requirements(
        description: &'static str,
        columns: &'static [(ConstStoreKey, NumberCompileTime)],
        column_requirements: &'static [(ConstStoreKey, TableColumnRequirement)],
    ) -> Self {
        Self::build(description, columns, column_requirements, None)
    }

    /// Hidden backing constructor for
    /// `const_table!(description, columns, column_requirements, default = default_table)`.
    ///
    /// This is an implementation detail; call `const_table!` instead. Every key in
    /// `column_requirements` must be unique and name a column in `columns`.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_column_requirements_and_default(
        description: &'static str,
        columns: &'static [(ConstStoreKey, NumberCompileTime)],
        column_requirements: &'static [(ConstStoreKey, TableColumnRequirement)],
        default_table: &'static [&'static [&'static str]],
    ) -> Self {
        Self::build(
            description,
            columns,
            column_requirements,
            Some(default_table),
        )
    }

    /// Validates keys and requirements and builds a `TableCompileTime`.
    const fn build(
        description: &'static str,
        columns: &'static [(ConstStoreKey, NumberCompileTime)],
        column_requirements: &'static [(ConstStoreKey, TableColumnRequirement)],
        default_table: Option<&'static [&'static [&'static str]]>,
    ) -> Self {
        assert_unique_keys!(columns, "TableCompileTime column keys must be unique");
        assert_unique_keys!(
            column_requirements,
            "TableCompileTime column requirement keys must be unique"
        );
        let mut unchecked = column_requirements;
        while let [(requirement_key, _), rest @ ..] = unchecked {
            let mut found = false;
            let mut candidates = columns;
            while let [(column_key, _), remaining @ ..] = candidates {
                if const_str_eq(requirement_key.as_str(), column_key.as_str()) {
                    found = true;
                }
                candidates = remaining;
            }
            assert!(
                found,
                "TableCompileTime column requirement keys must name an existing column"
            );
            unchecked = rest;
        }
        if let Some(mut rows) = default_table {
            while let [row, rest @ ..] = rows {
                assert!(
                    row.len() == columns.len(),
                    "TableCompileTime default rows must match the column count"
                );
                rows = rest;
            }
        }
        Self {
            description,
            columns,
            column_requirements,
            default_table,
        }
    }

    /// Returns the description.
    #[must_use]
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Returns the keyed columns.
    #[must_use]
    pub const fn columns(&self) -> &'static [(ConstStoreKey, NumberCompileTime)] {
        self.columns
    }

    /// Returns the keyed column requirements.
    #[must_use]
    pub const fn column_requirements(&self) -> &'static [(ConstStoreKey, TableColumnRequirement)] {
        self.column_requirements
    }

    /// Returns the requirement for the given column, or `None` for an unknown column.
    ///
    /// A known column without a requirement returns `Some(TableColumnRequirement::None)`.
    #[must_use]
    pub fn column_requirement(&self, key: &str) -> Option<TableColumnRequirement> {
        self.contains_key(key).then(|| {
            self.column_requirements
                .iter()
                .find_map(|(requirement_key, requirement)| {
                    (requirement_key.as_str() == key).then_some(*requirement)
                })
                .unwrap_or(TableColumnRequirement::None)
        })
    }

    /// Returns the number of entries.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.columns.len()
    }

    /// Returns true if the given key is present.
    #[must_use]
    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Returns the value associated with the given key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&NumberCompileTime> {
        self.columns
            .iter()
            .find_map(|(column_key, column)| (column_key.as_str() == key).then_some(column))
    }

    /// Returns the value at the given index.
    #[must_use]
    pub fn get_by_index(&self, index: usize) -> Option<&NumberCompileTime> {
        match self.columns.get(index) {
            Some((_, column)) => Some(column),
            None => None,
        }
    }

    /// Returns the index of the column with the given key.
    #[must_use]
    pub fn get_column_index_by_name(&self, key: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|(column_key, _)| column_key.as_str() == key)
    }

    /// Returns an iterator over the keys.
    pub fn keys(&self) -> impl Iterator<Item = ConstStoreKey> + '_ {
        self.columns.iter().map(|(key, _)| *key)
    }

    /// Returns an iterator over the entries.
    pub fn iter(&self) -> impl Iterator<Item = &(ConstStoreKey, NumberCompileTime)> + '_ {
        self.columns.iter()
    }

    /// Returns the default table rows, if configured.
    #[must_use]
    pub const fn default_table(&self) -> Option<&'static [&'static [&'static str]]> {
        self.default_table
    }

    /// Converts this compile-time table into a runtime definition.
    #[must_use]
    pub fn into_definition(self) -> TableDefinition {
        let columns = self
            .columns
            .iter()
            .map(|(key, column)| {
                (
                    *key,
                    column.into_definition(),
                    self.column_requirement(key.as_str())
                        .unwrap_or(TableColumnRequirement::None),
                )
            })
            .collect();
        match self.default_table {
            Some(rows) => TableDefinition::new_with_column_requirements_and_default(
                self.description,
                columns,
                rows.iter().map(|row| row.to_vec()).collect(),
            ),
            None => TableDefinition::new_with_column_requirements(self.description, columns),
        }
    }
}

/// Creates a [`TableCompileTime`] with unit-less numeric columns.
///
/// `columns` is a static slice of unique [`ConstStoreKey`]/[`NumberCompileTime`]
/// pairs. Declaration order determines column indices and is preserved in definitions.
/// Optional [`TableColumnRequirement`] pairs must have unique keys naming existing
/// columns; omitted columns have no requirement.
///
/// See the [`compile_time`](crate::compile_time) module for shared argument rules.
///
/// # Syntax
/// ```text
/// const_table!(description, columns)
/// const_table!(description, columns, column_requirements)
/// ```
///
/// # Examples
/// ```rust
/// use hrafnix_datastore::compile_time::{NumberCompileTime, TableCompileTime};
/// use hrafnix_datastore::prelude::*;
///
/// const COLUMNS: &[(ConstStoreKey, NumberCompileTime)] = &[
///     (store_key!("width"), const_number!("Width", default = "10")),
///     (store_key!("height"), const_number!("Height", default = "20")),
/// ];
/// const DIMENSIONS: TableCompileTime = const_table!("Dimensions", COLUMNS);
/// assert_eq!(DIMENSIONS.count(), 2);
///
/// let _definition = DIMENSIONS.into_definition();
/// ```
#[macro_export]
macro_rules! const_table {
    ($description:expr, $columns:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::TableCompileTime::__new($description, $columns)
        }
    };
    ($description:expr, $columns:expr, default = $default_table:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::TableCompileTime::__new_with_default(
                $description,
                $columns,
                $default_table,
            )
        }
    };
    ($description:expr, $columns:expr, $column_requirements:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::TableCompileTime::__new_with_column_requirements(
                $description,
                $columns,
                $column_requirements,
            )
        }
    };
    ($description:expr, $columns:expr, $column_requirements:expr, default = $default_table:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::TableCompileTime::__new_with_column_requirements_and_default(
                $description,
                $columns,
                $column_requirements,
                $default_table,
            )
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::{const_number, store_key};

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn hidden_constructor_runs_at_runtime() {
        const COLUMNS: &[(ConstStoreKey, NumberCompileTime)] =
            &[(store_key!("width"), const_number!("Width"))];
        let table = TableCompileTime::__new(std::hint::black_box("Dimensions"), COLUMNS);

        assert_eq!(table.description(), "Dimensions");
        assert_eq!(table.columns(), COLUMNS);
    }

    #[test]
    #[should_panic(expected = "TableCompileTime column keys must be unique")]
    fn table_compile_time_rejects_duplicate_keys() {
        const DUPLICATES: &[(ConstStoreKey, NumberCompileTime)] = &[
            (store_key!("duplicate"), const_number!("First")),
            (store_key!("duplicate"), const_number!("Second")),
        ];
        #[allow(clippy::disallowed_methods)]
        let _ = TableCompileTime::__new(std::hint::black_box("Duplicates"), DUPLICATES);
    }

    #[test]
    fn column_requirements_are_applied_to_definition() {
        const COLUMNS: &[(ConstStoreKey, NumberCompileTime)] = &[
            (store_key!("width"), const_number!("Width")),
            (store_key!("other"), const_number!("Width")),
        ];
        const REQUIREMENTS: &[(ConstStoreKey, TableColumnRequirement)] =
            &[(store_key!("width"), TableColumnRequirement::Increasing)];
        const TABLE: TableCompileTime = const_table!("Table", COLUMNS, REQUIREMENTS);

        assert_eq!(
            TABLE.column_requirement("width"),
            Some(TableColumnRequirement::Increasing)
        );
        assert_eq!(
            TABLE.column_requirement("other"),
            Some(TableColumnRequirement::None)
        );
        assert_eq!(TABLE.column_requirement("missing"), None);

        let definition = TABLE.into_definition();
        assert_eq!(
            definition.column_requirement("width"),
            Some(TableColumnRequirement::Increasing)
        );
        assert_eq!(
            definition.column_requirement("other"),
            Some(TableColumnRequirement::None)
        );
    }

    #[test]
    #[should_panic(expected = "column requirement keys must name an existing column")]
    fn rejects_requirement_for_unknown_column() {
        const COLUMNS: &[(ConstStoreKey, NumberCompileTime)] =
            &[(store_key!("width"), const_number!("Width"))];
        const REQUIREMENTS: &[(ConstStoreKey, TableColumnRequirement)] =
            &[(store_key!("missing"), TableColumnRequirement::Increasing)];
        #[allow(clippy::disallowed_methods)]
        let _ = TableCompileTime::__new_with_column_requirements(
            std::hint::black_box("Table"),
            COLUMNS,
            REQUIREMENTS,
        );
    }

    #[test]
    #[should_panic(expected = "column requirement keys must be unique")]
    fn rejects_duplicate_requirement_keys() {
        const COLUMNS: &[(ConstStoreKey, NumberCompileTime)] =
            &[(store_key!("width"), const_number!("Width"))];
        const REQUIREMENTS: &[(ConstStoreKey, TableColumnRequirement)] = &[
            (store_key!("width"), TableColumnRequirement::Increasing),
            (store_key!("width"), TableColumnRequirement::Decreasing),
        ];
        #[allow(clippy::disallowed_methods)]
        let _ = TableCompileTime::__new_with_column_requirements(
            std::hint::black_box("Table"),
            COLUMNS,
            REQUIREMENTS,
        );
    }

    #[test]
    #[should_panic(expected = "TableCompileTime default rows must match the column count")]
    fn rejects_default_row_with_mismatched_column_count() {
        const COLUMNS: &[(ConstStoreKey, NumberCompileTime)] = &[
            (store_key!("width"), const_number!("Width")),
            (store_key!("height"), const_number!("Height")),
        ];
        const BAD_ROWS: &[&[&str]] = &[&["1"]];
        #[allow(clippy::disallowed_methods)]
        let _ =
            TableCompileTime::__new_with_default(std::hint::black_box("Table"), COLUMNS, BAD_ROWS);
    }
}
