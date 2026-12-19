//! Ensures every user-facing built-in registry label has a catalog translation.

use hrafnix_built_in_registry::registry::definitions;
use hrafnix_datastore::compile_time::{ConstraintCompileTime, ItemCompileTime, MapItemCompileTime};
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_translation::generate_translation_map;
use std::collections::BTreeSet;

/// Collects the labels of a map entry, which shares most item kinds with top-level items.
fn collect_map_item_labels(item: &MapItemCompileTime, labels: &mut BTreeSet<&'static str>) {
    match item {
        MapItemCompileTime::Boolean(value) => {
            labels.insert(value.description());
            labels.extend(value.descriptions());
        }
        MapItemCompileTime::Choice(value) => {
            labels.insert(value.description());
            labels.extend(value.descriptions());
        }
        MapItemCompileTime::File(value) => {
            labels.insert(value.description());
        }
        MapItemCompileTime::Folder(value) => {
            labels.insert(value.description());
        }
        MapItemCompileTime::Integer(value) => {
            labels.insert(value.description());
        }
        MapItemCompileTime::Number(value) => {
            labels.insert(value.description());
        }
        MapItemCompileTime::NumberWithUnits(value) => {
            labels.insert(value.description());
        }
        MapItemCompileTime::String(value) => {
            labels.insert(value.description());
        }
        MapItemCompileTime::Table(value) => {
            labels.insert(value.description());
            labels.extend(value.iter().map(|(_, column)| column.description()));
        }
        MapItemCompileTime::TableWithUnits(value) => {
            labels.insert(value.description());
            labels.extend(value.iter().map(|(_, column)| column.description()));
        }
        MapItemCompileTime::Unit(value) => {
            labels.insert(value.description());
        }
    }
}

/// Collects every label of a parameter or variable item, including nested choices and columns.
fn collect_item_labels(item: &ItemCompileTime, labels: &mut BTreeSet<&'static str>) {
    match item {
        ItemCompileTime::Boolean(value) => {
            labels.insert(value.description());
            labels.extend(value.descriptions());
        }
        ItemCompileTime::Choice(value) => {
            labels.insert(value.description());
            labels.extend(value.descriptions());
        }
        ItemCompileTime::File(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::Folder(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::Integer(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::Map(value) => {
            labels.insert(value.description());
            for (_, entry) in value.iter() {
                collect_map_item_labels(entry, labels);
            }
        }
        ItemCompileTime::Number(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::NumberWithUnits(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::String(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::Table(value) => {
            labels.insert(value.description());
            labels.extend(value.iter().map(|(_, column)| column.description()));
        }
        ItemCompileTime::TableWithUnits(value) => {
            labels.insert(value.description());
            labels.extend(value.iter().map(|(_, column)| column.description()));
        }
        ItemCompileTime::Unit(value) => {
            labels.insert(value.description());
        }
        ItemCompileTime::Separator(value) => {
            labels.insert(value.description());
        }
    }
}

#[test]
fn every_builtin_palette_path_has_translated_labels() {
    let map = generate_translation_map(&SharedStringStore::new());
    let keys: BTreeSet<_> = definitions()
        .flat_map(|definition| {
            let (plugin, category) = definition.palette_translation_keys();
            [plugin, category]
        })
        .collect();
    for key in keys {
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            assert!(
                map.get_translation(key.as_str(), language, None)
                    .is_some_and(|label| !label.as_str().is_empty()),
                "missing {language} label for {key}"
            );
        }
    }
}

#[test]
fn atan_palette_path_has_separate_plugin_and_category_labels() {
    use hrafnix_built_in_registry::components::signal::math::atan_v1::DEFINITION;

    let (plugin, category) = DEFINITION.palette_translation_keys();
    assert_eq!(plugin, "palette_plugin_signal");
    assert_eq!(category, "palette_category_math");

    let map = generate_translation_map(&SharedStringStore::new());
    for (key, label) in [(plugin, "Signal"), (category, "Math")] {
        assert!(
            map.get_translation(key.as_str(), "en", None)
                .is_some_and(|value| value.as_str() == label)
        );
    }
}

#[test]
fn component_search_terms_reference_translation_keys() {
    use hrafnix_built_in_registry::components::signal::math::{add_v1, atan_v1};

    let no_search_terms: &[&str] = &[];
    assert_eq!(add_v1::DEFINITION.search_terms(), no_search_terms);
    assert_eq!(
        atan_v1::DEFINITION.search_terms(),
        [
            "palette_search_inverse_tangent",
            "palette_search_trigonometry"
        ]
    );

    let map = generate_translation_map(&SharedStringStore::new());
    for key in definitions().flat_map(|definition| definition.search_terms().iter().copied()) {
        assert!(map.contains_key(key), "unregistered search term: {key}");
    }
}

#[test]
fn every_built_in_label_has_a_translation() {
    let map = generate_translation_map(&SharedStringStore::new());
    let mut missing = BTreeSet::new();

    for definition in definitions() {
        let mut labels = BTreeSet::from([definition.display_name(), definition.description()]);
        if let Some(deprecation) = definition.deprecation() {
            labels.insert(deprecation.reason());
            labels.insert(deprecation.suggested_action());
        }
        labels.extend(
            definition
                .ports()
                .iter()
                .map(hrafnix_built_in_registry::prelude::PortDefinition::display_name),
        );
        for (_, item) in definition.parameters().iter() {
            collect_item_labels(item, &mut labels);
        }
        for (_, item) in definition.variables().iter() {
            collect_item_labels(item, &mut labels);
        }
        missing.extend(
            labels
                .into_iter()
                .filter(|label| !label.is_empty() && !map.contains_key(label)),
        );
    }

    assert!(
        missing.is_empty(),
        "built-in labels missing translations: {missing:#?}"
    );
}

#[test]
fn every_built_in_constraint_message_has_a_translation() {
    let map = generate_translation_map(&SharedStringStore::new());
    let missing: BTreeSet<_> = definitions()
        .flat_map(|definition| definition.constraints().items().iter())
        .map(ConstraintCompileTime::message)
        .filter(|message| !map.contains_key(message))
        .collect();

    assert!(
        missing.is_empty(),
        "built-in constraint messages missing translations: {missing:#?}"
    );
}
