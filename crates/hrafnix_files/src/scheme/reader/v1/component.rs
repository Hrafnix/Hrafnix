use crate::common::deserialize::{deserialize_object, deserialize_objects};
use crate::data::component::ComponentFile;
use crate::scheme::reader::v1::component_instance::{
    ComponentInstanceReaderV1, convert_component_instances,
};
use crate::scheme::reader::v1::connection::ConnectionReaderV1;
use crate::scheme::reader::v1::decoration_background::BackgroundDecorationReaderV1;
use crate::scheme::reader::v1::decoration_foreground::ForegroundDecorationReaderV1;
use crate::scheme::reader::v1::definition_constraint::ConstraintDefinitionReaderV1;
use crate::scheme::reader::v1::definition_parameter::ParameterDefinitionReaderV1;
use crate::scheme::reader::v1::definition_variable::VariableDefinitionReaderV1;
use crate::scheme::reader::v1::interface_component::InterfaceComponentReaderV1;
use crate::scheme::reader::v1::metadata_general::MetadataReaderV1;
use crate::scheme::reader::v1::metadata_gui::GuiMetadataReaderV1;
use crate::scheme::reader::v1::port::{PortReaderV1, convert_ports};
use crate::scheme::reader::v1::translations::TranslationsReaderV1;
use hrafnix_domain::constant::metadata_gui::GuiMetadata;
use hrafnix_domain::source::ComponentSource;
use hrafnix_message::message::Message;
use serde::Deserialize;

/// The version 1 JSON representation of a component.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ComponentReaderV1 {
    /// Descriptive information about the component.
    #[serde(deserialize_with = "deserialize_object")]
    metadata: MetadataReaderV1,
    /// Unrotated drawing dimensions and icon associated with the component.
    #[serde(deserialize_with = "deserialize_object")]
    gui_metadata: GuiMetadataReaderV1,
    /// Ordered functional port definitions and their drawing metadata.
    #[serde(deserialize_with = "deserialize_objects")]
    ports: Vec<PortReaderV1>,
    /// Required to be ordered parameter-definition array.
    parameter_definition: ParameterDefinitionReaderV1,
    /// Required to be ordered variable-definition array.
    variable_definition: VariableDefinitionReaderV1,
    /// Required to be ordered declarative constraint-definition array.
    constraint_definition: ConstraintDefinitionReaderV1,
    /// Decorations drawn in front of component contents.
    #[serde(deserialize_with = "deserialize_objects")]
    foreground_decorations: Vec<ForegroundDecorationReaderV1>,
    /// Decorations drawn behind component contents.
    #[serde(deserialize_with = "deserialize_objects")]
    background_decorations: Vec<BackgroundDecorationReaderV1>,
    /// Ordered nested component instances with unique identifiers.
    #[serde(deserialize_with = "deserialize_objects")]
    components: Vec<ComponentInstanceReaderV1>,
    /// Internal connection points for ports exposed by this component.
    #[serde(deserialize_with = "deserialize_objects")]
    interface_components: Vec<InterfaceComponentReaderV1>,
    /// Connections between component ports within the component.
    #[serde(deserialize_with = "deserialize_objects")]
    connections: Vec<ConnectionReaderV1>,
    /// Source language and translated text used by the component.
    #[serde(deserialize_with = "deserialize_object")]
    translations: TranslationsReaderV1,
}

impl ComponentReaderV1 {
    /// Converts a version 1 component reader into a component file without
    /// running semantic or canvas validation.
    ///
    /// # Errors
    ///
    /// Returns a localized error if the contained data cannot be converted.
    pub(crate) fn try_into_component_file(
        self,
        source: ComponentSource,
    ) -> Result<ComponentFile, Message> {
        let gui_metadata: GuiMetadata = self.gui_metadata.into();
        let ports = convert_ports(self.ports, gui_metadata.dimensions())?;
        let components = convert_component_instances(self.components)?;
        let interface_components = self
            .interface_components
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<Vec<_>, _>>()?;
        ComponentFile::new(
            self.metadata.into(),
            source,
            gui_metadata,
            ports,
            self.foreground_decorations
                .into_iter()
                .map(Into::into)
                .collect(),
            self.background_decorations
                .into_iter()
                .map(Into::into)
                .collect(),
            components,
            interface_components,
            self.connections
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            self.translations.try_into()?,
            self.parameter_definition.try_into()?,
            self.variable_definition.try_into()?,
            self.constraint_definition.try_into()?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::ComponentReaderV1;
    use crate::common::deserialize::RootObject;
    use hrafnix_domain::source::ComponentSource;
    use serde_json::{Value, json};

    /// Minimal component contents, without populated nested schemas.
    fn contents() -> Value {
        json!({
            "metadata": {
                "display-name": "Example", "description": "", "author": "",
                "minimum-version-major": 0, "minimum-version-minor": 0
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
        })
    }

    #[test]
    fn converts_minimal_component_and_attaches_supplied_source() {
        let reader: RootObject<ComponentReaderV1> = serde_json::from_value(contents()).unwrap();
        let source = ComponentSource::File {
            path: "example.hxc".into(),
        };
        let component = reader
            .document
            .try_into_component_file(source.clone())
            .unwrap();
        assert_eq!(component.validate(), Ok(()));
        assert_eq!(component.source(), &source);
        assert_eq!(component.metadata().display_name(), "Example");
        assert_eq!(component.components(), &[]);
        assert_eq!(component.connections(), &[]);
    }

    #[test]
    fn requires_all_fields_and_rejects_unknown_fields() {
        let value = contents();
        for field in value.as_object().unwrap().keys() {
            let mut invalid = value.clone();
            invalid.as_object_mut().unwrap().remove(field);
            assert!(
                serde_json::from_value::<RootObject<ComponentReaderV1>>(invalid).is_err(),
                "{field}"
            );
        }
        let mut invalid = value;
        invalid["unknown"] = json!(true);
        assert!(serde_json::from_value::<RootObject<ComponentReaderV1>>(invalid).is_err());
    }
}
