use crate::common;
use hrafnix_datastore::definition::ConstraintObjectDefinition;
use hrafnix_datastore::editable::ItemEditable;
use hrafnix_domain::constant::{
    BackgroundDecoration, ComponentInstance, Connection, Dimension, ForegroundDecoration,
    GuiMetadata, InterfaceComponent, Port, Translations,
};
use hrafnix_domain::editable;
use hrafnix_keys::ComponentKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::path::Path;
use hrafnix_shareable_string::SharedStringStore;
use parking_lot::RwLock;
use std::collections::BTreeSet;

/// A detached value captured before editing and the proposed replacement.
#[derive(Debug)]
pub struct Edit<T> {
    /// Value at the start of the edit.
    pub baseline: T,
    /// Value after the edit.
    pub proposed: T,
}

impl<T> Edit<T> {
    /// Merges one independently editable field and scopes any conflict to that field.
    fn field<'a, V: PartialEq>(
        &'a self,
        current: &'a T,
        accessor: impl Fn(&'a T) -> V,
        path: &Path,
        name: &str,
    ) -> Result<V, Message> {
        merge_field(
            &accessor(&self.baseline),
            accessor(current),
            accessor(&self.proposed),
            || conflict(&path.clone().with_segment(name)),
        )
    }
}

/// Edits shared by models and component documents.
#[derive(Debug)]
pub enum DocumentEdit {
    /// Component placement or parameter values.
    Instance(Box<Edit<ComponentInstance>>),
    /// Connection endpoints and routing, edited together.
    Connection(Edit<Connection>),
    /// Ordered constraint list.
    Constraints(Edit<ConstraintObjectDefinition>),
    /// Source language and translation table.
    Translations(Edit<Translations>),
    /// One foreground decoration.
    ForegroundDecoration(Edit<ForegroundDecoration>),
    /// One background decoration.
    BackgroundDecoration(Edit<BackgroundDecoration>),
}

/// Target fields shared by both document kinds. The caller holds the document edit lock.
pub(crate) struct DocumentFields<'a> {
    /// Ordered declarative constraints.
    pub(crate) constraints: &'a RwLock<ConstraintObjectDefinition>,
    /// Source language and translation entries.
    pub(crate) translations: &'a RwLock<Translations>,
    /// Foreground layer decorations.
    pub(crate) foreground: &'a RwLock<Vec<ForegroundDecoration>>,
    /// Background layer decorations.
    pub(crate) background: &'a RwLock<Vec<BackgroundDecoration>>,
    /// Diagnostic key for a missing foreground decoration.
    pub(crate) missing_foreground: &'static str,
    /// Diagnostic key for a missing background decoration.
    pub(crate) missing_background: &'static str,
    /// Interner owned by the containing project.
    pub(crate) store: &'a SharedStringStore,
}

impl DocumentFields<'_> {
    /// Applies a checked edit without acquiring the enclosing document's lock again.
    pub(crate) fn commit(
        self,
        edit: DocumentEdit,
        instance: impl FnOnce(&Edit<ComponentInstance>) -> Result<(), Message>,
        connection: impl FnOnce(Edit<Connection>) -> Result<(), Message>,
    ) -> Result<(), Message> {
        match edit {
            DocumentEdit::Instance(edit) => instance(&edit),
            DocumentEdit::Connection(edit) => connection(edit),
            DocumentEdit::Constraints(edit) => replace(
                &mut *self.constraints.write(),
                edit,
                &Path::new("constraints"),
                |value| value.launder(self.store),
            ),
            DocumentEdit::Translations(edit) => {
                commit_translations(&mut self.translations.write(), edit, self.store)
            }
            DocumentEdit::ForegroundDecoration(edit) => commit_decoration(
                &mut self.foreground.write(),
                &edit,
                self.store,
                self.missing_foreground,
                "foreground_decorations",
                merge_foreground,
            ),
            DocumentEdit::BackgroundDecoration(edit) => commit_decoration(
                &mut self.background.write(),
                &edit,
                self.store,
                self.missing_background,
                "background_decorations",
                merge_background,
            ),
        }
    }
}

/// Merges independent source-text entries unless the source language changed.
fn commit_translations(
    current: &mut Translations,
    edit: Edit<Translations>,
    store: &SharedStringStore,
) -> Result<(), Message> {
    let path = Path::new("translations");
    if edit.baseline.language() != edit.proposed.language()
        || edit.baseline.language() != current.language()
    {
        return replace(current, edit, &path, |value| value.launder(store));
    }
    let baseline = edit.baseline.translations();
    let proposed = edit.proposed.translations();
    let mut staged = None;
    for text in baseline
        .keys()
        .chain(proposed.keys())
        .collect::<BTreeSet<_>>()
    {
        let original = baseline.get(text);
        let latest = current.translations().get(text);
        let edited = proposed.get(text);
        let merged = merge_field(&original, latest, edited, || {
            conflict(&path.clone().with_segment(text.clone()))
        })?;
        if latest != merged {
            let entries = staged.get_or_insert_with(|| current.translations().clone());
            if let Some(merged) = merged {
                entries.insert(text.clone(), merged.clone());
            } else {
                entries.remove(text);
            }
        }
    }
    if let Some(entries) = staged {
        let mut merged = Translations::new(current.language().clone(), entries);
        merged.launder(store);
        *current = merged;
    }
    Ok(())
}

/// Creates a diagnostic identifying the scope that changed during an edit.
pub(crate) fn conflict(path: &Path) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "design_edit_conflict",
    )
    .with_param("path", path.to_string())
    .with_item_path(path.clone())
    .build()
}

/// Resolves one value with three-way comparison, treating identical edits as a no-op.
fn merge_field<T: PartialEq>(
    baseline: &T,
    current: T,
    proposed: T,
    on_conflict: impl FnOnce() -> Message,
) -> Result<T, Message> {
    if &proposed == baseline || proposed == current {
        Ok(current)
    } else if baseline == &current {
        Ok(proposed)
    } else {
        Err(on_conflict())
    }
}

/// Checks and applies an edit to a value that cannot be safely split.
fn replace<T: PartialEq>(
    current: &mut T,
    edit: Edit<T>,
    path: &Path,
    launder: impl FnOnce(&mut T),
) -> Result<(), Message> {
    if edit.proposed == edit.baseline || edit.proposed == *current {
        return Ok(());
    }
    if edit.baseline != *current {
        return Err(conflict(path));
    }
    let mut proposed = edit.proposed;
    launder(&mut proposed);
    *current = proposed;
    Ok(())
}

/// Merges independent instance edits onto the current definition snapshot.
fn merge_instance(
    current: &ComponentInstance,
    edit: &Edit<ComponentInstance>,
    path: &Path,
) -> Result<ComponentInstance, Message> {
    let baseline = &edit.baseline;
    let proposed = &edit.proposed;
    if baseline.id() != proposed.id()
        || baseline.source() != current.source()
        || baseline.source() != proposed.source()
    {
        return Err(conflict(path));
    }
    let mut merged: editable::ComponentInstance = current.clone().into();
    merged.set_position(
        edit.field(current, ComponentInstance::position, path, "position")?
            .into(),
    );
    merged.set_rotation(
        edit.field(current, ComponentInstance::rotation, path, "rotation")?
            .into(),
    );

    let mut staged = None;
    let parameter_path = path.clone().with_segment("parameters");
    for (key, proposed_item) in proposed.parameters().iter() {
        let original = baseline.parameters().get(key.as_str());
        let latest = current.parameters().get(key.as_str());
        if original == Some(proposed_item) || latest == Some(proposed_item) {
            continue;
        }
        if latest != original {
            return Err(conflict(&parameter_path.with_segment(key.as_str())));
        }
        staged
            .get_or_insert_with(|| current.parameters().thaw())
            .edit_item(key.as_str(), |item| {
                *item = ItemEditable::new_from_frozen(proposed_item);
                Ok(())
            })?;
    }
    if let Some(staged) = staged {
        merged.merge_parameters(&staged.freeze());
    }
    Ok(merged.into())
}

/// Finds the current instance and applies placement and parameter changes only.
pub(crate) fn commit_instance(
    instances: &mut [ComponentInstance],
    edit: &Edit<ComponentInstance>,
    store: &SharedStringStore,
    find: impl FnOnce(&[ComponentInstance], &ComponentKey) -> Result<usize, Message>,
) -> Result<(), Message> {
    if edit.baseline == edit.proposed {
        return Ok(());
    }
    let path = Path::new("components").with_segment(edit.baseline.id().as_str());
    let index = find(instances, edit.baseline.id())?;
    let Some(current) = instances.get_mut(index) else {
        return Err(conflict(&path));
    };
    let mut merged = merge_instance(current, edit, &path)?;
    if *current != merged {
        merged.launder(store);
        *current = merged;
    }
    Ok(())
}

/// Updates the same connection in one operation, without separating endpoints and routing.
pub(crate) fn commit_connection(
    connections: &mut [Connection],
    edit: Edit<Connection>,
    store: &SharedStringStore,
    validate: impl FnOnce(&Connection) -> Result<(), Message>,
) -> Result<(), Message> {
    if edit.baseline == edit.proposed {
        return Ok(());
    }
    let same_endpoints = edit.baseline.source_endpoint() == edit.proposed.source_endpoint()
        && edit.baseline.destination_endpoint() == edit.proposed.destination_endpoint();
    let path = Path::new("connections")
        .with_segment(edit.baseline.source_component().as_str())
        .with_segment(edit.baseline.source_port().as_str())
        .with_segment(edit.baseline.destination_component().as_str())
        .with_segment(edit.baseline.destination_port().as_str());
    let index = connections.iter().position(|wire| {
        common::connection_matches(
            wire,
            edit.baseline.source_endpoint(),
            edit.baseline.destination_endpoint(),
        )
    });
    let Some(index) = index else {
        if !same_endpoints && connections.iter().any(|wire| wire == &edit.proposed) {
            return Ok(());
        }
        return Err(conflict(&path));
    };
    let Some(current) = connections.get(index) else {
        return Err(conflict(&path));
    };
    if *current == edit.proposed {
        return Ok(());
    }
    if *current != edit.baseline {
        return Err(conflict(&path));
    }
    if !same_endpoints {
        validate(&edit.proposed)?;
        common::ensure_connection_pair_available(
            connections
                .iter()
                .enumerate()
                .filter_map(|(other, wire)| (index != other).then_some(wire)),
            edit.proposed.source_endpoint(),
            edit.proposed.destination_endpoint(),
        )?;
    }
    let Some(current) = connections.get_mut(index) else {
        return Err(conflict(&path));
    };
    replace(current, edit, &path, |wire| wire.launder(store))
}

/// Merges independent decoration fields for the same object.
fn commit_decoration<T: common::DecorationItem + PartialEq>(
    decorations: &mut [T],
    edit: &Edit<T>,
    store: &SharedStringStore,
    missing_key: &'static str,
    scope: &'static str,
    merge: impl FnOnce(&T, &Edit<T>, &Path) -> Result<T, Message>,
) -> Result<(), Message> {
    if edit.baseline == edit.proposed {
        return Ok(());
    }
    let id = edit.baseline.id().as_str();
    let path = Path::new(scope).with_segment(id);
    if edit.proposed.id() != edit.baseline.id() {
        return Err(conflict(&path));
    }
    let index = common::decoration_index(decorations, id, missing_key)?;
    let Some(current) = decorations.get_mut(index) else {
        return Err(conflict(&path));
    };
    let mut merged = merge(current, edit, &path)?;
    if *current != merged {
        merged.launder(store);
        *current = merged;
    }
    Ok(())
}

/// Merges placement and content independently, leaving content fields coupled.
fn merge_foreground(
    current: &ForegroundDecoration,
    edit: &Edit<ForegroundDecoration>,
    path: &Path,
) -> Result<ForegroundDecoration, Message> {
    Ok(ForegroundDecoration::new(
        current.id().clone(),
        edit.field(current, ForegroundDecoration::position, path, "position")?,
        edit.field(
            current,
            ForegroundDecoration::dimensions,
            path,
            "dimensions",
        )?,
        edit.field(current, ForegroundDecoration::kind, path, "content")?
            .clone(),
    ))
}

/// Merges background position and dimensions independently.
fn merge_background(
    current: &BackgroundDecoration,
    edit: &Edit<BackgroundDecoration>,
    path: &Path,
) -> Result<BackgroundDecoration, Message> {
    Ok(BackgroundDecoration::new(
        current.id().clone(),
        edit.field(current, BackgroundDecoration::position, path, "position")?,
        edit.field(
            current,
            BackgroundDecoration::dimensions,
            path,
            "dimensions",
        )?,
        current.kind().clone(),
    ))
}

/// Merges icon and individual dimensions independently.
pub(crate) fn merge_gui(
    current: &GuiMetadata,
    edit: &Edit<GuiMetadata>,
) -> Result<GuiMetadata, Message> {
    let path = Path::new("gui_metadata");
    Ok(GuiMetadata::new(
        Dimension::new(
            edit.field(current, |gui| gui.dimensions().width(), &path, "width")?,
            edit.field(current, |gui| gui.dimensions().height(), &path, "height")?,
        ),
        edit.field(current, GuiMetadata::icon, &path, "icon")?
            .clone(),
    ))
}

/// Merges port fields without separating the role and domain or modifying the required flag.
pub(crate) fn merge_port(current: &Port, edit: &Edit<Port>, path: &Path) -> Result<Port, Message> {
    Ok(Port::new(
        current.id().clone(),
        edit.field(current, Port::display_name, path, "display_name")?
            .clone(),
        edit.field(current, Port::port_type, path, "type")?,
        *edit.field(current, Port::gui_metadata, path, "location")?,
        current.required(),
    ))
}

/// Merges interface placement and the port binding independently.
pub(crate) fn merge_interface(
    current: &InterfaceComponent,
    edit: &Edit<InterfaceComponent>,
    path: &Path,
) -> Result<InterfaceComponent, Message> {
    Ok(InterfaceComponent::new(
        current.id().clone(),
        edit.field(current, InterfaceComponent::port, path, "port")?
            .clone(),
        edit.field(current, InterfaceComponent::position, path, "position")?,
        edit.field(current, InterfaceComponent::rotation, path, "rotation")?,
    ))
}
