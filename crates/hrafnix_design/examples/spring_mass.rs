//! Inspect and edit a fixed-support, spring, and mass project through the design API.
//!
//! Run with `cargo run -p hrafnix_design --example spring_mass`.

#![allow(clippy::print_stdout)]

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::{editable::ItemEditable, frozen::ItemFrozen};
use hrafnix_design::{
    ConnectionSelection,
    component::{Component, ComponentEdit, ComponentOperation},
    model::{Model, ModelEdit, ModelOperation},
    project::Project,
};
use hrafnix_domain::{constant, editable};
use hrafnix_keys::{ComponentKey, ParameterKey, component_key, parameter_key, port_key};
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::ShareableString;
use std::error::Error;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

/// Example failures include localized API diagnostics and failed behavior checks.
type ExampleResult<T> = Result<T, Box<dyn Error>>;

/// Opens the checked-in project without changing its files.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Renders API diagnostics through the project's translation catalog.
fn diagnostic(project: &Project, message: &Message) -> ExampleResult<ShareableString> {
    message
        .translated_message(project.translation_map(), "en")
        .ok_or_else(|| {
            format!(
                "Missing English translation for diagnostic '{}': {message:?}",
                message.translate_data().message_key()
            )
            .into()
        })
}

/// Adapts localized design errors to this executable's standard error result.
fn api<T>(project: &Project, result: Result<T, Message>) -> ExampleResult<T> {
    match result {
        Ok(value) => Ok(value),
        Err(message) => Err(diagnostic(project, &message)?.to_string().into()),
    }
}

/// Renders multi-diagnostic validation and persistence failures.
fn document_api<T>(project: &Project, result: Result<T, MessageCollector>) -> ExampleResult<T> {
    match result {
        Ok(value) => Ok(value),
        Err(messages) => {
            let mut rendered = Vec::new();
            for message in &messages {
                rendered.push(diagnostic(project, message)?.to_string());
            }
            Err(rendered.join("\n").into())
        }
    }
}

/// Reads a unit-aware parameter expression from an immutable instance snapshot.
fn parameter(
    instance: &constant::ComponentInstance,
    key: &ParameterKey,
) -> ExampleResult<ShareableString> {
    let Some(ItemFrozen::NumberWithUnits(number)) = instance.parameters().get(key.as_str()) else {
        return Err(format!(
            "Instance '{}' has no unit-aware parameter '{key}'",
            instance.id()
        )
        .into());
    };
    Ok(number.value())
}

/// Exercises snapshot isolation, frozen edits, clone sharing, and topology changes.
#[expect(
    clippy::panic_in_result_fn,
    reason = "Assertions intentionally make this fixed-fixture example a regression test of API behavior."
)]
fn run() -> ExampleResult<()> {
    let root = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/spring_mass");
    let project = Project::open(root)
        .map_err(|message| format!("Could not open the spring-mass project: {message:?}"))?;
    let file_name = Utf8Path::new("spring_mass.hxm");
    let model = api(&project, Model::open(&project, file_name))?;
    document_api(&project, model.validate())?;
    let clone = model.clone();
    let mass_id: ComponentKey = component_key!("mass").into();
    let spring_id: ComponentKey = component_key!("spring").into();
    let mass_key: ParameterKey = parameter_key!("p_mass").into();
    let stiffness_key: ParameterKey = parameter_key!("p_stiffness").into();
    let initial_position_key: ParameterKey = parameter_key!("p_initial_position").into();
    let original_mass = api(&project, model.component(&mass_id))?;
    let original_spring = api(&project, model.component(&spring_id))?;
    assert_eq!(model.components().len(), 3);
    assert_eq!(model.connections().len(), 2);
    assert_eq!(parameter(&original_mass, &mass_key)?, "1.0");
    assert_eq!(parameter(&original_mass, &initial_position_key)?, "0.1");
    assert_eq!(parameter(&original_spring, &stiffness_key)?, "100.0");
    println!("Project: {}", project.name());
    println!("Topology: support.mechanical -> spring.a; spring.b -> mass.a");
    println!("Initial state: mass = 1 kg, stiffness = 100 N/m, displacement = 0.1 m");

    // Datastore values stay frozen inside both constant and editable instance snapshots.
    let mut mass: editable::ComponentInstance = original_mass.clone().into();
    let mut parameters = mass.parameters().thaw();
    let Some(ItemEditable::NumberWithUnits(number)) = parameters.get_mut(mass_key.as_str()) else {
        return Err("Missing unit-aware mass parameter in editable copy".into());
    };
    number.set("2.0");
    mass.merge_parameters(&parameters.freeze());
    mass.set_position(editable::Position::new(180, 40));
    assert_eq!(api(&project, model.component(&mass_id))?, original_mass);
    api(&project, model.update_component(mass.into()))?;
    let updated_mass = api(&project, clone.component(&mass_id))?;
    let mass_value = parameter(&updated_mass, &mass_key)?;
    assert_eq!(mass_value, "2.0");
    assert!(mass_value.ptr_eq(&project.shared_string_store().get("2.0")));
    assert_eq!(updated_mass.position(), constant::Position::new(180, 40));
    assert_eq!(parameter(&original_mass, &mass_key)?, "1.0");
    assert_eq!(api(&project, model.component(&spring_id))?, original_spring);
    println!("Mass edit: thaw -> edit -> freeze -> merge -> constant -> update_component");
    println!("Mass is now 2 kg at (180, 40); cloned handles see it, old snapshots do not");

    let mut spring: editable::ComponentInstance = original_spring.into();
    let mut parameters = spring.parameters().thaw();
    let Some(ItemEditable::NumberWithUnits(number)) = parameters.get_mut(stiffness_key.as_str())
    else {
        return Err("Missing unit-aware stiffness parameter in editable copy".into());
    };
    number.set("150.0");
    spring.merge_parameters(&parameters.freeze());
    api(&project, model.update_component(spring.into()))?;
    assert_eq!(
        parameter(&api(&project, clone.component(&spring_id))?, &stiffness_key)?,
        "150.0"
    );
    println!("Spring stiffness is now 150 N/m; the mass edit is preserved");
    assert_eq!(
        parameter(&api(&project, model.component(&mass_id))?, &mass_key)?,
        "2.0"
    );

    let duplicate = model.add_connection(
        spring_id.clone(),
        port_key!("b").into(),
        mass_id.clone(),
        port_key!("a").into(),
    );
    match duplicate {
        Err(message) => {
            assert_eq!(
                message.translate_data().message_key().as_str(),
                "files_connection_duplicate"
            );
            println!("Duplicate rejected: {}", diagnostic(&project, &message)?);
        }
        Ok(_) => return Err("An ordinary duplicate connection was incorrectly accepted".into()),
    }
    assert_eq!(model.connections().len(), 2);
    let removed = api(
        &project,
        model.remove_connection(
            &spring_id,
            &port_key!("b").into(),
            &mass_id,
            &port_key!("a").into(),
        ),
    )?;
    assert_eq!(removed.from_component(), &spring_id);
    assert_eq!(removed.to_component(), &mass_id);
    assert_eq!(model.connections().len(), 1);
    let index = api(
        &project,
        model.add_connection(
            spring_id,
            port_key!("b").into(),
            mass_id,
            port_key!("a").into(),
        ),
    )?;
    assert_eq!(index, 1);
    assert_eq!(clone.connections().len(), 2);
    println!("Removed and re-added spring.b -> mass.a using four endpoint IDs");

    let (status, before_move) = model.snapshot_with_status();
    let mut moved: editable::ComponentInstance = before_move
        .components()
        .iter()
        .find(|instance| instance.id().as_str() == "mass")
        .ok_or("Missing mass in the pre-edit snapshot")?
        .clone()
        .into();
    let position = constant::Position::new(200, 40);
    let bend = constant::Position::new(160, 24);
    moved.set_position(position.into());
    assert!(api(
        &project,
        model.apply_edit(
            status.revision(),
            ModelEdit::new(
                "spring_mass_move_and_reroute",
                vec![
                    ModelOperation::UpdateComponent(moved.into()),
                    ModelOperation::RerouteConnection {
                        selection: ConnectionSelection::new(status, index),
                        corner_points: vec![bend],
                    },
                ],
            ),
        ),
    )?);
    assert_eq!(
        api(&project, model.component(&component_key!("mass").into()))?.position(),
        position
    );
    assert_eq!(
        api(&project, model.connection(index))?.line().midpoints(),
        &[bend]
    );
    assert!(clone.undo());
    assert_eq!(model.snapshot(), before_move);
    assert!(clone.redo());
    println!("Moved mass and rerouted its wire in one revision-checked, undoable edit");

    let (before, snapshot) = model.snapshot_with_status();
    let removed = api(
        &project,
        model.remove_component(&component_key!("mass").into()),
    )?;
    assert_eq!(model.connections().len(), 1);
    assert_eq!(
        Some(model.status().revision()),
        before.revision().checked_add(1)
    );
    assert!(clone.undo());
    assert_eq!(model.snapshot(), snapshot);
    assert!(model.redo());
    assert_eq!(model.components().len(), 2);
    assert!(model.undo());
    assert_eq!(api(&project, model.component(removed.id()))?, removed);
    println!("Instance removal cleans attached connections; one undo restores both");
    document_api(&project, model.validate())?;
    persist_copy(&snapshot)?;

    let reopened = api(&project, Model::open(&project, file_name))?;
    assert_eq!(
        parameter(
            &api(&project, reopened.component(&component_key!("mass").into()))?,
            &mass_key
        )?,
        "1.0"
    );
    println!("Checks passed. Checked-in project files are unchanged.");
    println!("This is an authoring example, not a time-domain simulation.");
    Ok(())
}

/// Builds and saves a reusable `.hxc` definition and a containing `.hxm` in a temporary project.
///
/// The uniquely created directory is explicitly cleaned after success or returned errors.
fn persist_copy(snapshot: &constant::Model) -> ExampleResult<()> {
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = Utf8PathBuf::try_from(std::env::current_dir()?)?.join(format!(
        "hrafnix-spring-mass-example-{}-{timestamp}",
        std::process::id(),
    ));
    std::fs::create_dir(&root)?;
    let result = create_and_save(&root, snapshot);
    let cleanup = std::fs::remove_dir_all(&root);
    match (result, cleanup) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(error)) => {
            Err(format!("Temporary project cleanup failed at {root}: {error}").into())
        }
        (Err(error), Err(cleanup)) => Err(format!(
            "{error}; temporary project cleanup also failed at {root}: {cleanup}"
        )
        .into()),
    }
}

/// Exercises creation, live validation, persistence, instantiation, and cache refresh.
#[expect(
    clippy::panic_in_result_fn,
    reason = "Assertions verify this fixed-fixture example's save/reopen behavior."
)]
fn create_and_save(root: &Utf8Path, snapshot: &constant::Model) -> ExampleResult<()> {
    let project = Project::create(root.to_owned(), "spring-mass-copy")
        .map_err(|message| format!("Could not create temporary project: {message:?}"))?;
    api(&project, project.save())?;
    let definition = document_api(
        &project,
        Component::create(
            &project,
            Utf8Path::new("oscillator.hxc"),
            snapshot.metadata().clone(),
            constant::GuiMetadata::new(
                constant::Dimension::new(32, 32),
                hrafnix_domain::Icon::File("oscillator.svg".into()),
            ),
        ),
    )?;
    let operations = snapshot
        .components()
        .iter()
        .cloned()
        .map(ComponentOperation::AddComponent)
        .chain(
            snapshot
                .connections()
                .iter()
                .cloned()
                .map(ComponentOperation::AddConnection),
        )
        .collect();
    api(
        &project,
        definition.apply_edit(
            definition.status().revision(),
            ComponentEdit::new("model_history_paste_selection", operations),
        ),
    )?;
    assert_eq!(definition.connections(), snapshot.connections());
    document_api(&project, definition.validate())?;
    document_api(&project, definition.save())?;
    assert!(!definition.status().is_dirty());
    let model = document_api(
        &project,
        Model::create(
            &project,
            Utf8Path::new("spring_mass.hxm"),
            snapshot.metadata().clone(),
        ),
    )?;
    let instance = api(
        &project,
        definition.instantiate(
            component_key!("oscillator").into(),
            constant::Position::new(0, 0),
            constant::Rotation::Degrees0,
        ),
    )?;
    api(&project, model.add_component(instance))?;
    document_api(&project, model.validate())?;
    document_api(&project, model.save())?;
    let reopened_project = Project::open(root.to_owned())
        .map_err(|message| format!("Could not reopen temporary project: {message:?}"))?;
    let reopened = api(
        &reopened_project,
        Model::open(&reopened_project, Utf8Path::new("spring_mass.hxm")),
    )?;
    assert_eq!(reopened.snapshot(), model.snapshot());
    let reopened_definition = api(
        &reopened_project,
        Component::open(&reopened_project, Utf8Path::new("oscillator.hxc")),
    )?;
    assert_eq!(reopened_definition.snapshot(), definition.snapshot());
    let alternative_definition = api(
        &project,
        definition.fork(Utf8Path::new("alternative_oscillator.hxc")),
    )?;
    assert!(alternative_definition.status().is_dirty());
    assert_eq!(alternative_definition.status().revision(), 0);
    alternative_definition.set_name("Alternative oscillator");
    document_api(&project, alternative_definition.save())?;
    assert_eq!(&definition.name(), snapshot.metadata().display_name());
    let alternative_model = api(
        &project,
        model.fork(Utf8Path::new("alternative_spring_mass.hxm")),
    )?;
    alternative_model.set_name("Alternative model");
    document_api(&project, alternative_model.save())?;
    assert_eq!(&model.name(), snapshot.metadata().display_name());
    assert!(!alternative_model.status().is_dirty());
    assert_eq!(
        api(
            &project,
            Model::open(&project, Utf8Path::new("alternative_spring_mass.hxm")),
        )?
        .snapshot(),
        alternative_model.snapshot(),
    );
    let other_project = Project::create(root.join("other_project"), "other-project")
        .map_err(|message| format!("Could not create copy destination: {message:?}"))?;
    api(&other_project, other_project.save())?;
    let copied_definition = api(
        &other_project,
        definition.copy_to_project(&other_project, Utf8Path::new("oscillator.hxc")),
    )?;
    assert!(!other_project.components_dir().exists());
    document_api(&other_project, copied_definition.save())?;
    let placeholder = document_api(
        &other_project,
        Model::create(
            &other_project,
            Utf8Path::new("spring_mass.hxm"),
            constant::Metadata::new(
                "Old destination".into(),
                "".into(),
                "".into(),
                model.minimum_version(),
            ),
        ),
    )?;
    let copied_model = api(
        &other_project,
        model.copy_to_project(&other_project, Utf8Path::new("spring_mass.hxm")),
    )?;
    assert_eq!(copied_model.status().revision(), 0);
    assert!(copied_model.status().is_dirty());
    assert_eq!(placeholder.name(), "Old destination");
    document_api(&other_project, copied_model.save())?;
    assert_eq!(
        api(
            &other_project,
            Model::open(&other_project, Utf8Path::new("spring_mass.hxm")),
        )?
        .snapshot(),
        model.snapshot(),
    );
    println!("Created, validated, saved, and reopened a temporary .hxc/.hxm project");
    println!(
        "Forked independent model/component alternatives without changing the source documents"
    );
    println!("Copied document data to another project; explicit save replaced the destination");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_mass_project_exercises_the_authoring_api() -> ExampleResult<()> {
        run()
    }
}
