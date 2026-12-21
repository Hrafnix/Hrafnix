use hrafnix_built_in_registry::registry;
use hrafnix_datastore::editable::ItemEditable;
use hrafnix_domain::constant::{ComponentInstance, Position, Rotation};
use hrafnix_domain::editable;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

/// Failure to place an instance or edit its numeric parameter expressions.
#[derive(Debug)]
pub enum ComponentEditError {
    /// A design or datastore diagnostic.
    Diagnostic(Message),
    /// The requested parameter does not exist.
    UnknownParameter(String),
    /// The parameter does not accept numeric expressions.
    NonNumericParameter(String),
}

impl From<Message> for ComponentEditError {
    fn from(message: Message) -> Self {
        Self::Diagnostic(message)
    }
}

/// Builds a built-in instance before inserting it into a document.
pub(super) fn instantiate_builtin(
    key: &BuiltinComponentKey,
    id: ComponentKey,
    position: Position,
    rotation: Rotation,
    parameters: BTreeMap<String, String>,
) -> Result<ComponentInstance, ComponentEditError> {
    let definition = registry::get(key).ok_or_else(|| {
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "design_instance_builtin_source_missing",
        )
        .with_param("source", key.to_string())
        .build()
    })?;
    let instance = definition.instantiate(id, position, rotation);
    with_parameters(instance, parameters)
}

/// Commits parameter overrides only after the entire edit succeeds.
pub(super) fn set_parameters(
    instance: &mut ComponentInstance,
    overrides: BTreeMap<String, String>,
    store: &SharedStringStore,
) -> Result<(), ComponentEditError> {
    if overrides.is_empty() {
        return Ok(());
    }
    let mut replacement = with_parameters(instance.clone(), overrides)?;
    replacement.launder(store);
    *instance = replacement;
    Ok(())
}

/// Stages numeric expressions without changing definitions or selected units.
fn with_parameters(
    instance: ComponentInstance,
    overrides: BTreeMap<String, String>,
) -> Result<ComponentInstance, ComponentEditError> {
    if overrides.is_empty() {
        return Ok(instance);
    }

    let mut parameters = instance.parameters().thaw();
    for (key, expression) in overrides {
        let Some(mut item) = parameters.get(&key).cloned() else {
            return Err(ComponentEditError::UnknownParameter(key));
        };
        match &mut item {
            ItemEditable::Integer(integer) => integer.set(expression),
            ItemEditable::Number(number) => number.set(expression),
            ItemEditable::NumberWithUnits(number) => number.set(expression),
            ItemEditable::Boolean(_)
            | ItemEditable::Choice(_)
            | ItemEditable::File(_)
            | ItemEditable::Folder(_)
            | ItemEditable::Map(_)
            | ItemEditable::String(_)
            | ItemEditable::Table(_)
            | ItemEditable::TableWithUnits(_)
            | ItemEditable::Unit(_)
            | ItemEditable::Separator(_) => {
                return Err(ComponentEditError::NonNumericParameter(key));
            }
        }
        parameters.edit_item(key, |value| {
            *value = item;
            Ok(())
        })?;
    }
    let mut edited: editable::ComponentInstance = instance.into();
    edited.merge_parameters(&parameters.freeze());
    Ok(edited.into())
}
