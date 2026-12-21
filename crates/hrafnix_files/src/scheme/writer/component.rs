use crate::data::component::ComponentFile;
use crate::scheme::writer::component_instance::ComponentInstanceWriter;
use crate::scheme::writer::connection::ConnectionWriter;
use crate::scheme::writer::decoration_background::BackgroundDecorationWriter;
use crate::scheme::writer::decoration_foreground::ForegroundDecorationWriter;
use crate::scheme::writer::definition_constraint::ConstraintDefinitionWriter;
use crate::scheme::writer::definition_parameter::ParameterDefinitionWriter;
use crate::scheme::writer::definition_variable::VariableDefinitionWriter;
use crate::scheme::writer::interface_component::InterfaceComponentWriter;
use crate::scheme::writer::metadata_general::MetadataWriter;
use crate::scheme::writer::metadata_gui::GuiMetadataWriter;
use crate::scheme::writer::port::PortWriter;
use crate::scheme::writer::translations::TranslationsWriter;
use serde::Serialize;

/// The current component file envelope.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct ComponentWriter {
    /// Version tag identifying the serialized schema.
    file_version: String,
    /// Component contents under the named root entry.
    component: ComponentDataWriter,
}

/// The current JSON representation of component contents.
#[derive(Debug, Serialize)]
struct ComponentDataWriter {
    /// Descriptive information about the component.
    metadata: MetadataWriter,
    /// Unrotated drawing dimensions and icon associated with the component.
    gui_metadata: GuiMetadataWriter,
    /// Ordered functional ports and their drawing metadata.
    ports: Vec<PortWriter>,
    /// Parameter definitions in datastore iteration order.
    parameter_definition: ParameterDefinitionWriter,
    /// Variable definitions in datastore iteration order.
    variable_definition: VariableDefinitionWriter,
    /// Declarative constraint definitions in declaration order.
    constraint_definition: ConstraintDefinitionWriter,
    /// Decorations drawn in front of component contents.
    foreground_decorations: Vec<ForegroundDecorationWriter>,
    /// Decorations drawn behind component contents.
    background_decorations: Vec<BackgroundDecorationWriter>,
    /// Ordered saved nested instances with unique identifiers.
    components: Vec<ComponentInstanceWriter>,
    /// Internal connection points for ports exposed by this component.
    interface_components: Vec<InterfaceComponentWriter>,
    /// Connections between component ports within the component.
    connections: Vec<ConnectionWriter>,
    /// Source language and translated text used by the component.
    translations: TranslationsWriter,
}

impl From<&ComponentFile> for ComponentWriter {
    fn from(component: &ComponentFile) -> Self {
        Self {
            file_version: "1".to_owned(),
            component: ComponentDataWriter {
                metadata: MetadataWriter::from(component.metadata()),
                gui_metadata: GuiMetadataWriter::from(component.gui_metadata()),
                ports: component
                    .ports()
                    .iter()
                    .map(|port| PortWriter::new(port, component.gui_metadata().dimensions()))
                    .collect(),
                parameter_definition: ParameterDefinitionWriter::from(
                    component.parameter_definition(),
                ),
                variable_definition: VariableDefinitionWriter::from(
                    component.variable_definition(),
                ),
                constraint_definition: ConstraintDefinitionWriter::from(
                    component.constraint_definition(),
                ),
                foreground_decorations: component
                    .foreground_decorations()
                    .iter()
                    .map(Into::into)
                    .collect(),
                background_decorations: component
                    .background_decorations()
                    .iter()
                    .map(Into::into)
                    .collect(),
                translations: TranslationsWriter::from(component.translations()),
                components: component.components().iter().map(Into::into).collect(),
                interface_components: component
                    .interface_components()
                    .iter()
                    .map(Into::into)
                    .collect(),
                connections: component.connections().iter().map(Into::into).collect(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentWriter;
    use crate::data::component::ComponentFile;
    use crate::data::metadata_general::MetadataFile;
    use crate::data::translations::TranslationsFile;
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_domain::constant::dimension::Dimension;
    use hrafnix_domain::constant::metadata_gui::GuiMetadata;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use hrafnix_domain::source::ComponentSource;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn writes_version_envelope_and_required_empty_collections() {
        let component = ComponentFile::new(
            MetadataFile::new(
                "Example".into(),
                "Description".into(),
                "Author".into(),
                MinimumVersion::new(1, 2),
            ),
            ComponentSource::File {
                path: "example.hxc".into(),
            },
            GuiMetadata::new(
                Dimension::new(10, 20),
                hrafnix_domain::Icon::File("icon.svg".into()),
            ),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::builder().finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::default(),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(ComponentWriter::from(&component)).unwrap(),
            json!({
                "file-version": "1",
                "component": {
                    "metadata": {
                        "display-name": "Example", "description": "Description", "author": "Author",
                        "minimum-version-major": 0, "minimum-version-minor": 1
                    },
                    "gui_metadata": {
                        "dimensions": {"width": 10, "height": 20},
                        "icon": {"type": "file", "path": "icon.svg"}
                    },
                    "ports": [],
                    "parameter_definition": [], "variable_definition": [],
                    "constraint_definition": [],
                    "foreground_decorations": [], "background_decorations": [],
                    "components": [], "interface_components": [], "connections": [],
                    "translations": {"language": "en", "translations": {}}
                }
            }),
        );
    }
}
