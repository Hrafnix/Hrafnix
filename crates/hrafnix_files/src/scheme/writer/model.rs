use crate::data::model::ModelFile;
use crate::scheme::writer::component_instance::ComponentInstanceWriter;
use crate::scheme::writer::connection::ConnectionWriter;
use crate::scheme::writer::decoration_background::BackgroundDecorationWriter;
use crate::scheme::writer::decoration_foreground::ForegroundDecorationWriter;
use crate::scheme::writer::definition_constraint::ConstraintDefinitionWriter;
use crate::scheme::writer::definition_parameter::ParameterDefinitionWriter;
use crate::scheme::writer::definition_variable::VariableDefinitionWriter;
use crate::scheme::writer::frozen_global::GlobalFrozenWriter;
use crate::scheme::writer::metadata_general::MetadataWriter;
use crate::scheme::writer::translations::TranslationsWriter;
use serde::Serialize;

/// The current model file envelope.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct ModelWriter {
    /// Version tag identifying the serialized schema.
    file_version: String,
    /// Model contents under the named root entry.
    model: ModelDataWriter,
}

/// The current JSON representation of model contents.
#[derive(Debug, Serialize)]
struct ModelDataWriter {
    /// Descriptive information about the model.
    metadata: MetadataWriter,
    /// Parameter definitions in datastore iteration order.
    parameter_definition: ParameterDefinitionWriter,
    /// Variable definitions in datastore iteration order.
    variable_definition: VariableDefinitionWriter,
    /// Declarative constraint definitions in declaration order.
    constraint_definition: ConstraintDefinitionWriter,
    /// Decorations drawn in front of model contents.
    foreground_decorations: Vec<ForegroundDecorationWriter>,
    /// Decorations drawn behind model contents.
    background_decorations: Vec<BackgroundDecorationWriter>,
    /// Global settings in definition order with their definitions and frozen values.
    global_settings: GlobalFrozenWriter,
    /// Ordered saved component instances with unique identifiers.
    components: Vec<ComponentInstanceWriter>,
    /// Connections between component ports within the model.
    connections: Vec<ConnectionWriter>,
    /// Source language and translated text used by the model.
    translations: TranslationsWriter,
}

impl From<&ModelFile> for ModelWriter {
    fn from(model: &ModelFile) -> Self {
        Self {
            file_version: "1".to_owned(),
            model: ModelDataWriter {
                metadata: MetadataWriter::from(model.metadata()),
                parameter_definition: ParameterDefinitionWriter::from(model.parameter_definition()),
                variable_definition: VariableDefinitionWriter::from(model.variable_definition()),
                constraint_definition: ConstraintDefinitionWriter::from(
                    model.constraint_definition(),
                ),
                foreground_decorations: model
                    .foreground_decorations()
                    .iter()
                    .map(Into::into)
                    .collect(),
                background_decorations: model
                    .background_decorations()
                    .iter()
                    .map(Into::into)
                    .collect(),
                global_settings: GlobalFrozenWriter::from(model.global_settings()),
                components: model.components().iter().map(Into::into).collect(),
                translations: TranslationsWriter::from(model.translations()),
                connections: model.connections().iter().map(Into::into).collect(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ModelWriter;
    use crate::data::metadata_general::MetadataFile;
    use crate::data::model::ModelFile;
    use crate::data::translations::TranslationsFile;
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, GlobalObjectDefinition, ParameterObjectDefinition,
        VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::GlobalObjectFrozen;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn writes_version_envelope_and_required_empty_collections() {
        let model = ModelFile::new(
            MetadataFile::new(
                "Example".into(),
                "Description".into(),
                "Author".into(),
                MinimumVersion::new(1, 2),
            ),
            Vec::new(),
            Vec::new(),
            &GlobalObjectFrozen::new(GlobalObjectDefinition::builder().finish()),
            Vec::new(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::builder().finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::default(),
        );
        assert_eq!(
            serde_json::to_value(ModelWriter::from(&model)).unwrap(),
            json!({
                "file-version": "1",
                "model": {
                    "metadata": {
                        "display-name": "Example", "description": "Description", "author": "Author",
                        "minimum-version-major": 0, "minimum-version-minor": 1
                    },
                    "parameter_definition": [], "variable_definition": [],
                    "constraint_definition": [],
                    "foreground_decorations": [], "background_decorations": [],
                    "global_settings": [
                        {
                            "key": "g_start_time", "type": "number_with_units",
                            "definition": {
                                "description": "Simulation start time", "default": "0.0",
                                "constraint": {"type": "min", "min": 0.0, "inclusive": true},
                                "preferred_unit": "time_second"
                            },
                            "value": "0.0", "units": "u_time_second"
                        },
                        {
                            "key": "g_stop_time", "type": "number_with_units",
                            "definition": {
                                "description": "Simulation stop time", "default": "10.0",
                                "constraint": {"type": "min", "min": 0.0, "inclusive": false},
                                "preferred_unit": "time_second"
                            },
                            "value": "10.0", "units": "u_time_second"
                        },
                        {
                            "key": "g_time_step", "type": "number_with_units",
                            "definition": {
                                "description": "Simulation time step", "default": "0.001",
                                "constraint": {"type": "min", "min": 0.0, "inclusive": false},
                                "preferred_unit": "time_second"
                            },
                            "value": "0.001", "units": "u_time_second"
                        }
                    ], "components": [], "connections": [],
                    "translations": {"language": "en", "translations": {}}
                }
            }),
        );
    }
}
