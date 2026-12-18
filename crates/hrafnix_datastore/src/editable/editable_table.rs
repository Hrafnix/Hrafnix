use crate::definition::TableDefinition;
use crate::frozen::TableFrozen;
use crate::traits::TreePrint;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::ShareableString;

/// Represents a table of data in the editable data.
#[derive(Debug, Clone, PartialEq)]
pub struct TableEditable {
    /// Definition metadata for this table value.
    definition: TableDefinition,
    /// Parameter key associated with this table instance.
    parameter: ShareableString,
    /// Row data; each inner `Vec` holds one value per column.
    rows: Vec<Vec<ShareableString>>,
}

impl TableEditable {
    /// Creates a new `TableEditable` from a `TableFrozen`.
    #[must_use]
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn new(frozen_table: &TableFrozen) -> Self {
        Self {
            definition: frozen_table.definition().clone(),
            parameter: frozen_table.parameter().clone(),
            rows: frozen_table.rows().to_vec(),
        }
    }

    /// Converts this `TableEditable` into a `TableFrozen`.
    #[must_use]
    pub fn freeze(&self) -> TableFrozen {
        TableFrozen::new_from_editable(self)
    }

    /// Returns the value of a cell by row and column index.
    #[must_use]
    pub fn cell_by_index(&self, row: usize, column: usize) -> Option<&ShareableString> {
        self.rows.get(row)?.get(column)
    }

    /// Returns the value of a cell by row index and column name.
    pub fn cell_by_name<S: Into<ShareableString>>(
        &self,
        row: usize,
        column_name: S,
    ) -> Option<&ShareableString> {
        let column_index = self
            .definition
            .get_column_index_by_name(column_name.into())?;
        self.cell_by_index(row, column_index)
    }

    /// Returns the row at the specified index.
    #[must_use]
    pub fn row(&self, row: usize) -> Option<&Vec<ShareableString>> {
        self.rows.get(row)
    }

    /// Returns a reference to all rows in the table.
    #[must_use]
    pub const fn rows(&self) -> &[Vec<ShareableString>] {
        self.rows.as_slice()
    }

    /// Returns a reference to the table definition.
    #[must_use]
    pub const fn definition(&self) -> &TableDefinition {
        &self.definition
    }

    /// Returns the number of rows in the table.
    #[must_use]
    pub const fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Returns the number of columns in the table.
    #[must_use]
    pub fn column_count(&self) -> usize {
        self.definition.count()
    }

    /// Sets the unevaluated value of a cell by row and column index.
    ///
    /// # Errors
    ///
    /// Returns an error message if `row` or `column` is out of bounds.
    pub fn set_cell_by_index<S: Into<ShareableString>>(
        &mut self,
        row: usize,
        column: usize,
        value: S,
    ) -> Result<(), Message> {
        let Some(row_data) = self.rows.get_mut(row) else {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_index_not_found",
            )
            .build());
        };
        debug_assert_eq!(row_data.len(), self.definition.count());
        let Some(column_data) = row_data.get_mut(column) else {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_index_not_found",
            )
            .build());
        };
        *column_data = value.into();
        Ok(())
    }

    /// Sets the unevaluated value of a cell.
    ///
    /// # Errors
    ///
    /// Returns an error message if `column_name` does not match a column in the
    /// table's definition or if the row is out of bounds.
    pub fn set_cell<S1: Into<ShareableString>, S2: Into<ShareableString>>(
        &mut self,
        row: usize,
        column_name: S1,
        value: S2,
    ) -> Result<(), Message> {
        let col_name = column_name.into();
        let Some(column_index) = self.definition.get_column_index_by_name(col_name) else {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_key_not_found",
            )
            .build());
        };

        self.set_cell_by_index(row, column_index, value)
    }

    /// Replaces all rows in the table.
    ///
    /// Each row is padded with empty strings or truncated to the definition's column count.
    pub fn set_rows<S: Into<ShareableString>>(&mut self, rows: Vec<Vec<S>>) {
        let column_count = self.definition.count();
        self.rows = rows
            .into_iter()
            .map(|row| {
                let mut converted: Vec<ShareableString> = row.into_iter().map(Into::into).collect();
                converted.resize(column_count, ShareableString::default());
                converted
            })
            .collect();
    }

    /// Removes all rows from the table.
    pub fn clear_rows(&mut self) {
        self.rows.clear();
    }

    /// Swaps the rows at indices `a` and `b`.
    ///
    /// # Errors
    ///
    /// Returns an error message if either index is out of bounds.
    pub fn swap_rows(&mut self, a: usize, b: usize) -> Result<(), Message> {
        if a >= self.rows.len() || b >= self.rows.len() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_index_not_found",
            )
            .build());
        }
        self.rows.swap(a, b);
        Ok(())
    }

    /// Moves the row at index `from` to index `to`, shifting intermediate rows.
    ///
    /// # Errors
    ///
    /// Returns an error message if either index is out of bounds.
    pub fn move_row(&mut self, from: usize, to: usize) -> Result<(), Message> {
        if from >= self.rows.len() || to >= self.rows.len() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Datastore,
                "datastore_index_not_found",
            )
            .build());
        }
        if from != to {
            let row = self.rows.remove(from);
            self.rows.insert(to, row);
        }
        Ok(())
    }

    /// Resets the table rows and parameter reference to the definition's defaults.
    pub fn reset_to_default(&mut self) {
        *self = TableFrozen::new(self.definition.clone()).thaw();
    }

    /// Inserts a row of column default values at `row`, or appends it if `row` is out of bounds.
    pub fn add_row(&mut self, row: usize) {
        let mut full_row = Vec::new();
        for (_, definition) in self.definition.iter() {
            full_row.push(definition.default_value());
        }
        debug_assert_eq!(full_row.len(), self.definition.count());
        if row < self.rows.len() {
            self.rows.insert(row, full_row);
        } else {
            self.rows.push(full_row);
        }
    }

    /// Removes the row at `row`, or the last row if `row` is out of bounds.
    pub fn remove_row(&mut self, row: usize) {
        if self.rows.is_empty() {
            return;
        }

        if row < self.rows.len() {
            self.rows.remove(row);
        } else {
            self.rows.pop();
        }
    }

    /// Set the parameter value for the table.
    pub fn set_parameter<S: Into<ShareableString>>(&mut self, parameter: S) {
        self.parameter = parameter.into();
    }

    /// Returns a reference to the parameter value for the table.
    #[must_use]
    pub const fn parameter(&self) -> &ShareableString {
        &self.parameter
    }
}

impl PartialEq<&TableEditable> for TableEditable {
    fn eq(&self, other: &&TableEditable) -> bool {
        self == *other
    }
}

impl PartialEq<TableEditable> for &TableEditable {
    fn eq(&self, other: &TableEditable) -> bool {
        *self == other
    }
}

impl TreePrint for TableEditable {
    fn tree_print(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label: &str,
        prefix: &str,
        last: bool,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}{}{} ({}) Table {} rows",
            prefix,
            Self::branch_char(last),
            label,
            self.definition.description(),
            self.rows.len(),
        )?;

        let child_prefix = Self::child_prefix(prefix, last);

        writeln!(f, "{}{}data", child_prefix, Self::branch_char(false))?;

        let data_prefix = Self::child_prefix(&child_prefix, false);

        let mut rows_iter = self.rows.iter().enumerate().peekable();

        while let Some((i, row)) = rows_iter.next() {
            let is_last_row = rows_iter.peek().is_none();

            writeln!(
                f,
                "{}{}Row {}",
                data_prefix,
                Self::branch_char(is_last_row),
                i
            )?;

            let row_prefix = Self::child_prefix(&data_prefix, is_last_row);

            let mut column_iter = row.iter().enumerate().peekable();
            while let Some((j, value)) = column_iter.next() {
                let is_last_key = column_iter.peek().is_none();
                let key = match self.definition.keys().nth(j) {
                    Some(k) => k.as_str(),
                    None => "Unknown",
                };
                writeln!(
                    f,
                    "{}{}{} \"{}\"",
                    row_prefix,
                    Self::branch_char(is_last_key),
                    key,
                    value
                )?;
            }
        }

        writeln!(
            f,
            "{}{}Parameter \"{}\"",
            child_prefix,
            Self::branch_char(true),
            self.parameter
        )?;

        Ok(())
    }
}
