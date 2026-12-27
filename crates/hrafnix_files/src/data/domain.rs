use super::component_instance::ComponentInstance;
use super::connection::Connection;
use super::interface_component::InterfaceComponent;
use super::metadata_general::MetadataFile;
use super::port::Port;
use super::translations::TranslationsFile;
use hrafnix_domain::constant;
use hrafnix_message::message::Message;

impl From<&super::model::ModelFile> for constant::Model {
    fn from(file: &super::model::ModelFile) -> Self {
        Self::new(
            file.metadata().into(),
            file.foreground_decorations().to_vec(),
            file.background_decorations().to_vec(),
            file.global_settings(),
            file.components().iter().map(Into::into).collect(),
            file.connections().iter().map(Into::into).collect(),
            file.translations().into(),
            file.parameter_definition().clone(),
            file.variable_definition().clone(),
            file.constraint_definition().clone(),
        )
    }
}

impl From<&constant::Model> for super::model::ModelFile {
    fn from(snapshot: &constant::Model) -> Self {
        Self::new(
            snapshot.metadata().into(),
            snapshot.foreground_decorations().to_vec(),
            snapshot.background_decorations().to_vec(),
            snapshot.global_settings(),
            snapshot.components().iter().map(Into::into).collect(),
            snapshot.connections().iter().map(Into::into).collect(),
            snapshot.translations().into(),
            snapshot.parameter_definition().clone(),
            snapshot.variable_definition().clone(),
            snapshot.constraint_definition().clone(),
        )
    }
}

impl From<&super::component::ComponentFile> for constant::Component {
    fn from(file: &super::component::ComponentFile) -> Self {
        Self::new(
            file.metadata().into(),
            file.source().clone(),
            file.gui_metadata().clone(),
            file.ports().iter().map(Into::into).collect(),
            file.foreground_decorations().to_vec(),
            file.background_decorations().to_vec(),
            file.components().iter().map(Into::into).collect(),
            file.interface_components().iter().map(Into::into).collect(),
            file.connections().iter().map(Into::into).collect(),
            file.translations().into(),
            file.parameter_definition().clone(),
            file.variable_definition().clone(),
            file.constraint_definition().clone(),
        )
    }
}

impl TryFrom<&constant::Component> for super::component::ComponentFile {
    type Error = Message;

    fn try_from(snapshot: &constant::Component) -> Result<Self, Self::Error> {
        Self::new(
            snapshot.metadata().into(),
            snapshot.source().clone(),
            snapshot.gui_metadata().clone(),
            snapshot.ports().iter().map(Into::into).collect(),
            snapshot.foreground_decorations().to_vec(),
            snapshot.background_decorations().to_vec(),
            snapshot.components().iter().map(Into::into).collect(),
            snapshot
                .interface_components()
                .iter()
                .map(Into::into)
                .collect(),
            snapshot.connections().iter().map(Into::into).collect(),
            snapshot.translations().into(),
            snapshot.parameter_definition().clone(),
            snapshot.variable_definition().clone(),
            snapshot.constraint_definition().clone(),
        )
    }
}

impl From<&MetadataFile> for constant::Metadata {
    fn from(metadata: &MetadataFile) -> Self {
        Self::new(
            metadata.display_name().clone(),
            metadata.description().clone(),
            metadata.author().clone(),
            metadata.minimum_version(),
        )
    }
}

impl From<&constant::Metadata> for MetadataFile {
    fn from(metadata: &constant::Metadata) -> Self {
        Self::new(
            metadata.display_name().clone(),
            metadata.description().clone(),
            metadata.author().clone(),
            metadata.minimum_version(),
        )
    }
}

impl From<constant::Metadata> for MetadataFile {
    fn from(metadata: constant::Metadata) -> Self {
        Self::from(&metadata)
    }
}

impl From<&TranslationsFile> for constant::Translations {
    fn from(translations: &TranslationsFile) -> Self {
        Self::new(
            translations.language().clone(),
            translations.translations().clone(),
        )
    }
}

impl From<&constant::Translations> for TranslationsFile {
    fn from(translations: &constant::Translations) -> Self {
        Self::new(
            translations.language().clone(),
            translations.translations().clone(),
        )
    }
}

impl From<constant::Translations> for TranslationsFile {
    fn from(translations: constant::Translations) -> Self {
        Self::from(&translations)
    }
}

impl From<&Port> for constant::Port {
    fn from(port: &Port) -> Self {
        Self::new(
            port.id().clone(),
            port.display_name().clone(),
            port.port_type(),
            *port.gui_metadata(),
            port.required(),
        )
    }
}

impl From<&constant::Port> for Port {
    fn from(port: &constant::Port) -> Self {
        Self::new(
            port.id().clone(),
            port.display_name().clone(),
            port.port_type(),
            *port.gui_metadata(),
            port.required(),
        )
    }
}

impl From<constant::Port> for Port {
    fn from(port: constant::Port) -> Self {
        Self::from(&port)
    }
}

impl From<&Connection> for constant::Connection {
    fn from(connection: &Connection) -> Self {
        Self::new(
            connection.source_component().clone(),
            connection.source_port().clone(),
            connection.destination_component().clone(),
            connection.destination_port().clone(),
            connection.line().clone(),
        )
    }
}

impl From<&constant::Connection> for Connection {
    fn from(connection: &constant::Connection) -> Self {
        Self::new(
            connection.source_component().clone(),
            connection.source_port().clone(),
            connection.destination_component().clone(),
            connection.destination_port().clone(),
            connection.line().clone(),
        )
    }
}

impl From<constant::Connection> for Connection {
    fn from(connection: constant::Connection) -> Self {
        Self::from(&connection)
    }
}

impl From<&InterfaceComponent> for constant::InterfaceComponent {
    fn from(interface: &InterfaceComponent) -> Self {
        Self::new(
            interface.id().clone(),
            interface.port().clone(),
            interface.position(),
            interface.rotation(),
        )
    }
}

impl From<&constant::InterfaceComponent> for InterfaceComponent {
    fn from(interface: &constant::InterfaceComponent) -> Self {
        Self::new(
            interface.id().clone(),
            interface.port().clone(),
            interface.position(),
            interface.rotation(),
        )
    }
}

impl From<constant::InterfaceComponent> for InterfaceComponent {
    fn from(interface: constant::InterfaceComponent) -> Self {
        Self::from(&interface)
    }
}

impl From<&ComponentInstance> for constant::ComponentInstance {
    fn from(instance: &ComponentInstance) -> Self {
        Self::new(
            instance.id().clone(),
            instance.source().clone(),
            instance.metadata().into(),
            instance.position(),
            instance.rotation(),
            instance.gui_metadata().clone(),
            instance.ports().iter().map(Into::into).collect(),
            instance.parameters().clone(),
            instance.variables().clone(),
            instance.constraints().clone(),
            instance.required_port_groups().to_vec(),
        )
    }
}

impl From<&constant::ComponentInstance> for ComponentInstance {
    fn from(instance: &constant::ComponentInstance) -> Self {
        Self::new(
            instance.id().clone(),
            instance.source().clone(),
            instance.metadata().into(),
            instance.position(),
            instance.rotation(),
            instance.gui_metadata().clone(),
            instance.ports().iter().map(Into::into).collect(),
            instance.parameters().clone(),
            instance.variables().clone(),
            instance.constraints().clone(),
            instance.required_port_groups().to_vec(),
        )
    }
}

impl From<constant::ComponentInstance> for ComponentInstance {
    fn from(instance: constant::ComponentInstance) -> Self {
        Self::from(&instance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_datastore::definition::{ParameterObjectDefinition, StringDefinition};
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::Icon;
    use hrafnix_domain::constant::{
        ConnectionLine, Dimension, GuiMetadata, PortGuiMetadata, PortLocation, Position, Rotation,
    };
    use hrafnix_domain::editable;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::port::{PortCausality, PortType, PowerKind};
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_keys::{ParameterKey, PortKey, component_key, port_key};
    use hrafnix_shareable_string::SharedStringStore;
    use std::collections::BTreeMap;

    #[test]
    fn whole_document_constant_snapshots_round_trip_all_fields() {
        use super::super::{component::ComponentFile, model::ModelFile};
        use hrafnix_datastore::definition::{GlobalObjectDefinition, VariableObjectDefinition};
        use hrafnix_datastore::frozen::GlobalObjectFrozen;
        use hrafnix_keys::{global_key, parameter_key, variable_key};

        let mut global_settings = GlobalObjectFrozen::new(
            GlobalObjectDefinition::builder()
                .with(
                    global_key!("g_label"),
                    StringDefinition::new_with_default("Global label", "default"),
                )
                .finish(),
        )
        .thaw();
        global_settings
            .edit_item("g_label", |item| {
                item.get_mut_string().unwrap().set("current");
                Ok(())
            })
            .unwrap();

        let model = ModelFile::new(
            metadata(),
            vec![text_decoration(
                "model_text",
                "Modell",
                Position::new(10, 20),
            )],
            vec![frame_decoration("model_frame", Position::new(0, 0))],
            &global_settings.freeze(),
            vec![
                instance(),
                instance_with_id(component_key!("other").into(), Position::new(40, 20)),
            ],
            vec![Connection::new(
                component_key!("child").into(),
                port_key!("flow").into(),
                component_key!("other").into(),
                port_key!("flow").into(),
                ConnectionLine::new(vec![Position::new(25, 15)]),
            )],
            TranslationsFile::new(
                "de".into(),
                BTreeMap::from([(
                    "Modell".into(),
                    BTreeMap::from([("en".into(), "Model".into())]),
                )]),
            ),
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_title"),
                    StringDefinition::new_with_default("Model title", "Model"),
                )
                .finish(),
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_status"),
                    StringDefinition::new_with_default("Model status", "Ready"),
                )
                .finish(),
            hrafnix_datastore::definition::ConstraintObjectDefinition::builder()
                .with(hrafnix_datastore::definition::ConstraintDefinition::new(
                    "true",
                    "always_valid",
                ))
                .finish(),
        );
        let mut snapshot = constant::Model::from(&model);
        let store = SharedStringStore::new();
        snapshot.launder(&store);
        assert!(
            snapshot
                .metadata()
                .display_name()
                .ptr_eq(&store.get("Child"))
        );
        assert_eq!(ModelFile::from(&snapshot), model);
        assert_eq!(
            snapshot.metadata().minimum_version(),
            model.metadata().minimum_version()
        );
        let component = ComponentFile::new(
            metadata(),
            ComponentSource::File {
                path: "example.hxc".into(),
            },
            GuiMetadata::new(Dimension::new(20, 20), Icon::File("example.svg".into())),
            vec![port()],
            vec![text_decoration(
                "component_text",
                "Composant",
                Position::new(15, 25),
            )],
            vec![frame_decoration("component_frame", Position::new(5, 5))],
            vec![instance()],
            vec![InterfaceComponent::new(
                component_key!("exposed").into(),
                port_key!("flow").into(),
                Position::new(100, 100),
                Rotation::Degrees0,
            )],
            vec![Connection::new(
                component_key!("child").into(),
                port_key!("flow").into(),
                component_key!("exposed").into(),
                port_key!("flow").into(),
                ConnectionLine::new(vec![Position::new(50, 50)]),
            )],
            TranslationsFile::new(
                "fr".into(),
                BTreeMap::from([(
                    "Composant".into(),
                    BTreeMap::from([("en".into(), "Component".into())]),
                )]),
            ),
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_name"),
                    StringDefinition::new_with_default("Component name", "Component"),
                )
                .finish(),
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_state"),
                    StringDefinition::new_with_default("Component state", "Idle"),
                )
                .finish(),
            hrafnix_datastore::definition::ConstraintObjectDefinition::builder()
                .with(hrafnix_datastore::definition::ConstraintDefinition::new(
                    "true",
                    "always_valid",
                ))
                .finish(),
        )
        .unwrap();
        let mut snapshot = constant::Component::from(&component);
        snapshot.launder(&store);
        assert!(
            snapshot
                .components()
                .first()
                .unwrap()
                .metadata()
                .author()
                .ptr_eq(&store.get("Author"))
        );
        let rebuilt = ComponentFile::try_from(&snapshot).unwrap();
        assert_eq!(rebuilt, component);
        assert_eq!(
            rebuilt.required_port_groups(),
            component.required_port_groups()
        );
        assert_eq!(rebuilt.file_hash(), component.file_hash());
        assert_eq!(rebuilt.interface_hash(), component.interface_hash());
    }

    fn text_decoration(id: &str, text: &str, position: Position) -> constant::ForegroundDecoration {
        constant::ForegroundDecoration::new(
            id.into(),
            position,
            Dimension::new(60, 15),
            constant::ForegroundDecorationKind::Text(constant::TextDecoration::new(
                text.into(),
                constant::FontSize::new(12),
            )),
        )
    }

    fn frame_decoration(id: &str, position: Position) -> constant::BackgroundDecoration {
        constant::BackgroundDecoration::new(
            id.into(),
            position,
            Dimension::new(80, 60),
            constant::BackgroundDecorationKind::Frame,
        )
    }

    /// Descriptive metadata with a non-default minimum version.
    fn metadata() -> MetadataFile {
        MetadataFile::new(
            "Child".into(),
            "Description".into(),
            "Author".into(),
            MinimumVersion::new(2, 3),
        )
    }

    /// A required physical port with drawing metadata.
    fn port() -> Port {
        Port::new(
            port_key!("flow").into(),
            "Flow".into(),
            PortType::Power(PowerKind::Hydraulic, PortCausality::C),
            PortGuiMetadata::new(PortLocation::new(0, 5)),
            true,
        )
    }

    /// File-backed instance containing a frozen string parameter.
    fn instance() -> ComponentInstance {
        instance_with_id(component_key!("child").into(), Position::new(-10, 20))
    }

    fn instance_with_id(id: hrafnix_keys::ComponentKey, position: Position) -> ComponentInstance {
        ComponentInstance::new(
            id,
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            metadata(),
            position,
            Rotation::Degrees90,
            GuiMetadata::new(Dimension::new(10, 20), Icon::File("child.svg".into())),
            vec![port()],
            ParameterObjectFrozen::new(
                ParameterObjectDefinition::builder()
                    .with(
                        ParameterKey::new("p_label".into()).unwrap(),
                        StringDefinition::new_with_default("Label", "original"),
                    )
                    .finish(),
            ),
            hrafnix_datastore::definition::VariableObjectDefinition::default(),
            hrafnix_datastore::definition::ConstraintObjectDefinition::default(),
            vec![vec![port_key!("flow").into()]],
        )
    }

    #[test]
    fn interface_components_round_trip_and_edit_without_changing_snapshots() {
        let original = InterfaceComponent::new(
            component_key!("entry").into(),
            port_key!("in").into(),
            Position::new(10, 20),
            Rotation::Degrees0,
        );
        let mut edited: editable::InterfaceComponent =
            constant::InterfaceComponent::from(&original).into();
        assert_eq!(
            InterfaceComponent::from(constant::InterfaceComponent::from(edited.clone())),
            original
        );
        edited.set_id(component_key!("exit").into());
        edited.set_port(port_key!("out").into());
        edited.set_position(editable::Position::new(30, 40));
        edited.set_rotation(editable::Rotation::Degrees90);
        let mut snapshot: constant::InterfaceComponent = edited.into();
        let store = SharedStringStore::new();
        snapshot.launder(&store);
        assert!(
            snapshot
                .id()
                .as_shareable_string()
                .ptr_eq(&store.get("exit"))
        );
        assert!(
            snapshot
                .port()
                .as_shareable_string()
                .ptr_eq(&store.get("out"))
        );
        let updated: InterfaceComponent = snapshot.into();
        assert_eq!(updated.id().as_str(), "exit");
        assert_eq!(updated.port().as_str(), "out");
        assert_eq!(updated.position(), Position::new(30, 40));
        assert_eq!(updated.rotation(), Rotation::Degrees90);
        assert_eq!(original.position(), Position::new(10, 20));
        assert_eq!(original.id().as_str(), "entry");
    }

    #[test]
    fn metadata_and_translations_round_trip_and_edit_without_changing_snapshots() {
        let original = metadata();
        let mut edited: editable::Metadata = constant::Metadata::from(&original).into();
        assert_eq!(
            MetadataFile::from(constant::Metadata::from(edited.clone())),
            original
        );
        edited.set_display_name("Edited".into());
        edited.set_description("New description".into());
        edited.set_author("New author".into());
        let updated = MetadataFile::from(constant::Metadata::from(edited));
        assert_eq!(updated.display_name(), "Edited");
        assert_eq!(updated.description(), "New description");
        assert_eq!(updated.author(), "New author");
        assert_eq!(updated.minimum_version(), original.minimum_version());
        assert_eq!(original.display_name(), "Child");

        let original = TranslationsFile::new(
            "en".into(),
            BTreeMap::from([(
                "Hello".into(),
                BTreeMap::from([("nl".into(), "Hallo".into())]),
            )]),
        );
        let mut edited: editable::Translations = constant::Translations::from(&original).into();
        assert_eq!(
            TranslationsFile::from(constant::Translations::from(edited.clone())),
            original
        );
        edited.set_language("en-US".into());
        edited.translations_mut().insert(
            "Goodbye".into(),
            BTreeMap::from([("nl".into(), "Tot ziens".into())]),
        );
        let updated = TranslationsFile::from(constant::Translations::from(edited));
        assert_eq!(updated.language(), "en-US");
        assert_eq!(updated.translations().len(), 2);
        assert_eq!(original.translations().len(), 1);
    }

    #[test]
    fn ports_and_connections_round_trip_and_preserve_edits() {
        let original = port();
        let mut edited: editable::Port = constant::Port::from(&original).into();
        assert_eq!(Port::from(constant::Port::from(edited.clone())), original);
        edited.set_id(port_key!("outlet").into());
        edited.set_display_name("Outlet".into());
        edited.set_port_type(PortType::Power(PowerKind::Pneumatic, PortCausality::Q));
        edited.set_required(false);
        edited
            .gui_metadata_mut()
            .set_location(editable::PortLocation::new(10, 5));
        let updated = Port::from(constant::Port::from(edited));
        assert_eq!(updated.id().as_str(), "outlet");
        assert_eq!(updated.display_name(), "Outlet");
        assert_eq!(
            updated.port_type(),
            PortType::Power(PowerKind::Pneumatic, PortCausality::Q)
        );
        assert!(!updated.required());
        assert_eq!(updated.gui_metadata().location(), PortLocation::new(10, 5));
        assert!(original.required());

        let original = Connection::new(
            component_key!("first").into(),
            port_key!("flow").into(),
            component_key!("second").into(),
            port_key!("flow").into(),
            ConnectionLine::new(vec![Position::new(-1, 2)]),
        );
        let mut edited: editable::Connection = constant::Connection::from(&original).into();
        assert_eq!(
            Connection::from(constant::Connection::from(edited.clone())),
            original
        );
        edited.set_source_component(component_key!("source").into());
        edited.set_source_port(port_key!("outlet").into());
        edited.set_destination_component(component_key!("target").into());
        edited.set_destination_port(port_key!("inlet").into());
        let point = editable::Position::new(3, 4);
        edited.line_mut().set_midpoints(vec![point, point]);
        let updated = Connection::from(constant::Connection::from(edited));
        assert_eq!(updated.source_component().as_str(), "source");
        assert_eq!(updated.source_port().as_str(), "outlet");
        assert_eq!(updated.destination_component().as_str(), "target");
        assert_eq!(updated.destination_port().as_str(), "inlet");
        assert_eq!(updated.line().midpoints(), &[Position::new(3, 4)]);
        assert_eq!(original.line().midpoints(), &[Position::new(-1, 2)]);
    }

    #[test]
    fn instances_round_trip_and_recompute_hashes_after_editing() {
        let original = instance();
        let mut edited: editable::ComponentInstance =
            constant::ComponentInstance::from(&original).into();
        assert_eq!(
            ComponentInstance::from(constant::ComponentInstance::from(edited.clone())),
            original
        );
        edited.set_id(component_key!("edited").into());
        edited.set_position(editable::Position::new(30, 40));
        edited.set_rotation(editable::Rotation::Degrees180);
        edited
            .metadata_mut()
            .set_display_name("Edited child".into());
        edited
            .gui_metadata_mut()
            .set_dimensions(editable::Dimension::new(20, 30));
        edited.ports_mut().first_mut().unwrap().set_required(false);
        edited.required_port_groups_mut().clear();
        let updated = ComponentInstance::from(constant::ComponentInstance::from(edited));
        assert_eq!(updated.id().as_str(), "edited");
        assert_eq!(updated.position(), Position::new(30, 40));
        assert_eq!(updated.rotation(), Rotation::Degrees180);
        assert_eq!(updated.metadata().display_name(), "Edited child");
        assert_eq!(updated.gui_metadata().dimensions(), Dimension::new(20, 30));
        assert!(!updated.ports().first().unwrap().required());
        assert_eq!(updated.required_port_groups(), Vec::<Vec<PortKey>>::new());
        assert_ne!(updated.interface_hash(), original.interface_hash());
        assert_ne!(updated.instance_hash(), original.instance_hash());
        assert_eq!(original.id().as_str(), "child");
    }

    #[test]
    fn frozen_parameter_edits_merge_back_and_do_not_change_interface_hashes() {
        let original = instance();
        let mut edited: editable::ComponentInstance =
            constant::ComponentInstance::from(&original).into();
        let mut parameters = edited.parameters().thaw();
        parameters
            .edit_item("p_label", |item| {
                item.get_mut_string().unwrap().set("edited");
                Ok(())
            })
            .unwrap();
        edited.merge_parameters(&parameters.freeze());
        let updated = ComponentInstance::from(constant::ComponentInstance::from(edited));
        assert_eq!(
            updated
                .parameters()
                .get("p_label")
                .unwrap()
                .get_string()
                .unwrap()
                .value(),
            "edited"
        );
        assert_eq!(
            updated.parameters().definition(),
            original.parameters().definition()
        );
        assert_eq!(updated.interface_hash(), original.interface_hash());
        assert_eq!(updated.instance_hash(), original.instance_hash());
        assert_eq!(
            original
                .parameters()
                .get("p_label")
                .unwrap()
                .get_string()
                .unwrap()
                .value(),
            "original"
        );
    }

    #[test]
    fn builtin_conversions_keep_registry_definitions_authoritative() {
        let mut edited: editable::ComponentInstance =
            constant::ComponentInstance::from(&instance()).into();
        edited.set_source(ComponentSource::Builtin {
            key: hrafnix_built_in_registry::components::mechanical::fixed_support_v1::KEY.into(),
        });
        let original = ComponentInstance::from(constant::ComponentInstance::from(edited));
        let mut edited: editable::ComponentInstance =
            constant::ComponentInstance::from(&original).into();
        edited
            .metadata_mut()
            .set_display_name("Not the builtin name".into());
        edited.ports_mut().clear();
        edited
            .required_port_groups_mut()
            .push(vec![port_key!("flow").into()]);
        assert_eq!(
            ComponentInstance::from(constant::ComponentInstance::from(edited)),
            original
        );
    }

    #[test]
    fn editable_values_launder_without_changing_contents() {
        let store = SharedStringStore::new();
        let mut instance: editable::ComponentInstance =
            constant::ComponentInstance::from(&instance()).into();
        let original = instance.clone();
        instance.launder(&store);
        assert_eq!(instance, original);
        assert!(
            instance
                .metadata()
                .display_name()
                .ptr_eq(&store.get("Child"))
        );
        assert!(
            instance
                .ports()
                .first()
                .unwrap()
                .display_name()
                .ptr_eq(&store.get("Flow"))
        );

        let mut connection = editable::Connection::new(
            component_key!("first").into(),
            port_key!("flow").into(),
            component_key!("second").into(),
            port_key!("flow").into(),
            editable::ConnectionLine::new(Vec::new()),
        );
        let original = connection.clone();
        connection.launder(&store);
        assert_eq!(connection, original);

        let mut translations = editable::Translations::new(
            "en".into(),
            BTreeMap::from([(
                "Hello".into(),
                BTreeMap::from([("nl".into(), "Hallo".into())]),
            )]),
        );
        let original = translations.clone();
        translations.launder(&store);
        assert_eq!(translations, original);
        assert!(translations.language().ptr_eq(&store.get("en")));
        let (text, targets) = translations.translations().first_key_value().unwrap();
        assert!(text.ptr_eq(&store.get("Hello")));
        let (language, translation) = targets.first_key_value().unwrap();
        assert!(language.ptr_eq(&store.get("nl")));
        assert!(translation.ptr_eq(&store.get("Hallo")));
    }

    #[test]
    fn constant_snapshots_launder_without_changing_file_data() {
        let store = SharedStringStore::new();
        let original = instance();
        let mut snapshot = constant::ComponentInstance::from(&original);
        snapshot.launder(&store);
        assert_eq!(ComponentInstance::from(snapshot.clone()), original);
        assert!(
            snapshot
                .metadata()
                .display_name()
                .ptr_eq(&store.get("Child"))
        );
        assert!(
            snapshot
                .ports()
                .first()
                .unwrap()
                .display_name()
                .ptr_eq(&store.get("Flow"))
        );

        let mut translations = constant::Translations::new(
            "en".into(),
            BTreeMap::from([(
                "Hello".into(),
                BTreeMap::from([("nl".into(), "Hallo".into())]),
            )]),
        );
        let original = translations.clone();
        translations.launder(&store);
        assert_eq!(translations, original);
        assert!(translations.language().ptr_eq(&store.get("en")));
    }
}
