use crate::{
    component_instance::ComponentInstance,
    project::Project,
    types::{
        BackgroundDecoration, BackgroundDecorationKind, ComponentSource, Connection, Dimension,
        ForegroundDecoration, ForegroundDecorationKind, GuiMetadata, ImageFit, InterfaceComponent,
        Metadata, Port, PortType, Position, Rotation,
    },
};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_datastore::{
    definition::{
        GlobalObjectDefinition, NumberDefinition, ParameterObjectDefinition, StringDefinition,
        VariableObjectDefinition,
    },
    frozen::GlobalObjectFrozen,
};
use hrafnix_files::formats::{component::read_component_file, model::read_model_file};
use hrafnix_keys::{component_key, global_key, parameter_key, port_key, variable_key};
use hrafnix_message::message::{Message, MessageLevel};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};

/// An isolated project root removed after each authoring test.
struct Fixture {
    /// Project and shared resources.
    project: Project,
    /// Temporary directory owned by this fixture.
    root: Utf8PathBuf,
}

impl Fixture {
    /// Creates a project without writing its manifest.
    fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let root = Utf8PathBuf::try_from(std::env::temp_dir())
            .unwrap()
            .join(format!(
                "hrafnix-design-editor-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed),
            ));
        let project = Project::create(root.clone(), "editor-tests").unwrap();
        Self { project, root }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.root));
    }
}

/// Creates an instance whose source need not exist.
fn instance(id: &str, x: i32) -> ComponentInstance {
    let mut instance = ComponentInstance::new(
        hrafnix_keys::ComponentKey::new(id.into()).unwrap(),
        ComponentSource::Builtin {
            name: "builtin.test".into(),
            version: 3,
        },
    );
    instance.position = Position { x, y: 0 };
    instance.gui_metadata = GuiMetadata {
        dimensions: Dimension {
            width: 40,
            height: 40,
        },
        rotation: Rotation::Degrees90,
        icon: "icons/missing.svg".into(),
    };
    instance.ports = vec![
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
    instance
}

/// Creates a wire with bend points outside every fixture's instance bounds.
fn wire() -> Connection {
    Connection {
        from_component: component_key!("first").into(),
        from_port: port_key!("output").into(),
        to_component: component_key!("second").into(),
        to_port: port_key!("input").into(),
        midpoints: vec![Position { x: 60, y: -50 }, Position { x: 80, y: -50 }],
    }
}

/// Verifies that every diagnostic is an error with a catalog entry.
fn assert_errors(project: &Project, errors: &[Message]) {
    assert_ne!(errors, []);
    for error in errors {
        assert_eq!(error.level(), MessageLevel::Error);
        assert!(
            project
                .translation_map()
                .get_translation(error.translate_data().message_key().as_str(), "en", None,)
                .is_some()
        );
    }
}

#[test]
fn creates_empty_documents_in_memory_and_resolves_project_relative_paths() {
    let fixture = Fixture::new();
    let mut model = fixture
        .project
        .create_model(Utf8Path::new("models/nested/new.hxm"))
        .unwrap();
    let mut component = fixture
        .project
        .create_component(Utf8Path::new("components/new.hxc"))
        .unwrap();
    assert_eq!(model.path(), fixture.root.join("models/nested/new.hxm"));
    assert_eq!(component.path(), fixture.root.join("components/new.hxc"));
    assert!(!fixture.project.models_dir().exists());
    assert!(!fixture.project.components_dir().exists());
    assert!(model.is_modified());
    assert!(component.is_modified());
    model.validate().unwrap();
    component.validate().unwrap();

    fixture.project.set_version("2.3.4").unwrap();
    assert_eq!(model.project().version(), "2.3.4");
    assert_eq!(component.project().version(), "2.3.4");
    model.save().unwrap();
    component.save().unwrap();
    assert!(!fixture.project.manifest_path().exists());
    assert!(!model.is_modified());
    assert!(!component.is_modified());
    let (reopened, messages) = fixture.project.open_model(model.path()).unwrap();
    assert_eq!(messages, []);
    assert_eq!(model.snapshot(), reopened.snapshot());
    let (reopened, messages) = fixture.project.open_component(component.path()).unwrap();
    assert_eq!(messages, []);
    assert_eq!(component.snapshot(), reopened.snapshot());
}

#[test]
fn model_round_trip_preserves_every_content_surface_and_independent_snapshots() {
    let fixture = Fixture::new();
    let mut model = fixture
        .project
        .create_model(Utf8Path::new("models/full.hxm"))
        .unwrap();
    model.metadata = Metadata {
        display_name: "Full model".into(),
        description: "Description".into(),
        author: "Author".into(),
        minimum_version_major: 1,
        minimum_version_minor: 2,
    };
    model.parameter_definition = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_zeta"),
            NumberDefinition::new_with_default("Gain", "2"),
        )
        .with(
            parameter_key!("p_alpha"),
            StringDefinition::new_with_default("Label", "original"),
        )
        .finish();
    model.variable_definition = VariableObjectDefinition::builder()
        .with(variable_key!("v_output"), NumberDefinition::new("Output"))
        .finish();
    model.global_settings = GlobalObjectFrozen::new(
        GlobalObjectDefinition::builder()
            .with(
                global_key!("g_stop"),
                NumberDefinition::new_with_default("Stop", "10"),
            )
            .with(
                global_key!("g_step"),
                NumberDefinition::new_with_default("Step", "0.1"),
            )
            .finish(),
    );
    model.canvas.components = vec![instance("first", 0), instance("second", 100)];
    model.canvas.components[0].parameters =
        hrafnix_datastore::frozen::ParameterObjectFrozen::new(model.parameter_definition.clone());
    model.canvas.components[1].source = ComponentSource::File {
        path: "not-loaded.hxc".into(),
    };
    model.canvas.connections.push(wire());
    model.translations.translations.insert(
        "Full model".into(),
        BTreeMap::from([("de".into(), "Vollstaendiges Modell".into())]),
    );
    model.canvas.foreground_decorations = vec![
        ForegroundDecoration {
            id: "title".into(),
            position: Position { x: -100, y: 100 },
            dimensions: Dimension {
                width: 100,
                height: 20,
            },
            kind: ForegroundDecorationKind::Text {
                text: "Title".into(),
                font_size: 1234,
            },
        },
        ForegroundDecoration {
            id: "image".into(),
            position: Position { x: 200, y: 100 },
            dimensions: Dimension {
                width: 100,
                height: 100,
            },
            kind: ForegroundDecorationKind::Image {
                path: "missing.png".into(),
                fit: ImageFit::Cover,
            },
        },
    ];
    model
        .canvas
        .background_decorations
        .push(BackgroundDecoration {
            id: "frame".into(),
            position: Position { x: -200, y: -200 },
            dimensions: Dimension {
                width: 600,
                height: 600,
            },
            kind: BackgroundDecorationKind::Frame,
        });
    let snapshot = model.snapshot();
    model.save().unwrap();
    let (reopened, errors) = fixture.project.open_model(model.path()).unwrap();
    assert_eq!(errors, []);
    assert_eq!(snapshot, reopened.snapshot());
    assert!(!reopened.is_modified());
    assert!(
        reopened
            .metadata
            .display_name
            .ptr_eq(&fixture.project.shared_string_store().get("Full model"))
    );
    model.metadata.display_name = "Changed".into();
    assert_eq!(snapshot.metadata().display_name(), "Full model");
    assert_eq!(reopened.metadata.display_name, "Full model");
    assert!(model.is_modified());
    model.metadata.display_name = "Full model".into();
    assert!(!model.is_modified());
}

#[test]
fn component_round_trip_preserves_interfaces_and_supports_instantiation() {
    let fixture = Fixture::new();
    let mut component = fixture
        .project
        .create_component(Utf8Path::new("components/full.hxc"))
        .unwrap();
    component.metadata.display_name = "Full component".into();
    component.gui_metadata = GuiMetadata {
        dimensions: Dimension {
            width: 40,
            height: 40,
        },
        rotation: Rotation::Degrees270,
        icon: "icon.svg".into(),
    };
    component.ports = instance("unused", 0).ports;
    component.parameter_definition = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_gain"),
            NumberDefinition::new_with_default("Gain", "2"),
        )
        .finish();
    component.variable_definition = VariableObjectDefinition::builder()
        .with(variable_key!("v_value"), NumberDefinition::new("Value"))
        .finish();
    component.canvas.components = vec![instance("first", 0), instance("second", 100)];
    component.canvas.connections = vec![
        wire(),
        Connection {
            from_component: component_key!("inlet").into(),
            from_port: port_key!("input").into(),
            to_component: component_key!("first").into(),
            to_port: port_key!("input").into(),
            midpoints: vec![Position { x: -50, y: 0 }],
        },
    ];
    component.interface_components.push(InterfaceComponent {
        id: component_key!("inlet").into(),
        port: port_key!("input").into(),
        position: Position { x: -100, y: 0 },
        rotation: Rotation::Degrees180,
    });
    component.translations.language = "de".into();
    component.translations.translations.insert(
        "Hallo".into(),
        BTreeMap::from([("en".into(), "Hello".into())]),
    );
    let snapshot = component.snapshot();
    let mut instantiated =
        ComponentInstance::from_component(component_key!("nested").into(), &snapshot);
    instantiated.position.x = 500;
    assert_eq!(
        instantiated.parameters.definition(),
        snapshot.parameter_definition()
    );
    assert_eq!(instantiated.source, *snapshot.source());
    assert_eq!(instantiated.gui_metadata, component.gui_metadata);
    assert_eq!(instantiated.ports, component.ports);
    component.save().unwrap();
    let (mut reopened, errors) = fixture.project.open_component(component.path()).unwrap();
    assert_eq!(errors, []);
    assert_eq!(snapshot, reopened.snapshot());
    assert!(!reopened.is_modified());
    reopened.interface_components[0].position.y = 100;
    assert_ne!(snapshot.file_hash(), reopened.snapshot().file_hash());
    assert_eq!(
        snapshot.interface_hash(),
        reopened.snapshot().interface_hash()
    );
    reopened.gui_metadata.rotation = Rotation::Degrees90;
    assert_ne!(
        snapshot.interface_hash(),
        reopened.snapshot().interface_hash()
    );
}

#[test]
fn frozen_datastore_edits_are_isolated_until_merged_and_persisted() {
    let fixture = Fixture::new();
    let mut model = fixture
        .project
        .create_model(Utf8Path::new("model.hxm"))
        .unwrap();
    let mut nested = instance("first", 0);
    nested.parameters = hrafnix_datastore::frozen::ParameterObjectFrozen::new(
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_gain"),
                NumberDefinition::new_with_default("Gain", "2"),
            )
            .finish(),
    );
    let old = nested.parameters.clone();
    let mut edited = nested.edit_parameters();
    edited
        .get_mut("p_gain")
        .unwrap()
        .get_mut_number()
        .unwrap()
        .set("g_stop * 2");
    assert_eq!(nested.parameters, old);
    nested.merge_parameters(&edited);
    assert_ne!(nested.parameters, old);
    assert_eq!(nested.parameters.definition(), old.definition());
    model.canvas.components.push(nested);
    model.global_settings = GlobalObjectFrozen::new(
        GlobalObjectDefinition::builder()
            .with(
                global_key!("g_stop"),
                NumberDefinition::new_with_default("Stop", "10"),
            )
            .finish(),
    );
    model.save().unwrap();
    let original = model.snapshot();
    let mut edited = model.edit_global_settings();
    edited
        .get_mut("g_stop")
        .unwrap()
        .get_mut_number()
        .unwrap()
        .set("20");
    assert_eq!(original, model.snapshot());
    model.merge_global_settings(&edited);
    assert!(model.is_modified());
    model.save().unwrap();
    let (reopened, errors) = fixture.project.open_model(model.path()).unwrap();
    assert_eq!(errors, []);
    assert_eq!(model.snapshot(), reopened.snapshot());
}

#[test]
fn invalid_edits_report_errors_without_changing_existing_files_or_dirty_baselines() {
    let fixture = Fixture::new();
    let mut model = fixture
        .project
        .create_model(Utf8Path::new("models/invalid.hxm"))
        .unwrap();
    model.canvas.components = vec![instance("first", 0), instance("second", 100)];
    model.save().unwrap();
    let bytes = fs::read(model.path()).unwrap();
    model.canvas.connections.push(wire());
    model.canvas.components[1].id = component_key!("first").into();
    model.canvas.components[1].position.x = 0;
    let errors = model.validate().unwrap_err();
    assert_errors(&fixture.project, &errors);
    let keys: Vec<_> = errors
        .iter()
        .map(|message| message.translate_data().message_key().as_str())
        .collect();
    assert!(keys.contains(&"files_duplicate_component_id"));
    assert!(keys.contains(&"files_canvas_overlap"));
    assert_eq!(model.save().unwrap_err(), errors);
    assert_eq!(fs::read(model.path()).unwrap(), bytes);
    assert!(model.is_modified());
    model.canvas.components[1] = instance("second", 100);
    model.canvas.connections.clear();
    assert!(!model.is_modified());
}

#[test]
fn invalid_component_interfaces_can_be_repaired_before_saving() {
    let fixture = Fixture::new();
    let mut component = fixture
        .project
        .create_component(Utf8Path::new("components/invalid.hxc"))
        .unwrap();
    component.interface_components.push(InterfaceComponent {
        id: component_key!("inlet").into(),
        port: port_key!("input").into(),
        position: Position::default(),
        rotation: Rotation::Degrees0,
    });
    assert_errors(&fixture.project, &component.save().unwrap_err());
    assert!(!fixture.project.components_dir().exists());
    component.ports = instance("unused", 0).ports;
    component.gui_metadata.dimensions = Dimension {
        width: 40,
        height: 40,
    };
    component.save().unwrap();
    let bytes = fs::read(component.path()).unwrap();
    component.ports.push(component.ports[0].clone());
    component.interface_components.push(InterfaceComponent {
        id: component_key!("other").into(),
        position: Position { x: 100, y: 0 },
        ..component.interface_components[0].clone()
    });
    let errors = component.validate().unwrap_err();
    assert_errors(&fixture.project, &errors);
    assert_eq!(component.save().unwrap_err(), errors);
    assert_eq!(fs::read(component.path()).unwrap(), bytes);
    component.ports.pop();
    component.interface_components.pop();
    assert!(!component.is_modified());
}

#[test]
fn opening_semantically_invalid_models_retains_data_and_diagnostics_for_repair() {
    let fixture = Fixture::new();
    let mut model = fixture
        .project
        .create_model(Utf8Path::new("invalid.hxm"))
        .unwrap();
    model.canvas.components = vec![instance("first", 0), instance("second", 100)];
    model.canvas.connections.push(wire());
    model.save().unwrap();
    let mut json: Value = serde_json::from_slice(&fs::read(model.path()).unwrap()).unwrap();
    json["model"]["components"][1]["id"] = json!("first");
    fs::write(model.path(), serde_json::to_vec(&json).unwrap()).unwrap();
    let bytes = fs::read(model.path()).unwrap();
    let (mut reopened, errors) = fixture.project.open_model(model.path()).unwrap();
    assert_errors(&fixture.project, &errors);
    assert_eq!(reopened.canvas.components.len(), 2);
    assert!(!reopened.is_modified());
    assert_eq!(reopened.validate().unwrap_err(), errors);
    assert_eq!(reopened.save().unwrap_err(), errors);
    assert_eq!(fs::read(reopened.path()).unwrap(), bytes);
    reopened.canvas.components[1].id = component_key!("second").into();
    reopened.save().unwrap();
    assert_eq!(read_model_file(reopened.path()).unwrap().1, []);
    assert!(!reopened.is_modified());
}

#[test]
fn opening_semantically_invalid_components_retains_interface_ports_for_repair() {
    let fixture = Fixture::new();
    let mut component = fixture
        .project
        .create_component(Utf8Path::new("invalid.hxc"))
        .unwrap();
    component.ports = instance("unused", 0).ports;
    component.save().unwrap();
    let mut json: Value = serde_json::from_slice(&fs::read(component.path()).unwrap()).unwrap();
    json["component"]["interface_components"] = json!([{
        "id": "inlet", "port": "missing", "position": {"x": 0, "y": 0}, "rotation": 0
    }]);
    fs::write(component.path(), serde_json::to_vec(&json).unwrap()).unwrap();
    let (mut reopened, errors) = fixture.project.open_component(component.path()).unwrap();
    assert_errors(&fixture.project, &errors);
    assert!(!reopened.is_modified());
    assert_eq!(reopened.validate().unwrap_err(), errors);
    reopened.interface_components[0].port = port_key!("input").into();
    reopened.save().unwrap();
    assert_eq!(read_component_file(reopened.path(), None).unwrap().1, []);
    assert!(!reopened.is_modified());
}

#[test]
fn malformed_files_and_existing_destinations_return_localized_errors() {
    let fixture = Fixture::new();
    let existing = fixture.root.join("existing");
    fs::write(&existing, b"not a document").unwrap();
    assert_errors(
        &fixture.project,
        &[fixture.project.create_model(&existing).unwrap_err()],
    );
    assert_errors(
        &fixture.project,
        &[fixture.project.create_component(&existing).unwrap_err()],
    );
    assert_errors(
        &fixture.project,
        &[fixture.project.create_model(&fixture.root).unwrap_err()],
    );
    assert_errors(
        &fixture.project,
        &[fixture.project.create_model(Utf8Path::new("")).unwrap_err()],
    );
    assert_errors(
        &fixture.project,
        &[fixture.project.open_model(&existing).unwrap_err()],
    );
    assert_errors(
        &fixture.project,
        &[fixture.project.open_component(&existing).unwrap_err()],
    );
    assert_errors(
        &fixture.project,
        &[fixture
            .project
            .open_model(Utf8Path::new("missing"))
            .unwrap_err()],
    );
    assert_eq!(fs::read(&existing).unwrap(), b"not a document");
}

#[test]
fn failed_filesystem_writes_preserve_dirty_state_and_allow_retry() {
    let fixture = Fixture::new();
    let mut model = fixture
        .project
        .create_model(Utf8Path::new("blocked/model.hxm"))
        .unwrap();
    let mut component = fixture
        .project
        .create_component(Utf8Path::new("blocked/component.hxc"))
        .unwrap();
    fs::write(fixture.root.join("blocked"), b"obstruction").unwrap();
    assert_errors(&fixture.project, &model.save().unwrap_err());
    assert_errors(&fixture.project, &component.save().unwrap_err());
    assert!(model.is_modified());
    assert!(component.is_modified());
    fs::remove_file(fixture.root.join("blocked")).unwrap();
    model.save().unwrap();
    component.save().unwrap();
    assert!(!model.is_modified());
    assert!(!component.is_modified());
}

#[test]
fn snapshots_normalize_ports_and_midpoints_without_round_trip_hash_drift() {
    let fixture = Fixture::new();
    let mut component = fixture
        .project
        .create_component(Utf8Path::new("normalized.hxc"))
        .unwrap();
    component.gui_metadata.dimensions = Dimension {
        width: 10,
        height: 20,
    };
    component.ports = instance("unused", 0).ports;
    component.ports[0].x = u16::MAX;
    component.ports[0].y = u16::MAX;
    component.canvas.components = vec![instance("first", 0), instance("second", 100)];
    component.canvas.components[0].ports[0].x = u16::MAX;
    let mut connection = wire();
    connection.midpoints.insert(0, connection.midpoints[0]);
    component.canvas.connections.push(connection);
    let snapshot = component.snapshot();
    assert_eq!(snapshot.ports()[0].gui_metadata().location().x(), 10);
    assert_eq!(snapshot.ports()[0].gui_metadata().location().y(), 20);
    assert_eq!(
        snapshot.components()[0].ports()[0]
            .gui_metadata()
            .location()
            .x(),
        40
    );
    assert_eq!(snapshot.connections()[0].line().midpoints().len(), 2);
    component.save().unwrap();
    let (reopened, messages) = fixture.project.open_component(component.path()).unwrap();
    assert_eq!(messages, []);
    assert_eq!(snapshot, reopened.snapshot());
    assert!(!component.is_modified());
    assert!(!reopened.is_modified());
}
