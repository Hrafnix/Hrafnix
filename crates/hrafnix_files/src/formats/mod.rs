//! Public file-format reading and writing.

/// Component file reading and writing.
pub mod component;
/// Model file reading and writing.
pub mod model;
/// Project TOML manifest reading and writing.
pub mod project;

#[cfg(test)]
mod tests {
    use super::component::write_component_file;
    use super::model::write_model_file;
    use crate::data::component::ComponentFile;
    use crate::data::component_instance::ComponentInstance;
    use crate::data::graphics::{Dimension, Position, Rotation};
    use crate::data::interface_component::InterfaceComponent;
    use crate::data::metadata_general::MetadataFile;
    use crate::data::metadata_gui::GuiMetadata;
    use crate::data::model::ModelFile;
    use crate::data::port::{Port, PortGuiMetadata, PortLocation};
    use crate::data::translations::TranslationsFile;
    use camino::Utf8PathBuf;
    use hrafnix_common::port::PortType;
    use hrafnix_common::source::ComponentSource;
    use hrafnix_datastore::definition::{
        GlobalObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen};
    use hrafnix_keys::{component_key, port_key};
    use hrafnix_message::message::{MessageCategory, MessageLevel};
    use std::collections::BTreeMap;
    use std::fs;
    use std::io::ErrorKind;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Owns only the directory and document created by the preflight test.
    #[derive(Debug)]
    struct PreflightDirectory {
        /// Unique directory relative to the test's working directory.
        path: Utf8PathBuf,
        /// File name created inside the directory.
        file_name: &'static str,
    }

    impl PreflightDirectory {
        /// Creates a unique local directory without replacing an existing path.
        fn new(file_name: &'static str) -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            loop {
                let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
                let path = Utf8PathBuf::from(format!(
                    ".hrafnix-files-preflight-test-{}-{id}",
                    std::process::id()
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self { path, file_name },
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("Failed to create test directory '{path}': {error}"),
                }
            }
        }

        /// Returns the path to the document owned by this test directory.
        fn file_path(&self) -> Utf8PathBuf {
            self.path.join(self.file_name)
        }
    }

    impl Drop for PreflightDirectory {
        fn drop(&mut self) {
            drop(fs::remove_file(self.file_path()));
            drop(fs::remove_dir(&self.path));
        }
    }

    #[test]
    fn writing_duplicate_instance_ids_preserves_the_existing_document() {
        let directory = PreflightDirectory::new("duplicate-ids.json");
        let path = directory.file_path();
        let original = b"{\"existing\":\"document\"}\n";
        for root in ["model", "component"] {
            fs::write(&path, original).unwrap();
            let metadata = MetadataFile::new("".into(), "".into(), "".into(), 0, 0);
            let source = ComponentSource::Builtin {
                name: "builtin.clock".into(),
                version: 1,
            };
            let gui_metadata =
                GuiMetadata::new(Dimension::new(0, 0), Rotation::Degrees0, "".into());
            // Construct this invalid snapshot directly to exercise write preflight validation.
            let instance = ComponentInstance::new(
                component_key!("temperature_sensor").into(),
                source.clone(),
                Position::new(0, 0),
                gui_metadata.clone(),
                Vec::new(),
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            );
            let duplicate = ComponentInstance::new(
                component_key!("temperature_sensor").into(),
                source.clone(),
                Position::new(10, 0),
                gui_metadata.clone(),
                Vec::new(),
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            );
            let instances = vec![instance, duplicate];
            let translations = TranslationsFile::new("en".into(), BTreeMap::new());
            let errors = if root == "model" {
                write_model_file(
                    ModelFile::new(
                        metadata,
                        Vec::new(),
                        Vec::new(),
                        GlobalObjectFrozen::new(GlobalObjectDefinition::default()),
                        instances,
                        Vec::new(),
                        translations,
                        ParameterObjectDefinition::default(),
                        VariableObjectDefinition::default(),
                    ),
                    &path,
                )
            } else {
                write_component_file(
                    ComponentFile::new(
                        metadata,
                        source,
                        gui_metadata,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        instances,
                        Vec::new(),
                        Vec::new(),
                        translations,
                        ParameterObjectDefinition::default(),
                        VariableObjectDefinition::default(),
                    ),
                    &path,
                )
            }
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            let error = &errors[0];

            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_duplicate_component_id"
            );
            assert_eq!(error.translate_data().message_params().len(), 1);
            assert_eq!(
                error.translate_data().message_params()["key"].as_str(),
                "temperature_sensor"
            );
            assert!(error.extra_detail().is_none());
            assert_eq!(fs::read(&path).unwrap(), original);
            let entries: Vec<_> = fs::read_dir(&directory.path)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(entries, ["duplicate-ids.json"]);
        }
    }

    #[test]
    fn writing_duplicate_port_ids_preserves_the_existing_document() {
        let directory = PreflightDirectory::new("duplicate-ids.json");
        let path = directory.file_path();
        let original = b"{\"existing\":\"document\"}\n";
        for target in ["component", "component-snapshot", "model-snapshot"] {
            fs::write(&path, original).unwrap();
            let port = Port::new(
                port_key!("flow").into(),
                PortType::Input,
                PortGuiMetadata::new(PortLocation::new(0, 0)),
            );
            let ports = vec![port.clone(), port];
            let metadata = MetadataFile::new("".into(), "".into(), "".into(), 0, 0);
            let source = ComponentSource::Builtin {
                name: "builtin.example".into(),
                version: 1,
            };
            let gui_metadata =
                GuiMetadata::new(Dimension::new(0, 0), Rotation::Degrees0, "".into());
            let instance = ComponentInstance::new(
                component_key!("example").into(),
                source.clone(),
                Position::new(0, 0),
                gui_metadata.clone(),
                if target == "component" {
                    Vec::new()
                } else {
                    ports.clone()
                },
                ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
            );
            let translations = TranslationsFile::new("en".into(), BTreeMap::new());
            let errors = if target == "model-snapshot" {
                write_model_file(
                    ModelFile::new(
                        metadata,
                        Vec::new(),
                        Vec::new(),
                        GlobalObjectFrozen::new(GlobalObjectDefinition::default()),
                        vec![instance],
                        Vec::new(),
                        translations,
                        ParameterObjectDefinition::default(),
                        VariableObjectDefinition::default(),
                    ),
                    &path,
                )
            } else {
                write_component_file(
                    ComponentFile::new(
                        metadata,
                        source,
                        gui_metadata,
                        if target == "component" {
                            ports
                        } else {
                            Vec::new()
                        },
                        Vec::new(),
                        Vec::new(),
                        vec![instance],
                        Vec::new(),
                        Vec::new(),
                        translations,
                        ParameterObjectDefinition::default(),
                        VariableObjectDefinition::default(),
                    ),
                    &path,
                )
            }
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            let error = &errors[0];
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(
                error.translate_data().message_key().as_str(),
                "files_duplicate_port_id"
            );
            assert_eq!(error.translate_data().message_params()["key"], "flow");
            assert_eq!(fs::read(&path).unwrap(), original);
            assert_eq!(fs::read_dir(&directory.path).unwrap().count(), 1);
        }
    }

    #[test]
    fn writing_invalid_interface_components_preserves_the_existing_document() {
        let directory = PreflightDirectory::new("invalid-interfaces.hxc");
        let path = directory.file_path();
        let original = b"{\"existing\":\"document\"}\n";
        let port = Port::new(
            port_key!("flow").into(),
            PortType::Input,
            PortGuiMetadata::new(PortLocation::new(0, 0)),
        );
        let source = ComponentSource::Builtin {
            name: "builtin.example".into(),
            version: 1,
        };
        let gui_metadata = GuiMetadata::new(Dimension::new(0, 0), Rotation::Degrees0, "".into());
        let instance = ComponentInstance::new(
            component_key!("heater").into(),
            source.clone(),
            Position::new(100, 0),
            gui_metadata.clone(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
        );
        let cases = [
            (
                vec![InterfaceComponent::new(
                    component_key!("heater").into(),
                    port_key!("flow").into(),
                    Position::new(0, 0),
                    Rotation::Degrees0,
                )],
                "files_duplicate_component_id",
                "heater",
            ),
            (
                vec![InterfaceComponent::new(
                    component_key!("inlet").into(),
                    port_key!("missing").into(),
                    Position::new(0, 0),
                    Rotation::Degrees0,
                )],
                "files_interface_component_unknown_port",
                "missing",
            ),
            (
                vec![
                    InterfaceComponent::new(
                        component_key!("inlet").into(),
                        port_key!("flow").into(),
                        Position::new(0, 0),
                        Rotation::Degrees0,
                    ),
                    InterfaceComponent::new(
                        component_key!("inlet_two").into(),
                        port_key!("flow").into(),
                        Position::new(10, 0),
                        Rotation::Degrees0,
                    ),
                ],
                "files_duplicate_interface_component_port",
                "flow",
            ),
        ];
        for (interfaces, expected_key, expected_param) in cases {
            fs::write(&path, original).unwrap();
            let errors = write_component_file(
                ComponentFile::new(
                    MetadataFile::new("".into(), "".into(), "".into(), 0, 0),
                    source.clone(),
                    gui_metadata.clone(),
                    vec![port.clone()],
                    Vec::new(),
                    Vec::new(),
                    vec![instance.clone()],
                    interfaces,
                    Vec::new(),
                    TranslationsFile::new("en".into(), BTreeMap::new()),
                    ParameterObjectDefinition::default(),
                    VariableObjectDefinition::default(),
                ),
                &path,
            )
            .unwrap_err();
            assert_eq!(errors.len(), 1);
            let error = &errors[0];
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(error.translate_data().message_key().as_str(), expected_key);
            assert_eq!(
                error.translate_data().message_params()["key"],
                expected_param
            );
            assert_eq!(fs::read(&path).unwrap(), original);
            assert_eq!(fs::read_dir(&directory.path).unwrap().count(), 1);
        }
    }
}
