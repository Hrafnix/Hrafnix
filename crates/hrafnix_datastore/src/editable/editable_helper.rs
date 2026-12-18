use crate::editable::{ItemEditable, MapEntryEditable, MapItemEditable};
use crate::traits::ObjectEditable;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::ShareableString;
use std::collections::BTreeMap;

/// Reports an edit that would change a container's schema.
pub(crate) fn schema_mismatch() -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Datastore,
        "datastore_schema_mismatch",
    )
    .build()
}

/// Stages an edit on a single value so errors leave the original value untouched.
pub(crate) fn edit_value<T: Clone>(
    value: &mut T,
    edit: impl FnOnce(&mut T) -> Result<(), Message>,
    preserves_schema: impl FnOnce(&T, &T) -> bool,
) -> Result<(), Message> {
    let mut edited = value.clone();
    edit(&mut edited)?;
    if !preserves_schema(value, &edited) {
        return Err(schema_mismatch());
    }
    *value = edited;
    Ok(())
}

/// Stages edits across every item in an object without allowing definition changes.
pub(crate) fn edit_object_items<K: Clone + Ord>(
    items: &mut BTreeMap<K, ItemEditable>,
    mut edit: impl FnMut(&K, &mut ItemEditable) -> Result<(), Message>,
) -> Result<(), Message> {
    let mut edited = items.clone();
    for ((key, item), original) in edited.iter_mut().zip(items.values()) {
        edit(key, item)?;
        if item.definition() != original.definition() {
            return Err(schema_mismatch());
        }
    }
    *items = edited;
    Ok(())
}

/// Helper function to set the value of an editable object by key.
///
/// # Errors
///
/// Returns a `Message` if the key does not exist or if the value type does not match the expected type.
pub fn editable_set_value<
    T: ObjectEditable,
    S1: Into<ShareableString>,
    S2: Into<ShareableString>,
>(
    obj: &mut T,
    key: S1,
    value: S2,
) -> Result<(), Message> {
    let key = key.into();
    let value = value.into();

    obj.edit_item(&key, |item| {
        match item {
            ItemEditable::Boolean(boolean) => {
                boolean.set(value);
            }
            ItemEditable::Choice(choice) => {
                choice.set(value);
            }
            ItemEditable::File(file) => {
                file.set(value);
            }
            ItemEditable::Folder(folder) => {
                folder.set(value);
            }
            ItemEditable::Integer(integer) => {
                integer.set(value);
            }
            ItemEditable::Map(_) => {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Datastore,
                    "datastore_map_value_set_not_supported",
                )
                .build());
            }
            ItemEditable::Number(number) => {
                number.set(value);
            }
            ItemEditable::NumberWithUnits(number_with_units) => {
                number_with_units.set(value);
            }
            ItemEditable::String(string) => {
                string.set(value);
            }
            ItemEditable::Table(table) => {
                table.set_parameter(value);
            }
            ItemEditable::TableWithUnits(table_with_units) => {
                table_with_units.set_parameter(value);
            }
            ItemEditable::Unit(unit) => {
                unit.set(value);
            }
            ItemEditable::Tab(_) | ItemEditable::Separator(_) => {
                return Err(MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Datastore,
                    "datastore_tab_or_separator_value_set_not_supported",
                )
                .build());
            }
        }

        Ok(())
    })
}

/// Helper function to set the value of a map item in an editable map by key and item key.
///
/// # Errors
///
/// Returns a `Message` if the item key does not exist.
pub fn editable_set_map_value<S1: Into<ShareableString>, S2: Into<ShareableString>>(
    entry: &mut MapEntryEditable,
    key: S1,
    value: S2,
) -> Result<(), Message> {
    entry.edit_item(key.into(), |item| {
        match item {
            MapItemEditable::Boolean(item) => item.set(value),
            MapItemEditable::Choice(item) => item.set(value),
            MapItemEditable::File(item) => item.set(value),
            MapItemEditable::Folder(item) => item.set(value),
            MapItemEditable::Integer(item) => item.set(value),
            MapItemEditable::Number(item) => item.set(value),
            MapItemEditable::NumberWithUnits(item) => item.set(value),
            MapItemEditable::String(item) => item.set(value),
            MapItemEditable::Table(item) => item.set_parameter(value),
            MapItemEditable::TableWithUnits(item) => item.set_parameter(value),
            MapItemEditable::Unit(item) => item.set(value),
        }
        Ok(())
    })
}
