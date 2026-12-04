//! Creates a component, instantiates and wires it in a model, then reopens and edits the model.
//!
//! Run with an unused project directory:
//! `cargo run -p hrafnix_design --example edit_design -- /path/to/new-project`

use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::definition::{NumberDefinition, ParameterObjectDefinition};
use hrafnix_design::{
    component_instance::ComponentInstance,
    project::Project,
    types::{Connection, Dimension, InterfaceComponent, Port, PortType, Position, Rotation},
};
use hrafnix_keys::{component_key, parameter_key, port_key};
use hrafnix_message::message::{Message, MessageCategory};
use std::path::PathBuf;

fn main() -> Result<(), Vec<Message>> {
    let path = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "editor-prototype".into());
    let root = Utf8PathBuf::try_from(PathBuf::from(path)).map_err(|error| {
        vec![Message::error_with_param(
            MessageCategory::File,
            "files_io_invalid_input",
            "path",
            error.to_string(),
        )]
    })?;
    let project = Project::create(root, "editor-prototype").map_err(|error| vec![error])?;
    let mut component = project
        .create_component(Utf8Path::new("components/pass_through.hxc"))
        .map_err(|error| vec![error])?;
    component.metadata.display_name = "Pass through".into();
    component.gui_metadata.dimensions = Dimension {
        width: 40,
        height: 40,
    };
    component.ports = vec![
        Port {
            id: port_key!("input").into(),
            port_type: PortType::Input,
            x: 0,
            y: 20,
        },
        Port {
            id: port_key!("output").into(),
            port_type: PortType::Output,
            x: 40,
            y: 20,
        },
    ];
    component.interface_components = vec![
        InterfaceComponent {
            id: component_key!("inlet").into(),
            port: port_key!("input").into(),
            position: Position::default(),
            rotation: Rotation::Degrees0,
        },
        InterfaceComponent {
            id: component_key!("outlet").into(),
            port: port_key!("output").into(),
            position: Position { x: 200, y: 0 },
            rotation: Rotation::Degrees180,
        },
    ];
    component.canvas.connections.push(Connection {
        from_component: component_key!("inlet").into(),
        from_port: port_key!("input").into(),
        to_component: component_key!("outlet").into(),
        to_port: port_key!("output").into(),
        midpoints: vec![Position { x: 100, y: -50 }],
    });
    component.parameter_definition = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_gain"),
            NumberDefinition::new_with_default("Gain", "1"),
        )
        .finish();
    component.save()?;

    let mut model = project
        .create_model(Utf8Path::new("models/example.hxm"))
        .map_err(|error| vec![error])?;
    model.metadata.display_name = "Prototype model".into();
    let snapshot = component.snapshot();
    let first = ComponentInstance::from_component(component_key!("first").into(), &snapshot);
    let mut second = ComponentInstance::from_component(component_key!("second").into(), &snapshot);
    second.position.x = 200;
    model.canvas.components = vec![first, second];
    model.canvas.connections.push(Connection {
        from_component: component_key!("first").into(),
        from_port: port_key!("output").into(),
        to_component: component_key!("second").into(),
        to_port: port_key!("input").into(),
        midpoints: vec![Position { x: 100, y: -50 }],
    });
    model.save()?;
    project.save().map_err(|error| vec![error])?;

    let (mut reopened, diagnostics) = project
        .open_model(model.path())
        .map_err(|error| vec![error])?;
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    reopened.metadata.description = "Reopened and edited through hrafnix_design".into();
    reopened.save()?;
    eprintln!(
        "Created editable project at {}",
        project.working_directory()
    );
    Ok(())
}
