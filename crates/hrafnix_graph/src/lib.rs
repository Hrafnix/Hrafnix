//! Loads Hrafnix models and their component dependencies into a graph for simulation to use.
//!
//! External callers load and validate files via [`model_file_loader`] or run the full
//! load -> resolve -> flatten -> instantiate pipeline via [`load_simulation_model`].
//! Intermediate tree and flattening representations are crate-private:
//!
//! ```compile_fail
//! use hrafnix_graph::model_tree;
//! ```
//!
//! ```compile_fail
//! use hrafnix_graph::model_tree_flattened;
//! ```

use camino::Utf8Path;
use hrafnix_datastore::definition::ParameterObjectDefinition;
use hrafnix_datastore::editable::{ItemEditable, MapItemEditable, ParameterObjectEditable};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_files::cache::FileCache;
use hrafnix_files::data::parameter_override::ParameterOverrideValue;
use hrafnix_keys::{ParameterKey, StoreKey, is_valid_unit_key};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_simulation_types::SimulationModel;
use hrafnix_validation::file_level_validation::FileValidationMode;
use std::collections::BTreeMap;

/// Shared component-source diagnostics.
mod diagnostics;
/// Loads a model and the local component files it references, directly or indirectly.
pub mod model_file_loader;
/// Resolved model-tree snapshots with nested built-in and user components.
mod model_tree;
/// Builds a resolved [`model_tree::Model`] from loaded model files.
mod model_tree_builder;
/// Flattened model snapshots containing evaluated built-in components and shared simulation nodes.
mod model_tree_flattened;
/// Flattens a resolved [`model_tree::Model`] into a [`model_tree_flattened::Model`].
mod model_tree_flattener;
/// Builds a [`SimulationModel`] from a [`model_tree_flattened::Model`].
mod simulation_model_builder;
#[cfg(test)]
#[allow(clippy::indexing_slicing)]
#[path = "../tests/common/mod.rs"]
mod test_common;

use model_file_loader::{ModelFileLoader, ModelFiles};

/// Formats a finite `f64` as a Hrafnix float literal (always including a decimal point or exponent).
fn format_number_literal(
    key: &str,
    value: f64,
) -> Result<String, hrafnix_message::message::Message> {
    if !value.is_finite() {
        return Err(invalid_override_value_error(key));
    }
    let text = value.to_string();
    if text.contains(['.', 'e', 'E']) {
        Ok(text)
    } else {
        Ok(format!("{text}.0"))
    }
}

/// Validates that a unit override is a bare [`UnitKey`](hrafnix_keys::UnitKey) identifier rather
/// than an arbitrary expression.
fn validate_unit_key<'a>(
    key: &str,
    unit: &'a str,
) -> Result<&'a str, hrafnix_message::message::Message> {
    if !is_valid_unit_key(unit) {
        return Err(invalid_override_value_error(key));
    }
    Ok(unit)
}

/// Validates that a choice override is a bare [`StoreKey`] identifier rather than an arbitrary
/// expression.
fn validate_choice_key<'a>(
    key: &str,
    choice: &'a str,
) -> Result<&'a str, hrafnix_message::message::Message> {
    if StoreKey::new(choice.into()).is_err() {
        return Err(invalid_override_value_error(key));
    }
    Ok(choice)
}

/// Builds a localized unknown-parameter error for parameter override `key`.
fn unknown_override_key_error(key: &str) -> hrafnix_message::message::Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_parameter_override_unknown",
    )
    .with_param("key", key)
    .build()
}

/// Formats an `i64` as a Hrafnix integer expression (`i64::MIN` cannot be written as a single
/// negated literal because the parser parses `9223372036854775808` as a float).
fn format_integer_literal(value: i64) -> String {
    if value == i64::MIN {
        format!("{} - 1", i64::MIN + 1)
    } else {
        value.to_string()
    }
}

/// Builds a localized invalid-value error for parameter override `key`.
fn invalid_override_value_error(key: &str) -> hrafnix_message::message::Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_parameter_override_invalid_value",
    )
    .with_param("key", key)
    .build()
}

/// Formats a string/path override as a Hrafnix quoted string literal, rejecting characters
/// outside the expression lexer's string literal grammar or boundary whitespace that the lexer
/// silently trims.
fn format_string_literal(
    key: &str,
    value: &str,
) -> Result<String, hrafnix_message::message::Message> {
    if value != value.trim()
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ' '))
    {
        return Err(invalid_override_value_error(key));
    }
    Ok(format!("\"{value}\""))
}

/// Validates that every row in `rows` has exactly `column_count` values and converts them to
/// Hrafnix float literal strings.
fn format_table_rows(
    key: &str,
    rows: &[Vec<f64>],
    column_count: usize,
) -> Result<Vec<Vec<String>>, hrafnix_message::message::Message> {
    let mut string_rows = Vec::with_capacity(rows.len());
    for row in rows {
        if row.len() != column_count {
            return Err(invalid_override_value_error(key));
        }
        let mut string_row = Vec::with_capacity(row.len());
        for &cell in row {
            string_row.push(format_number_literal(key, cell)?);
        }
        string_rows.push(string_row);
    }
    Ok(string_rows)
}

/// Applies one sparse override value to a single field inside a map entry.
fn apply_map_item_override(
    field_key: &str,
    item: &mut MapItemEditable,
    value: &ParameterOverrideValue,
) -> Result<(), hrafnix_message::message::Message> {
    match (item, value) {
        (MapItemEditable::Boolean(e), ParameterOverrideValue::Boolean(b)) => {
            e.set(if *b { "true" } else { "false" });
            Ok(())
        }
        (MapItemEditable::Integer(e), ParameterOverrideValue::Integer(i)) => {
            e.set(format_integer_literal(*i));
            Ok(())
        }
        (MapItemEditable::Number(e), ParameterOverrideValue::Number(n)) => {
            e.set(format_number_literal(field_key, *n)?);
            Ok(())
        }
        (MapItemEditable::Number(e), ParameterOverrideValue::Integer(i)) => {
            e.set(format!("{i}.0"));
            Ok(())
        }
        (
            MapItemEditable::NumberWithUnits(e),
            ParameterOverrideValue::NumberWithUnits { value, unit },
        ) => {
            let unit = validate_unit_key(field_key, unit)?;
            e.set(format_number_literal(field_key, *value)?);
            e.set_units(unit);
            Ok(())
        }
        (MapItemEditable::NumberWithUnits(e), ParameterOverrideValue::Number(n)) => {
            e.set(format_number_literal(field_key, *n)?);
            Ok(())
        }
        (MapItemEditable::NumberWithUnits(e), ParameterOverrideValue::Integer(i)) => {
            e.set(format!("{i}.0"));
            Ok(())
        }
        (MapItemEditable::String(e), ParameterOverrideValue::String(s)) => {
            e.set(format_string_literal(field_key, s)?);
            Ok(())
        }
        (MapItemEditable::Choice(e), ParameterOverrideValue::String(s)) => {
            e.set(validate_choice_key(field_key, s)?);
            Ok(())
        }
        (MapItemEditable::File(e), ParameterOverrideValue::String(s)) => {
            e.set(format_string_literal(field_key, s)?);
            Ok(())
        }
        (MapItemEditable::Folder(e), ParameterOverrideValue::String(s)) => {
            e.set(format_string_literal(field_key, s)?);
            Ok(())
        }
        (MapItemEditable::Unit(e), ParameterOverrideValue::String(s)) => {
            e.set(validate_unit_key(field_key, s)?);
            Ok(())
        }
        (MapItemEditable::Table(e), ParameterOverrideValue::Table(rows)) => {
            let string_rows = format_table_rows(field_key, rows, e.column_count())?;
            e.set_rows(string_rows);
            Ok(())
        }
        (MapItemEditable::TableWithUnits(e), ParameterOverrideValue::Table(rows)) => {
            let string_rows = format_table_rows(field_key, rows, e.column_count())?;
            e.set_rows(string_rows);
            Ok(())
        }
        (
            MapItemEditable::TableWithUnits(e),
            ParameterOverrideValue::TableWithUnits { values, units },
        ) => {
            if units.len() != e.column_count() {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_table_unit_count_mismatch",
                )
                .with_param("units", units.len().to_string())
                .with_param("columns", e.column_count().to_string())
                .build());
            }
            for unit in units {
                validate_unit_key(field_key, unit)?;
            }
            let string_rows = format_table_rows(field_key, values, e.column_count())?;
            e.set_rows(string_rows);
            for (index, unit) in units.iter().enumerate() {
                e.set_unit_by_index(index, unit.as_str())?;
            }
            Ok(())
        }
        _ => Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "files_parameter_override_type_mismatch",
        )
        .with_param("key", field_key)
        .build()),
    }
}

/// Applies sparse model-parameter overrides onto `definition`, producing a frozen parameter
/// object ready for expression and constraint evaluation.
///
/// # Errors
///
/// Returns collected diagnostics if any key is unknown or any value does not match the
/// parameter's declared datastore type.
pub fn apply_model_parameter_overrides(
    definition: &ParameterObjectDefinition,
    overrides: &BTreeMap<ParameterKey, ParameterOverrideValue>,
) -> Result<ParameterObjectFrozen, MessageCollector> {
    let mut diagnostics = MessageCollector::new();
    let default_frozen = ParameterObjectFrozen::new(definition.clone());
    if overrides.is_empty() {
        return Ok(default_frozen);
    }

    let mut editable = ParameterObjectEditable::new_from_frozen(&default_frozen);
    for (key, value) in overrides {
        if !editable.contains_key(key.as_str()) {
            diagnostics.push(unknown_override_key_error(key.as_str()));
            continue;
        }
        let key_str = key.as_str().to_owned();
        let edit_result = editable.edit_item(&key_str, |item| match (item, value) {
            (ItemEditable::Boolean(e), ParameterOverrideValue::Boolean(b)) => {
                e.set(if *b { "true" } else { "false" });
                Ok(())
            }
            (ItemEditable::Integer(e), ParameterOverrideValue::Integer(i)) => {
                e.set(format_integer_literal(*i));
                Ok(())
            }
            (ItemEditable::Number(e), ParameterOverrideValue::Number(n)) => {
                e.set(format_number_literal(&key_str, *n)?);
                Ok(())
            }
            (ItemEditable::Number(e), ParameterOverrideValue::Integer(i)) => {
                e.set(format!("{i}.0"));
                Ok(())
            }
            (
                ItemEditable::NumberWithUnits(e),
                ParameterOverrideValue::NumberWithUnits { value, unit },
            ) => {
                let unit = validate_unit_key(&key_str, unit)?;
                e.set(format_number_literal(&key_str, *value)?);
                e.set_units(unit);
                Ok(())
            }
            (ItemEditable::NumberWithUnits(e), ParameterOverrideValue::Number(n)) => {
                e.set(format_number_literal(&key_str, *n)?);
                Ok(())
            }
            (ItemEditable::NumberWithUnits(e), ParameterOverrideValue::Integer(i)) => {
                e.set(format!("{i}.0"));
                Ok(())
            }
            (ItemEditable::String(e), ParameterOverrideValue::String(s)) => {
                e.set(format_string_literal(&key_str, s)?);
                Ok(())
            }
            (ItemEditable::Choice(e), ParameterOverrideValue::String(s)) => {
                e.set(validate_choice_key(&key_str, s)?);
                Ok(())
            }
            (ItemEditable::File(e), ParameterOverrideValue::String(s)) => {
                e.set(format_string_literal(&key_str, s)?);
                Ok(())
            }
            (ItemEditable::Folder(e), ParameterOverrideValue::String(s)) => {
                e.set(format_string_literal(&key_str, s)?);
                Ok(())
            }
            (ItemEditable::Unit(e), ParameterOverrideValue::String(s)) => {
                e.set(validate_unit_key(&key_str, s)?);
                Ok(())
            }
            (ItemEditable::Table(e), ParameterOverrideValue::Table(rows)) => {
                let string_rows = format_table_rows(&key_str, rows, e.column_count())?;
                e.set_rows(string_rows);
                Ok(())
            }
            (ItemEditable::TableWithUnits(e), ParameterOverrideValue::Table(rows)) => {
                let string_rows = format_table_rows(&key_str, rows, e.column_count())?;
                e.set_rows(string_rows);
                Ok(())
            }
            (
                ItemEditable::TableWithUnits(e),
                ParameterOverrideValue::TableWithUnits { values, units },
            ) => {
                if units.len() != e.column_count() {
                    return Err(MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_table_unit_count_mismatch",
                    )
                    .with_param("units", units.len().to_string())
                    .with_param("columns", e.column_count().to_string())
                    .build());
                }
                for unit in units {
                    validate_unit_key(&key_str, unit)?;
                }
                let string_rows = format_table_rows(&key_str, values, e.column_count())?;
                e.set_rows(string_rows);
                for (index, unit) in units.iter().enumerate() {
                    e.set_unit_by_index(index, unit.as_str())?;
                }
                Ok(())
            }
            (ItemEditable::Map(map_edit), ParameterOverrideValue::Map(entries)) => {
                for (entry_key_str, fields) in entries {
                    let entry_key = StoreKey::new(entry_key_str.as_str().into())?;
                    if !map_edit.contains_key(entry_key.as_str()) {
                        map_edit.create(entry_key.clone());
                    }
                    map_edit.edit_entry(entry_key.as_str(), |entry| {
                        for (field_key, field_val) in fields {
                            if !entry.contains_key(field_key) {
                                return Err(unknown_override_key_error(field_key));
                            }
                            entry.edit_item(field_key, |map_item| {
                                apply_map_item_override(field_key, map_item, field_val)
                            })?;
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            }
            _ => Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_parameter_override_type_mismatch",
            )
            .with_param("key", key_str.as_str())
            .build()),
        });
        if let Err(err) = edit_result {
            diagnostics.push(err);
        }
    }

    if diagnostics.has_errors() {
        Err(diagnostics)
    } else {
        Ok(editable.freeze())
    }
}

/// Loads a model file and its transitive local component dependencies from `root_path`,
/// verifies file structure and component sources, resolves and flattens the component graph,
/// and builds an executable [`SimulationModel`].
///
/// `model_file` is the model filename under `models/` (for example, `"example.hxm"`).
///
/// Returns `(Some(model), diagnostics)` when construction succeeds (preserving any
/// non-fatal warnings in `diagnostics`), or `(None, diagnostics)` on any file-load,
/// structure-validation, tree-building, flattening, or component-factory error.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
#[must_use]
pub fn load_simulation_model(
    file_cache: FileCache,
    root_path: &Utf8Path,
    model_file: &Utf8Path,
) -> (Option<SimulationModel>, MessageCollector) {
    load_simulation_model_with_parameters(file_cache, root_path, model_file, &BTreeMap::new())
}

/// Loads a model file with sparse model-level parameter overrides (leaving globals untouched)
/// and builds an executable [`SimulationModel`].
#[must_use]
pub fn load_simulation_model_with_parameters(
    file_cache: FileCache,
    root_path: &Utf8Path,
    model_file: &Utf8Path,
    parameter_overrides: &BTreeMap<ParameterKey, ParameterOverrideValue>,
) -> (Option<SimulationModel>, MessageCollector) {
    let (loaded, diagnostics) = load_simulation_model_with_parameters_and_files(
        file_cache,
        root_path,
        model_file,
        parameter_overrides,
    );
    (loaded.map(|(model, _files)| model), diagnostics)
}

/// Loads a model file and its transitive local component dependencies from `root_path` and
/// returns both the executable [`SimulationModel`] and the loaded [`ModelFiles`] descriptor.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
#[must_use]
pub fn load_simulation_model_with_files(
    file_cache: FileCache,
    root_path: &Utf8Path,
    model_file: &Utf8Path,
) -> (Option<(SimulationModel, ModelFiles)>, MessageCollector) {
    load_simulation_model_with_parameters_and_files(
        file_cache,
        root_path,
        model_file,
        &BTreeMap::new(),
    )
}

/// Loads a model file with sparse parameter overrides and returns both the executable
/// [`SimulationModel`] and the loaded [`ModelFiles`] descriptor.
#[must_use]
pub fn load_simulation_model_with_parameters_and_files(
    file_cache: FileCache,
    root_path: &Utf8Path,
    model_file: &Utf8Path,
    parameter_overrides: &BTreeMap<ParameterKey, ParameterOverrideValue>,
) -> (Option<(SimulationModel, ModelFiles)>, MessageCollector) {
    let mut diagnostics = MessageCollector::new();
    match file_cache.read_project_file(root_path) {
        Ok(project) => {
            if let Err(errors) = project.file().validate() {
                diagnostics.extend(errors);
                return (None, diagnostics);
            }
        }
        Err(error) => {
            diagnostics.push(error);
            return (None, diagnostics);
        }
    }

    let loader = ModelFileLoader::new(file_cache);
    let model_files = match loader.load_model(root_path, model_file) {
        Ok(files) => files,
        Err(error) => {
            diagnostics.push(error);
            return (None, diagnostics);
        }
    };

    let validation_diagnostics = model_files.validate_with_mode(FileValidationMode::Structure);
    diagnostics.extend(validation_diagnostics);
    if diagnostics.has_errors() {
        return (None, diagnostics);
    }

    let model_tree = match model_tree_builder::generate_model_tree(&model_files) {
        Ok(tree) => tree,
        Err(errors) => {
            diagnostics.extend(errors);
            return (None, diagnostics);
        }
    };

    let overridden_parameters = if parameter_overrides.is_empty() {
        None
    } else {
        match apply_model_parameter_overrides(
            model_tree.parameter_definition(),
            parameter_overrides,
        ) {
            Ok(frozen) => Some(frozen),
            Err(errors) => {
                diagnostics.extend(errors);
                return (None, diagnostics);
            }
        }
    };

    let (flattened, flatten_messages) = model_tree_flattener::flatten_model_tree_with_parameters(
        &model_tree,
        overridden_parameters.as_ref(),
    );
    diagnostics.extend(flatten_messages);
    let Some(flattened) = flattened else {
        return (None, diagnostics);
    };

    match simulation_model_builder::build_simulation_model(&flattened) {
        Ok(simulation_model) => (Some((simulation_model, model_files)), diagnostics),
        Err(errors) => {
            diagnostics.extend(errors);
            (None, diagnostics)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use hrafnix_datastore::definition::{
        ChoiceDefinition, ChoiceItemDefinition, ConstraintObjectDefinition, FileDefinition,
        FolderDefinition, IntegerDefinition, MapDefinition, MapItemDefinition, NumberDefinition,
        NumberWithUnitsDefinition, StringDefinition, TableDefinition, TableWithUnitsDefinition,
        UnitDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::GlobalObjectFrozen;
    use hrafnix_expression_engine::ComputedItem;
    use hrafnix_model_settings::model_global_settings_definition;
    use hrafnix_units::{UnitFamilyId, UnitId};
    use hrafnix_validation::expression_validation::verify_model_document_expressions_with_parameters;

    #[test]
    fn apply_model_parameter_overrides_handles_i64_min_in_scalars_and_maps() {
        let map_def = MapDefinition::new(
            "Entries",
            vec![(
                StoreKey::new("limit".into()).unwrap(),
                IntegerDefinition::new_with_default("Limit", "0"),
            )],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(
                ParameterKey::new("p_count".into()).unwrap(),
                IntegerDefinition::new_with_default("Count", "0"),
            )
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .finish();

        let mut map_fields = BTreeMap::new();
        map_fields.insert(
            "limit".to_owned(),
            ParameterOverrideValue::Integer(i64::MIN),
        );
        let mut map_entries = BTreeMap::new();
        map_entries.insert("first".to_owned(), map_fields);

        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_count".into()).unwrap(),
            ParameterOverrideValue::Integer(i64::MIN),
        );
        overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(map_entries),
        );

        let frozen = apply_model_parameter_overrides(&definition, &overrides).unwrap();
        let globals = GlobalObjectFrozen::new(model_global_settings_definition());
        let mut diagnostics = MessageCollector::new();
        let (_engine, computed_params, _computed_vars) =
            verify_model_document_expressions_with_parameters(
                &frozen,
                &VariableObjectDefinition::default(),
                &ConstraintObjectDefinition::default(),
                &globals,
                &mut diagnostics,
            )
            .expect("i64::MIN overrides should evaluate cleanly");
        assert!(
            !diagnostics.has_errors(),
            "unexpected diagnostics: {diagnostics:?}"
        );

        assert_eq!(
            computed_params.get("p_count"),
            Some(&ComputedItem::Integer(i64::MIN))
        );
        assert_eq!(
            computed_params.get("p_entries[first][limit]"),
            Some(&ComputedItem::Integer(i64::MIN))
        );
    }

    #[test]
    fn apply_model_parameter_overrides_rejects_fewer_table_units_than_columns() {
        let table_def = TableWithUnitsDefinition::new(
            "Curve",
            vec![
                (
                    StoreKey::new("x".into()).unwrap(),
                    NumberWithUnitsDefinition::new("X", UnitId::Length_Meter),
                ),
                (
                    StoreKey::new("y".into()).unwrap(),
                    NumberWithUnitsDefinition::new("Y", UnitId::Area_SquareMeter),
                ),
            ],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(ParameterKey::new("p_curve".into()).unwrap(), table_def)
            .finish();

        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_curve".into()).unwrap(),
            ParameterOverrideValue::TableWithUnits {
                values: vec![vec![1.0, 2.0]],
                units: vec!["u_length_meter".to_owned()],
            },
        );

        let err = apply_model_parameter_overrides(&definition, &overrides).unwrap_err();
        assert!(
            err.iter()
                .any(|m| m.translate_data().message_key() == "files_table_unit_count_mismatch"),
            "expected files_table_unit_count_mismatch, got: {err:?}"
        );
    }

    #[test]
    fn apply_model_parameter_overrides_quotes_string_and_path_literals_and_rejects_invalid_chars() {
        let map_def = MapDefinition::new(
            "Entries",
            vec![
                (
                    StoreKey::new("label".into()).unwrap(),
                    MapItemDefinition::from(StringDefinition::new("Label")),
                ),
                (
                    StoreKey::new("input".into()).unwrap(),
                    MapItemDefinition::from(FileDefinition::new("Input", ".csv", true)),
                ),
                (
                    StoreKey::new("out_dir".into()).unwrap(),
                    MapItemDefinition::from(FolderDefinition::new("OutDir", false)),
                ),
            ],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(
                ParameterKey::new("p_label".into()).unwrap(),
                StringDefinition::new("Label"),
            )
            .with(
                ParameterKey::new("p_file".into()).unwrap(),
                FileDefinition::new("Input", ".csv", true),
            )
            .with(
                ParameterKey::new("p_folder".into()).unwrap(),
                FolderDefinition::new("Output", false),
            )
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .finish();

        let mut map_fields = BTreeMap::new();
        map_fields.insert(
            "label".to_owned(),
            ParameterOverrideValue::String("hello".to_owned()),
        );
        map_fields.insert(
            "input".to_owned(),
            ParameterOverrideValue::String("data/input.csv".to_owned()),
        );
        map_fields.insert(
            "out_dir".to_owned(),
            ParameterOverrideValue::String("data/out-dir".to_owned()),
        );
        let mut map_entries = BTreeMap::new();
        map_entries.insert("first".to_owned(), map_fields);

        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_label".into()).unwrap(),
            ParameterOverrideValue::String("hello".to_owned()),
        );
        overrides.insert(
            ParameterKey::new("p_file".into()).unwrap(),
            ParameterOverrideValue::String("data/input.csv".to_owned()),
        );
        overrides.insert(
            ParameterKey::new("p_folder".into()).unwrap(),
            ParameterOverrideValue::String("data/out-dir".to_owned()),
        );
        overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(map_entries),
        );

        let frozen = apply_model_parameter_overrides(&definition, &overrides).unwrap();
        let globals = GlobalObjectFrozen::new(model_global_settings_definition());
        let mut diagnostics = MessageCollector::new();
        let (_engine, computed_params, _computed_vars) =
            verify_model_document_expressions_with_parameters(
                &frozen,
                &VariableObjectDefinition::default(),
                &ConstraintObjectDefinition::default(),
                &globals,
                &mut diagnostics,
            )
            .expect("string and path overrides should evaluate cleanly");
        assert!(
            !diagnostics.has_errors(),
            "unexpected diagnostics: {diagnostics:?}"
        );
        assert_eq!(
            computed_params.get("p_label"),
            Some(&ComputedItem::String("hello".into()))
        );
        assert_eq!(
            computed_params.get("p_file"),
            Some(&ComputedItem::Path("data/input.csv".into()))
        );
        assert_eq!(
            computed_params.get("p_folder"),
            Some(&ComputedItem::Path("data/out-dir".into()))
        );
        assert_eq!(
            computed_params.get("p_entries[first][label]"),
            Some(&ComputedItem::String("hello".into()))
        );
        assert_eq!(
            computed_params.get("p_entries[first][input]"),
            Some(&ComputedItem::Path("data/input.csv".into()))
        );
        assert_eq!(
            computed_params.get("p_entries[first][out_dir]"),
            Some(&ComputedItem::Path("data/out-dir".into()))
        );

        for invalid in ["bad\"quote", " input.csv", "input.csv ", " input.csv ", " "] {
            let mut bad_overrides = BTreeMap::new();
            bad_overrides.insert(
                ParameterKey::new("p_label".into()).unwrap(),
                ParameterOverrideValue::String(invalid.to_owned()),
            );
            let err = apply_model_parameter_overrides(&definition, &bad_overrides).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for {invalid:?}, got: {err:?}"
            );
        }
    }

    #[test]
    fn apply_model_parameter_overrides_rejects_mismatched_table_row_widths() {
        let table_def = TableDefinition::new(
            "Plain",
            vec![(
                StoreKey::new("x".into()).unwrap(),
                NumberDefinition::new("X"),
            )],
        );
        let unit_table_def = TableWithUnitsDefinition::new(
            "Curve",
            vec![(
                StoreKey::new("x".into()).unwrap(),
                NumberWithUnitsDefinition::new("X", UnitId::Length_Meter),
            )],
        );
        let map_def = MapDefinition::new(
            "Entries",
            vec![(StoreKey::new("tbl".into()).unwrap(), table_def.clone())],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(ParameterKey::new("p_table".into()).unwrap(), table_def)
            .with(ParameterKey::new("p_curve".into()).unwrap(), unit_table_def)
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .finish();

        let mut plain_overrides = BTreeMap::new();
        plain_overrides.insert(
            ParameterKey::new("p_table".into()).unwrap(),
            ParameterOverrideValue::Table(vec![vec![1.0, 2.0]]),
        );
        let err = apply_model_parameter_overrides(&definition, &plain_overrides).unwrap_err();
        assert!(
            err.iter().any(|m| {
                m.translate_data().message_key() == "files_parameter_override_invalid_value"
            }),
            "expected files_parameter_override_invalid_value for Table, got: {err:?}"
        );

        let mut unit_overrides = BTreeMap::new();
        unit_overrides.insert(
            ParameterKey::new("p_curve".into()).unwrap(),
            ParameterOverrideValue::TableWithUnits {
                values: vec![vec![1.0, 2.0]],
                units: vec!["u_length_meter".to_owned()],
            },
        );
        let err = apply_model_parameter_overrides(&definition, &unit_overrides).unwrap_err();
        assert!(
            err.iter().any(|m| {
                m.translate_data().message_key() == "files_parameter_override_invalid_value"
            }),
            "expected files_parameter_override_invalid_value for TableWithUnits, got: {err:?}"
        );

        let mut map_fields = BTreeMap::new();
        map_fields.insert(
            "tbl".to_owned(),
            ParameterOverrideValue::Table(vec![vec![1.0, 2.0]]),
        );
        let mut map_entries = BTreeMap::new();
        map_entries.insert("first".to_owned(), map_fields);
        let mut map_overrides = BTreeMap::new();
        map_overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(map_entries),
        );
        let err = apply_model_parameter_overrides(&definition, &map_overrides).unwrap_err();
        assert!(
            err.iter().any(|m| {
                m.translate_data().message_key() == "files_parameter_override_invalid_value"
            }),
            "expected files_parameter_override_invalid_value for map Table, got: {err:?}"
        );
    }

    #[test]
    fn apply_model_parameter_overrides_rejects_non_finite_floats_and_empty_units() {
        let definition = ParameterObjectDefinition::builder()
            .with(
                ParameterKey::new("p_gain".into()).unwrap(),
                NumberDefinition::new("Gain"),
            )
            .with(
                ParameterKey::new("p_len".into()).unwrap(),
                NumberWithUnitsDefinition::new("Length", UnitId::Length_Meter),
            )
            .with(
                ParameterKey::new("p_curve".into()).unwrap(),
                TableWithUnitsDefinition::new(
                    "Curve",
                    vec![(
                        StoreKey::new("x".into()).unwrap(),
                        NumberWithUnitsDefinition::new("X", UnitId::Length_Meter),
                    )],
                ),
            )
            .finish();

        for (key, value) in [
            ("p_gain", ParameterOverrideValue::Number(f64::NAN)),
            ("p_gain", ParameterOverrideValue::Number(f64::INFINITY)),
            (
                "p_len",
                ParameterOverrideValue::NumberWithUnits {
                    value: 1.0,
                    unit: "  ".to_owned(),
                },
            ),
            (
                "p_curve",
                ParameterOverrideValue::TableWithUnits {
                    values: vec![vec![f64::NEG_INFINITY]],
                    units: vec!["u_length_meter".to_owned()],
                },
            ),
            (
                "p_curve",
                ParameterOverrideValue::TableWithUnits {
                    values: vec![vec![1.0]],
                    units: vec![String::new()],
                },
            ),
        ] {
            let mut overrides = BTreeMap::new();
            overrides.insert(ParameterKey::new(key.into()).unwrap(), value);
            let err = apply_model_parameter_overrides(&definition, &overrides).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for {key}, got: {err:?}"
            );
        }
    }

    #[test]
    fn apply_model_parameter_overrides_reports_unknown_map_field_key() {
        let map_def = MapDefinition::new(
            "Entries",
            vec![(
                StoreKey::new("gain".into()).unwrap(),
                NumberDefinition::new("Gain"),
            )],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .finish();

        let mut fields = BTreeMap::new();
        fields.insert(
            "missing_field".to_owned(),
            ParameterOverrideValue::Number(1.0),
        );
        let mut entries = BTreeMap::new();
        entries.insert("first".to_owned(), fields);
        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(entries),
        );

        let err = apply_model_parameter_overrides(&definition, &overrides).unwrap_err();
        let unknown = err
            .iter()
            .find(|m| m.translate_data().message_key() == "files_parameter_override_unknown")
            .unwrap_or_else(|| panic!("expected files_parameter_override_unknown, got: {err:?}"));
        assert_eq!(
            unknown.translate_data().message_params().get("key"),
            Some(&"missing_field".into())
        );
    }

    #[test]
    fn apply_model_parameter_overrides_allows_unitless_table_for_table_with_units() {
        let unit_table_def = TableWithUnitsDefinition::new(
            "Curve",
            vec![(
                StoreKey::new("x".into()).unwrap(),
                NumberWithUnitsDefinition::new("X", UnitId::Length_Meter),
            )],
        );
        let map_def = MapDefinition::new(
            "Entries",
            vec![(
                StoreKey::new("curve".into()).unwrap(),
                unit_table_def.clone(),
            )],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(ParameterKey::new("p_curve".into()).unwrap(), unit_table_def)
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .finish();

        let mut map_fields = BTreeMap::new();
        map_fields.insert(
            "curve".to_owned(),
            ParameterOverrideValue::Table(vec![vec![3.5]]),
        );
        let mut map_entries = BTreeMap::new();
        map_entries.insert("first".to_owned(), map_fields);

        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_curve".into()).unwrap(),
            ParameterOverrideValue::Table(vec![vec![2.5]]),
        );
        overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(map_entries),
        );

        let frozen = apply_model_parameter_overrides(&definition, &overrides).unwrap();
        let globals = GlobalObjectFrozen::new(model_global_settings_definition());
        let mut diagnostics = MessageCollector::new();
        let (_engine, _computed_params, _computed_vars) =
            verify_model_document_expressions_with_parameters(
                &frozen,
                &VariableObjectDefinition::default(),
                &ConstraintObjectDefinition::default(),
                &globals,
                &mut diagnostics,
            )
            .expect("unitless table override for TableWithUnits should evaluate cleanly");
        assert!(
            !diagnostics.has_errors(),
            "unexpected diagnostics: {diagnostics:?}"
        );
    }

    #[test]
    fn apply_model_parameter_overrides_validates_choice_keys_as_store_keys() {
        let choice_def = ChoiceDefinition::new(
            "Mode",
            vec![
                ChoiceItemDefinition::new(StoreKey::new("slow".into()).unwrap(), "Slow"),
                ChoiceItemDefinition::new(StoreKey::new("fast".into()).unwrap(), "Fast"),
            ],
        );
        let map_def = MapDefinition::new(
            "Entries",
            vec![(StoreKey::new("mode".into()).unwrap(), choice_def.clone())],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(ParameterKey::new("p_mode".into()).unwrap(), choice_def)
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .finish();

        let mut map_fields = BTreeMap::new();
        map_fields.insert(
            "mode".to_owned(),
            ParameterOverrideValue::String("fast".to_owned()),
        );
        let mut map_entries = BTreeMap::new();
        map_entries.insert("first".to_owned(), map_fields);

        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_mode".into()).unwrap(),
            ParameterOverrideValue::String("slow".to_owned()),
        );
        overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(map_entries),
        );

        let frozen = apply_model_parameter_overrides(&definition, &overrides).unwrap();
        let globals = GlobalObjectFrozen::new(model_global_settings_definition());
        let mut diagnostics = MessageCollector::new();
        let (_engine, computed_params, _computed_vars) =
            verify_model_document_expressions_with_parameters(
                &frozen,
                &VariableObjectDefinition::default(),
                &ConstraintObjectDefinition::default(),
                &globals,
                &mut diagnostics,
            )
            .expect("valid choice overrides should evaluate cleanly");
        assert!(
            !diagnostics.has_errors(),
            "unexpected diagnostics: {diagnostics:?}"
        );
        assert_eq!(
            computed_params.get("p_mode"),
            Some(&ComputedItem::Identifier("slow".into()))
        );
        assert_eq!(
            computed_params.get("p_entries[first][mode]"),
            Some(&ComputedItem::Identifier("fast".into()))
        );

        for invalid in ["", "\"fast\"", "if(true, \"fast\", \"slow\")"] {
            let mut bad_top = BTreeMap::new();
            bad_top.insert(
                ParameterKey::new("p_mode".into()).unwrap(),
                ParameterOverrideValue::String(invalid.to_owned()),
            );
            let err = apply_model_parameter_overrides(&definition, &bad_top).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for top-level choice '{invalid}', got: {err:?}"
            );

            let mut bad_map_fields = BTreeMap::new();
            bad_map_fields.insert(
                "mode".to_owned(),
                ParameterOverrideValue::String(invalid.to_owned()),
            );
            let mut bad_map_entries = BTreeMap::new();
            bad_map_entries.insert("first".to_owned(), bad_map_fields);
            let mut bad_map = BTreeMap::new();
            bad_map.insert(
                ParameterKey::new("p_entries".into()).unwrap(),
                ParameterOverrideValue::Map(bad_map_entries),
            );
            let err = apply_model_parameter_overrides(&definition, &bad_map).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for map choice '{invalid}', got: {err:?}"
            );
        }
    }

    #[test]
    fn apply_model_parameter_overrides_validates_unit_keys() {
        let unit_def = UnitDefinition::new("Length unit", UnitFamilyId::Length);
        let map_def = MapDefinition::new(
            "Entries",
            vec![(StoreKey::new("unit".into()).unwrap(), unit_def.clone())],
        );
        let definition = ParameterObjectDefinition::builder()
            .with(ParameterKey::new("p_unit".into()).unwrap(), unit_def)
            .with(ParameterKey::new("p_entries".into()).unwrap(), map_def)
            .with(
                ParameterKey::new("p_length".into()).unwrap(),
                NumberWithUnitsDefinition::new("Length", UnitId::Length_Meter),
            )
            .with(
                ParameterKey::new("p_table".into()).unwrap(),
                TableWithUnitsDefinition::new(
                    "Table",
                    vec![(
                        StoreKey::new("x".into()).unwrap(),
                        NumberWithUnitsDefinition::new("X", UnitId::Length_Meter),
                    )],
                ),
            )
            .finish();

        let mut map_fields = BTreeMap::new();
        map_fields.insert(
            "unit".to_owned(),
            ParameterOverrideValue::String("u_length_foot".to_owned()),
        );
        let mut map_entries = BTreeMap::new();
        map_entries.insert("first".to_owned(), map_fields);

        let mut overrides = BTreeMap::new();
        overrides.insert(
            ParameterKey::new("p_unit".into()).unwrap(),
            ParameterOverrideValue::String("u_length_meter".to_owned()),
        );
        overrides.insert(
            ParameterKey::new("p_entries".into()).unwrap(),
            ParameterOverrideValue::Map(map_entries),
        );
        overrides.insert(
            ParameterKey::new("p_length".into()).unwrap(),
            ParameterOverrideValue::NumberWithUnits {
                value: 2.0,
                unit: "u_length_foot".to_owned(),
            },
        );
        overrides.insert(
            ParameterKey::new("p_table".into()).unwrap(),
            ParameterOverrideValue::TableWithUnits {
                values: vec![vec![1.0]],
                units: vec!["u_length_meter".to_owned()],
            },
        );

        let frozen = apply_model_parameter_overrides(&definition, &overrides).unwrap();
        let globals = GlobalObjectFrozen::new(model_global_settings_definition());
        let mut diagnostics = MessageCollector::new();
        let (_engine, computed_params, _computed_vars) =
            verify_model_document_expressions_with_parameters(
                &frozen,
                &VariableObjectDefinition::default(),
                &ConstraintObjectDefinition::default(),
                &globals,
                &mut diagnostics,
            )
            .expect("valid unit overrides should evaluate cleanly");
        assert!(
            !diagnostics.has_errors(),
            "unexpected diagnostics: {diagnostics:?}"
        );
        assert_eq!(
            computed_params.get("p_unit"),
            Some(&ComputedItem::Unit(UnitId::Length_Meter))
        );
        assert_eq!(
            computed_params.get("p_entries[first][unit]"),
            Some(&ComputedItem::Unit(UnitId::Length_Foot))
        );

        for invalid in [
            "",
            "length_meter",
            "\"u_length_meter\"",
            "if(true, \"u_length_meter\", \"u_length_foot\")",
            "(p_other_unit)",
        ] {
            let mut bad_top = BTreeMap::new();
            bad_top.insert(
                ParameterKey::new("p_unit".into()).unwrap(),
                ParameterOverrideValue::String(invalid.to_owned()),
            );
            let err = apply_model_parameter_overrides(&definition, &bad_top).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for top-level unit '{invalid}', got: {err:?}"
            );

            let mut bad_map_fields = BTreeMap::new();
            bad_map_fields.insert(
                "unit".to_owned(),
                ParameterOverrideValue::String(invalid.to_owned()),
            );
            let mut bad_map_entries = BTreeMap::new();
            bad_map_entries.insert("first".to_owned(), bad_map_fields);
            let mut bad_map = BTreeMap::new();
            bad_map.insert(
                ParameterKey::new("p_entries".into()).unwrap(),
                ParameterOverrideValue::Map(bad_map_entries),
            );
            let err = apply_model_parameter_overrides(&definition, &bad_map).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for map unit '{invalid}', got: {err:?}"
            );

            let mut bad_num = BTreeMap::new();
            bad_num.insert(
                ParameterKey::new("p_length".into()).unwrap(),
                ParameterOverrideValue::NumberWithUnits {
                    value: 1.0,
                    unit: invalid.to_owned(),
                },
            );
            let err = apply_model_parameter_overrides(&definition, &bad_num).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for NumberWithUnits unit '{invalid}', got: {err:?}"
            );

            let mut bad_table = BTreeMap::new();
            bad_table.insert(
                ParameterKey::new("p_table".into()).unwrap(),
                ParameterOverrideValue::TableWithUnits {
                    values: vec![vec![1.0]],
                    units: vec![invalid.to_owned()],
                },
            );
            let err = apply_model_parameter_overrides(&definition, &bad_table).unwrap_err();
            assert!(
                err.iter().any(|m| {
                    m.translate_data().message_key() == "files_parameter_override_invalid_value"
                }),
                "expected files_parameter_override_invalid_value for TableWithUnits unit '{invalid}', got: {err:?}"
            );
        }
    }
}
