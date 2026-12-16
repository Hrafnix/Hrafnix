use hrafnix_datastore::prelude::*;
use hrafnix_units::{UnitFamilyId, UnitId};
use std::collections::BTreeMap;

#[test]
fn test_editable_map_entry_round_trip() {
    // Why: Editable map entries should thaw from frozen, allow edits to their items, and freeze
    // back to an equivalent frozen entry reflecting those edits.
    let item_type: BTreeMap<StoreKey, MapItemDefinition> = vec![
        (
            store_key!("field1").into(),
            MapItemDefinition::String(StringDefinition::new("Field 1")),
        ),
        (
            store_key!("field2").into(),
            MapItemDefinition::Number(NumberDefinition::new_with_default("Field 2", "1")),
        ),
    ]
    .into_iter()
    .collect();
    let frozen_entry = MapEntryFrozen::new(&item_type);

    let mut editable_entry = frozen_entry.thaw();
    assert_eq!(editable_entry.get_string("field1").unwrap().value(), "");

    editable_set_map_value(&mut editable_entry, "field1", "hello").unwrap();

    assert_eq!(
        editable_entry.get_string("field1").unwrap().value(),
        "hello"
    );

    let frozen_entry_2 = editable_entry.freeze();
    assert_eq!(frozen_entry_2.definition(), frozen_entry.definition());
    assert_eq!(
        frozen_entry_2.get_string("field1").unwrap().value(),
        "hello"
    );
    assert_ne!(frozen_entry_2.hash(), frozen_entry.hash());
}

#[test]
fn test_editable_map_round_trip() {
    // Why: Editable maps should thaw from frozen, expose their entries, and freeze back to an
    // equivalent frozen map.
    let entry_1 = MapEntryFrozen::new_from_items(
        vec![(
            store_key!("field1").into(),
            MapItemFrozen::String(StringFrozen::new(StringDefinition::new("Field 1"))),
        )]
        .into_iter()
        .collect(),
    );
    let entry_2 = MapEntryFrozen::new_from_items(
        vec![(
            store_key!("field1").into(),
            MapItemFrozen::String(StringFrozen::new(StringDefinition::new("Field 1"))),
        )]
        .into_iter()
        .collect(),
    );

    let items: BTreeMap<StoreKey, MapEntryFrozen> = vec![
        (store_key!("row1").into(), entry_1),
        (store_key!("row2").into(), entry_2),
    ]
    .into_iter()
    .collect();

    let definition = MapDefinition::new(
        "A map",
        vec![(store_key!("field1"), StringDefinition::new("Field 1"))],
    );
    let frozen_map = MapFrozen::new_with_items(definition, items).expect("valid schema");
    let editable_map = frozen_map.thaw();

    assert_eq!(editable_map.count(), 2);
    assert_eq!(editable_map.definition().description().as_ref(), "A map");
    assert!(editable_map.get("row1").is_some());
    assert!(editable_map.get("row2").is_some());
    assert!(editable_map.get("row3").is_none());

    let frozen_map_2 = editable_map.freeze();
    assert_eq!(frozen_map_2.count(), 2);
    assert_eq!(frozen_map_2.hash(), frozen_map.hash());
}

#[test]
fn test_editable_map_edit_entry() {
    let item_type: BTreeMap<StoreKey, MapItemDefinition> = vec![(
        store_key!("field1").into(),
        MapItemDefinition::String(StringDefinition::new("Field 1")),
    )]
    .into_iter()
    .collect();
    let entry = MapEntryFrozen::new(&item_type);
    let items: BTreeMap<StoreKey, MapEntryFrozen> = vec![(store_key!("row1").into(), entry)]
        .into_iter()
        .collect();
    let definition = MapDefinition::new(
        "A map",
        vec![(store_key!("field1"), StringDefinition::new("Field 1"))],
    );
    let frozen_map = MapFrozen::new_with_items(definition, items).expect("valid schema");

    let mut editable_map = frozen_map.thaw();
    editable_map
        .edit_entry("row1", |entry| {
            assert_eq!(entry.get_string("field1").unwrap().value(), "");
            editable_set_map_value(entry, "field1", "edited")
        })
        .unwrap();

    let frozen_map_2 = editable_map.freeze();
    assert_eq!(
        frozen_map_2
            .get("row1")
            .unwrap()
            .get_string("field1")
            .unwrap()
            .value(),
        "edited"
    );
    assert_ne!(frozen_map_2.hash(), frozen_map.hash());
}

#[test]
fn test_editable_map_unit_round_trip() {
    let item_type: BTreeMap<StoreKey, MapItemDefinition> = vec![(
        store_key!("unit").into(),
        MapItemDefinition::Unit(UnitDefinition::new_with_default(
            "Length unit",
            UnitFamilyId::Length,
            UnitId::Length_Meter.string_id().as_str(),
        )),
    )]
    .into_iter()
    .collect();
    let frozen = MapEntryFrozen::new(&item_type);
    let mut editable = frozen.thaw();

    editable
        .edit_item("unit", |item| {
            item.get_mut_unit()
                .expect("unit value")
                .set(UnitId::Length_Foot.string_id().as_str());
            Ok(())
        })
        .unwrap();

    let refrozen = editable.freeze();
    assert_eq!(
        refrozen.get_unit("unit").map(UnitFrozen::value),
        Some(UnitId::Length_Foot.string_id().into())
    );
    assert_ne!(refrozen.hash(), frozen.hash());
}

#[test]
fn test_editable_map_remove_clear_rename_edit_entries_and_reset() {
    let definition = MapDefinition::new_with_default(
        "Entries",
        vec![
            (
                store_key!("label"),
                MapItemDefinition::String(StringDefinition::new_with_default("Label", "base")),
            ),
            (
                store_key!("dir"),
                MapItemDefinition::Folder(FolderDefinition::new_with_default(
                    "Directory",
                    true,
                    "/default",
                )),
            ),
        ],
        BTreeMap::from([(
            store_key!("seed").into(),
            vec![
                MapItemDefault::scalar("initial"),
                MapItemDefault::scalar("/seed"),
            ],
        )]),
    );
    let frozen = MapFrozen::new(definition);
    assert!(!frozen.is_empty());
    assert!(frozen.contains_key("seed"));
    assert_eq!(
        frozen.keys().map(StoreKey::as_str).collect::<Vec<_>>(),
        vec!["seed"]
    );

    let mut editable = frozen.thaw();
    assert!(!editable.is_empty());
    assert!(editable.contains_key("seed"));

    // Rename existing, self, missing, and overwrite.
    assert!(editable.rename("seed", store_key!("seed")));
    assert!(!editable.rename("missing", store_key!("other")));
    assert!(editable.rename("seed", store_key!("renamed")));
    assert!(!editable.contains_key("seed"));
    assert!(editable.contains_key("renamed"));

    editable.create(store_key!("extra"));
    editable
        .edit_entries(|key, entry| {
            assert_eq!(entry.count(), 2);
            assert!(!entry.is_empty());
            assert!(entry.contains_key("dir"));
            assert_eq!(
                entry.keys().map(StoreKey::as_str).collect::<Vec<_>>(),
                vec!["dir", "label"]
            );
            editable_set_map_value(entry, "dir", format!("/{}", key.as_str()))
        })
        .unwrap();
    assert_eq!(
        editable
            .get("extra")
            .unwrap()
            .get("dir")
            .unwrap()
            .get_folder()
            .unwrap()
            .value(),
        "/extra"
    );

    // Entry-level reset_to_defaults.
    editable
        .edit_entry("extra", |entry| {
            entry.reset_to_defaults();
            Ok(())
        })
        .unwrap();
    assert_eq!(
        editable
            .get("extra")
            .unwrap()
            .get("dir")
            .unwrap()
            .get_folder()
            .unwrap()
            .value(),
        "/default"
    );

    // Remove and clear.
    assert!(editable.remove("extra").is_some());
    assert!(editable.remove("extra").is_none());
    assert_eq!(editable.count(), 1);
    editable.clear();
    assert!(editable.is_empty());

    // Map-level reset_to_default restores default map entries.
    editable.reset_to_default();
    assert_eq!(editable.count(), 1);
    assert!(editable.contains_key("seed"));
    assert_eq!(
        editable
            .get("seed")
            .unwrap()
            .get_string("label")
            .unwrap()
            .value(),
        "initial"
    );
    assert_eq!(
        editable
            .get("seed")
            .unwrap()
            .get("dir")
            .unwrap()
            .get_folder()
            .unwrap()
            .value(),
        "/seed"
    );
}

#[test]
fn test_map_edits_reject_schema_changes_and_roll_back() {
    let definition = MapDefinition::new(
        "Directories",
        vec![
            (
                store_key!("dir"),
                MapItemDefinition::from(FolderDefinition::new_with_default("Directory", true, "/")),
            ),
            (
                store_key!("label"),
                MapItemDefinition::from(StringDefinition::new("Label")),
            ),
        ],
    );
    let mut map = MapFrozen::new(definition).thaw();
    map.create(store_key!("first"));
    map.create(store_key!("second"));
    let before = map.freeze();
    let table = MapItemEditable::Table(
        TableFrozen::new(TableDefinition::new(
            "Table",
            Vec::<(StoreKey, NumberDefinition)>::new(),
        ))
        .thaw(),
    );
    let other_entry = MapEntryFrozen::new(&BTreeMap::new()).thaw();

    assert!(
        map.edit_entry("first", |entry| entry.edit_item("dir", |item| {
            *item = table;
            Ok(())
        }))
        .is_err()
    );
    assert!(
        map.edit_entry("first", |entry| {
            *entry = other_entry.clone();
            Ok(())
        })
        .is_err()
    );
    assert!(
        map.edit_entries(|key, entry| {
            if key.as_str() == "second" {
                *entry = other_entry.clone();
                Ok(())
            } else {
                editable_set_map_value(entry, "dir", "/edited")
            }
        })
        .is_err()
    );
    map.edit_entry("first", |entry| {
        assert!(
            entry
                .edit_items(|key, item| {
                    if key.as_str() == "dir" {
                        item.get_mut_folder().unwrap().set("/edited");
                    } else {
                        *item = MapItemEditable::String(
                            StringFrozen::new(StringDefinition::new("Different label")).thaw(),
                        );
                    }
                    Ok(())
                })
                .is_err()
        );
        Ok(())
    })
    .unwrap();
    assert!(
        map.edit_entry("first", |entry| {
            editable_set_map_value(entry, "dir", "/edited")?;
            editable_set_map_value(entry, "missing", "")
        })
        .is_err()
    );
    assert_eq!(map.freeze(), before);
}

#[test]
fn test_map_item_all_variant_getters_frozen_and_editable() {
    let definition = MapDefinition::new(
        "All",
        vec![
            (
                store_key!("b"),
                MapItemDefinition::from(BooleanDefinition::new_with_default("B", true)),
            ),
            (
                store_key!("c"),
                MapItemDefinition::from(ChoiceDefinition::new_with_default(
                    "C",
                    vec![ChoiceItemDefinition::new(store_key!("one"), "One")],
                    "one",
                )),
            ),
            (
                store_key!("f"),
                MapItemDefinition::from(FileDefinition::new_with_default("F", "*", true, "a.txt")),
            ),
            (
                store_key!("d"),
                MapItemDefinition::from(FolderDefinition::new_with_default("D", true, "/tmp")),
            ),
            (
                store_key!("i"),
                MapItemDefinition::from(IntegerDefinition::new_with_default("I", "42")),
            ),
            (
                store_key!("n"),
                MapItemDefinition::from(NumberDefinition::new_with_default("N", "3.5")),
            ),
            (
                store_key!("nwu"),
                MapItemDefinition::from(NumberWithUnitsDefinition::new_with_default(
                    "NWU",
                    "5",
                    UnitId::Length_Meter,
                )),
            ),
            (
                store_key!("s"),
                MapItemDefinition::from(StringDefinition::new_with_default("S", "hi")),
            ),
            (
                store_key!("t"),
                MapItemDefinition::from(TableDefinition::new(
                    "T",
                    Vec::<(StoreKey, NumberDefinition)>::new(),
                )),
            ),
            (
                store_key!("twu"),
                MapItemDefinition::from(TableWithUnitsDefinition::new(
                    "TWU",
                    Vec::<(StoreKey, NumberWithUnitsDefinition)>::new(),
                )),
            ),
            (
                store_key!("u"),
                MapItemDefinition::from(UnitDefinition::new("U", UnitFamilyId::Length)),
            ),
        ],
    );
    let mut editable_map = MapFrozen::new(definition).thaw();
    editable_map.create(store_key!("row"));
    let entry = editable_map.get("row").unwrap();

    assert!(entry.get("b").unwrap().get_boolean().is_some());
    assert!(entry.get("c").unwrap().get_choice().is_some());
    assert!(entry.get("f").unwrap().get_file().is_some());
    assert!(entry.get("d").unwrap().get_folder().is_some());
    assert!(entry.get("i").unwrap().get_integer().is_some());
    assert!(entry.get("n").unwrap().get_number().is_some());
    assert!(entry.get("nwu").unwrap().get_number_with_units().is_some());
    assert!(entry.get("s").unwrap().get_string().is_some());
    assert!(entry.get("t").unwrap().get_table().is_some());
    assert!(entry.get("twu").unwrap().get_table_with_units().is_some());
    assert!(entry.get("u").unwrap().get_unit().is_some());

    editable_map
        .edit_entry("row", |entry| {
            entry.edit_items(|key, item| {
                assert!(match key.as_str() {
                    "b" => item.get_mut_boolean().is_some(),
                    "c" => item.get_mut_choice().is_some(),
                    "f" => item.get_mut_file().is_some(),
                    "d" => item.get_mut_folder().is_some(),
                    "i" => item.get_mut_integer().is_some(),
                    "n" => item.get_mut_number().is_some(),
                    "nwu" => item.get_mut_number_with_units().is_some(),
                    "s" => item.get_mut_string().is_some(),
                    "t" => item.get_mut_table().is_some(),
                    "twu" => item.get_mut_table_with_units().is_some(),
                    "u" => item.get_mut_unit().is_some(),
                    _ => false,
                });
                Ok(())
            })
        })
        .unwrap();

    let frozen_map = editable_map.freeze();
    let frozen_entry = frozen_map.get("row").unwrap();
    assert_eq!(frozen_entry.count(), 11);
    assert!(!frozen_entry.is_empty());
    assert!(frozen_entry.contains_key("d"));
    assert!(frozen_entry.get("b").unwrap().get_boolean().is_some());
    assert!(frozen_entry.get("c").unwrap().get_choice().is_some());
    assert!(frozen_entry.get("f").unwrap().get_file().is_some());
    assert!(frozen_entry.get("d").unwrap().get_folder().is_some());
    assert!(frozen_entry.get("i").unwrap().get_integer().is_some());
    assert!(frozen_entry.get("n").unwrap().get_number().is_some());
    assert!(
        frozen_entry
            .get("nwu")
            .unwrap()
            .get_number_with_units()
            .is_some()
    );
    assert!(frozen_entry.get("s").unwrap().get_string().is_some());
    assert!(frozen_entry.get("t").unwrap().get_table().is_some());
    assert!(
        frozen_entry
            .get("twu")
            .unwrap()
            .get_table_with_units()
            .is_some()
    );
    assert!(frozen_entry.get("u").unwrap().get_unit().is_some());
}
