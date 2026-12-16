use hrafnix_datastore::prelude::*;
use hrafnix_units::{UnitFamilyId, UnitId};

const CHOICES: &[ChoiceItemCompileTime] = &[const_choice_item!("one", "One")];
const CHOICE: ChoiceCompileTime = const_choice!("Choice", CHOICES);
const TABLE_COLUMNS: &[(ConstStoreKey, NumberCompileTime)] =
    &[(store_key!("width"), const_number!("Width"))];
const TABLE: TableCompileTime = const_table!("Dimensions", TABLE_COLUMNS);
const UNIT_COLUMNS: &[(ConstStoreKey, NumberWithUnitsCompileTime)] = &[(
    store_key!("length"),
    const_number_with_units!("Length", UnitId::Length_Meter),
)];
const TABLE_WITH_UNITS: TableWithUnitsCompileTime =
    const_table_with_units!("Measurements", UNIT_COLUMNS);

#[test]
fn map_item_compile_time_supports_every_variant() {
    let items = [
        const_map_item!(boolean = const_boolean!("Boolean")),
        const_map_item!(choice = CHOICE),
        const_map_item!(file = const_file!("File", "*", true)),
        const_map_item!(integer = const_integer!("Integer")),
        const_map_item!(number = const_number!("Number")),
        const_map_item!(
            number_with_units = const_number_with_units!("Length", UnitId::Length_Meter)
        ),
        const_map_item!(string = const_string!("String")),
        const_map_item!(table = TABLE),
        const_map_item!(table_with_units = TABLE_WITH_UNITS),
        const_map_item!(unit = const_unit!("Unit", UnitFamilyId::Length)),
    ];

    assert!(matches!(
        items[0].into_definition(),
        MapItemDefinition::Boolean(_)
    ));
    assert!(matches!(
        items[1].into_definition(),
        MapItemDefinition::Choice(_)
    ));
    assert!(matches!(
        items[2].into_definition(),
        MapItemDefinition::File(_)
    ));
    assert!(matches!(
        items[3].into_definition(),
        MapItemDefinition::Integer(_)
    ));
    assert!(matches!(
        items[4].into_definition(),
        MapItemDefinition::Number(_)
    ));
    assert!(matches!(
        items[5].into_definition(),
        MapItemDefinition::NumberWithUnits(_)
    ));
    assert!(matches!(
        items[6].into_definition(),
        MapItemDefinition::String(_)
    ));
    assert!(matches!(
        items[7].into_definition(),
        MapItemDefinition::Table(_)
    ));
    assert!(matches!(
        items[8].into_definition(),
        MapItemDefinition::TableWithUnits(_)
    ));
    assert!(matches!(
        items[9].into_definition(),
        MapItemDefinition::Unit(_)
    ));
}

#[test]
fn map_compile_time_preserves_items_and_order() {
    const ITEMS: &[(ConstStoreKey, MapItemCompileTime)] = &[
        (
            store_key!("name"),
            const_map_item!(string = const_string!("Name")),
        ),
        (store_key!("dimensions"), const_map_item!(table = TABLE)),
    ];
    const MAP: MapCompileTime = const_map!("Shapes", ITEMS);

    assert_eq!(MAP.description(), "Shapes");
    assert_eq!(MAP.items(), ITEMS);
    assert_eq!(MAP.count(), 2);
    assert!(MAP.contains_key("name"));
    assert!(!MAP.contains_key("missing"));
    assert!(MAP.get("dimensions").is_some());
    assert_eq!(MAP.get("missing"), None);
    assert_eq!(
        MAP.keys().map(|key| key.to_string()).collect::<Vec<_>>(),
        ["name", "dimensions"]
    );
    assert_eq!(MAP.iter().count(), 2);
    assert_eq!(
        MAP.into_definition()
            .keys()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["name", "dimensions"]
    );
}

#[test]
fn compile_time_parity_for_boolean_table_and_map_defaults() {
    const CUSTOM_BOOL: BooleanCompileTime = const_boolean!(
        "Mode",
        true_description = "Enabled",
        false_description = "Disabled",
        default = true
    );
    const DEFAULT_ROWS: &[&[&str]] = &[&["1"], &["2"]];
    const TABLE_WITH_DEFAULT: TableCompileTime =
        const_table!("Dims", TABLE_COLUMNS, default = DEFAULT_ROWS);
    const TWU_WITH_DEFAULT: TableWithUnitsCompileTime = const_table_with_units!(
        "Measures",
        UNIT_COLUMNS,
        &[(store_key!("length"), TableColumnRequirement::Increasing)],
        default = DEFAULT_ROWS
    );
    const MAP_ITEMS: &[(ConstStoreKey, MapItemCompileTime)] = &[
        (
            store_key!("dir"),
            const_map_item!(folder = const_folder!("Dir", true, default = "/base")),
        ),
        (store_key!("tbl"), const_map_item!(table = TABLE)),
    ];
    const MAP_DEFAULTS: &[(ConstStoreKey, MapEntryDefaultCompileTime)] = &[(
        store_key!("entry1"),
        &[
            MapItemDefaultCompileTime::scalar("/custom"),
            MapItemDefaultCompileTime::table(DEFAULT_ROWS),
        ],
    )];
    const MAP_WITH_DEFAULTS: MapCompileTime = const_map!("Maps", MAP_ITEMS, default = MAP_DEFAULTS);

    assert_eq!(CUSTOM_BOOL.true_description(), "Enabled");
    assert_eq!(CUSTOM_BOOL.false_description(), "Disabled");
    let bool_def = CUSTOM_BOOL.into_definition();
    assert_eq!(bool_def.true_description_ref(), "Enabled");
    assert_eq!(bool_def.false_description_ref(), "Disabled");
    assert_eq!(bool_def.default_value(), "true");

    assert_eq!(TABLE_WITH_DEFAULT.default_table(), Some(DEFAULT_ROWS));
    assert_eq!(
        TableFrozen::new(TABLE_WITH_DEFAULT.into_definition()).row_count(),
        2
    );

    assert_eq!(TWU_WITH_DEFAULT.default_table(), Some(DEFAULT_ROWS));
    assert_eq!(
        TableWithUnitsFrozen::new(TWU_WITH_DEFAULT.into_definition()).row_count(),
        2
    );

    assert_eq!(MAP_WITH_DEFAULTS.default_map(), Some(MAP_DEFAULTS));
    let frozen_map = MapFrozen::new(MAP_WITH_DEFAULTS.into_definition());
    assert_eq!(frozen_map.count(), 1);
    let entry = frozen_map.get("entry1").unwrap();
    assert_eq!(
        entry.get("dir").unwrap().get_folder().unwrap().value(),
        "/custom"
    );
    assert_eq!(entry.get_table("tbl").unwrap().row_count(), 2);
}
