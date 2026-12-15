use hrafnix_datastore::prelude::*;

#[test]
fn test_editable_table_round_trip() {
    // Why: Editable table should thaw from frozen, allow row edits, and freeze back correctly.
    let frozen = TableFrozen::new(TableDefinition::new(
        "A table",
        vec![
            (store_key!("col1"), NumberDefinition::new("Column 1")),
            (
                store_key!("col2"),
                NumberDefinition::new_with_default("Column 2", "test"),
            ),
        ],
    ));

    let mut editable = frozen.thaw();
    assert_eq!(editable.row_count(), 0);
    assert_eq!(editable.column_count(), 2);

    editable.add_row(0);
    assert_eq!(editable.row_count(), 1);
    assert_eq!(
        editable.cell_by_name(0, "col2").map(AsRef::as_ref),
        Some("test")
    );

    editable.set_cell(0, "col1", "5").expect("set cell");
    assert_eq!(
        editable.cell_by_name(0, "col1").map(AsRef::as_ref),
        Some("5")
    );

    editable.add_row(1);
    editable.remove_row(0);
    assert_eq!(editable.row_count(), 1);

    let frozen_2 = editable.freeze();
    assert_eq!(frozen_2.row_count(), 1);
    assert_ne!(frozen_2.hash(), frozen.hash());
}

#[test]
fn test_editable_table_set_cell_invalid_column() {
    // Why: Setting a cell with an unknown column name should return an error.
    let frozen = TableFrozen::new(TableDefinition::new(
        "A table",
        vec![(store_key!("col1"), NumberDefinition::new("Column 1"))],
    ));

    let mut editable = frozen.thaw();
    editable.add_row(0);

    let result = editable.set_cell(0, "unknown", "5");
    assert_eq!(
        result
            .expect_err("unknown column should fail")
            .translate_data()
            .message_key()
            .as_str(),
        "datastore_key_not_found"
    );
}

#[test]
fn test_editable_table_row_and_index_operations_and_reset() {
    let definition = TableDefinition::new_with_default(
        "A table",
        vec![
            (store_key!("col1"), NumberDefinition::new("Column 1")),
            (store_key!("col2"), NumberDefinition::new("Column 2")),
        ],
        vec![vec!["1", "2"]],
    );
    let mut editable = TableFrozen::new(definition).thaw();
    assert_eq!(editable.row_count(), 1);

    editable.set_rows(vec![
        vec!["10"],
        vec!["20", "21", "ignored"],
        vec!["30", "31"],
    ]);
    assert_eq!(editable.row_count(), 3);
    assert_eq!(editable.cell_by_index(0, 1).map(AsRef::as_ref), Some(""));
    assert_eq!(editable.row(1).unwrap().len(), 2);

    editable.set_cell_by_index(0, 1, "11").unwrap();
    assert_eq!(editable.cell_by_index(0, 1).map(AsRef::as_ref), Some("11"));
    assert!(editable.set_cell_by_index(0, 5, "x").is_err());
    assert!(editable.set_cell_by_index(5, 0, "x").is_err());

    editable.swap_rows(0, 2).unwrap();
    assert_eq!(editable.cell_by_index(0, 0).map(AsRef::as_ref), Some("30"));
    assert_eq!(editable.cell_by_index(2, 0).map(AsRef::as_ref), Some("10"));
    assert!(editable.swap_rows(0, 9).is_err());

    editable.move_row(2, 0).unwrap();
    assert_eq!(editable.cell_by_index(0, 0).map(AsRef::as_ref), Some("10"));
    assert_eq!(editable.cell_by_index(1, 0).map(AsRef::as_ref), Some("30"));
    assert!(editable.move_row(9, 0).is_err());

    editable.set_parameter("p_ref");
    editable.clear_rows();
    assert_eq!(editable.row_count(), 0);

    editable.reset_to_default();
    assert_eq!(editable.row_count(), 1);
    assert_eq!(editable.cell_by_index(0, 0).map(AsRef::as_ref), Some("1"));
    assert_eq!(editable.cell_by_index(0, 1).map(AsRef::as_ref), Some("2"));
    assert_eq!(editable.parameter().as_ref(), "");
}
