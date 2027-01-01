use crate::common::hash::model_file_hash;
use crate::common::validate::{ValidationScope, validate_model_file};
use crate::data::component_instance::{ComponentInstance, lowest_minimum_version};
use crate::data::connection::Connection;
use crate::data::metadata_general::MetadataFile;
use crate::data::translations::TranslationsFile;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::GlobalObjectFrozen;
use hrafnix_domain::constant::decoration_background::BackgroundDecoration;
use hrafnix_domain::constant::decoration_foreground::ForegroundDecoration;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_model_settings::reconcile_model_global_settings;
use hrafnix_shareable_string::SharedStringStore;

/// Represents User Model data from a Hrafnix model file.
#[derive(Debug, Clone)]
pub struct ModelFile {
    /// Descriptive information about the model.
    metadata: MetadataFile,
    /// Text and images drawn in front of the model's contents.
    foreground_decorations: Vec<ForegroundDecoration>,
    /// Shapes drawn behind the model's contents.
    background_decorations: Vec<BackgroundDecoration>,
    /// Global settings for the model, including simulation parameters and other configuration.
    global_settings: GlobalObjectFrozen,
    /// Ordered component instances with saved GUI and parameter snapshots.
    components: Vec<ComponentInstance>,
    /// Connections between component ports within the model.
    connections: Vec<Connection>,
    /// Source language and translated text used by the model.
    translations: TranslationsFile,
    /// Ordered parameter definitions, including defaults and descriptions.
    parameter_definition: ParameterObjectDefinition,
    /// Ordered variable definitions, including defaults and descriptions.
    variable_definition: VariableObjectDefinition,
    /// Ordered declarative boolean constraints.
    constraint_definition: ConstraintObjectDefinition,
    /// BLAKE3 hash of all validated model data.
    file_hash: [u8; 32],
}

impl ModelFile {
    /// Creates a model, replaces its minimum version with the lowest one able to open
    /// it, and computes its file hash.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        metadata: MetadataFile,
        foreground_decorations: Vec<ForegroundDecoration>,
        background_decorations: Vec<BackgroundDecoration>,
        global_settings: &GlobalObjectFrozen,
        components: Vec<ComponentInstance>,
        connections: Vec<Connection>,
        translations: TranslationsFile,
        parameter_definition: ParameterObjectDefinition,
        variable_definition: VariableObjectDefinition,
        constraint_definition: ConstraintObjectDefinition,
    ) -> Self {
        let mut metadata = metadata;
        metadata.set_minimum_version(lowest_minimum_version(&components));
        let mut foreground_decorations = foreground_decorations;
        foreground_decorations.sort_by(|a, b| a.id().cmp(b.id()));
        let mut background_decorations = background_decorations;
        background_decorations.sort_by(|a, b| a.id().cmp(b.id()));
        let mut components = components;
        components.sort_by(|a, b| a.id().cmp(b.id()));
        let mut connections = connections;
        connections.sort_by(|a, b| {
            (
                a.source_component(),
                a.source_port(),
                a.destination_component(),
                a.destination_port(),
            )
                .cmp(&(
                    b.source_component(),
                    b.source_port(),
                    b.destination_component(),
                    b.destination_port(),
                ))
        });
        let mut model = Self {
            metadata,
            foreground_decorations,
            background_decorations,
            global_settings: reconcile_model_global_settings(global_settings),
            components,
            connections,
            translations,
            parameter_definition,
            variable_definition,
            constraint_definition,
            file_hash: [0; 32],
        };
        model.file_hash = model_file_hash(&model);
        model
    }

    /// Checks semantic and canvas invariants without modifying this snapshot or accessing disk.
    ///
    /// Uses the same validation as model file writes, plus required-port connection
    /// checks that writes skip. Reads do not run these checks.
    ///
    /// # Errors
    ///
    /// Returns all localized errors for duplicate document object or port identifiers,
    /// unknown port types, undersized component instance dimensions (below 10x10),
    /// invalid instance icon references (built-in icons on file-backed instances or
    /// invalid icon file names),
    /// invalid component source file names, unknown or incompatible
    /// connection endpoints, invalid required-port groups, missing required
    /// connections (not checked by writes), and overlapping canvas elements. Overlaps are aggregated
    /// into one error with the total pair count in
    /// [`Message::occurrence_count`](hrafnix_message::message::Message::occurrence_count).
    /// Identical diagnostics are grouped in the returned [`MessageCollector`].
    pub fn validate(&self) -> Result<(), MessageCollector> {
        validate_model_file(self, ValidationScope::Full)
    }

    /// Checks semantic and canvas invariants enforced on writes without accessing disk.
    ///
    /// Matches [`write_model_file`](crate::formats::model::write_model_file): allows
    /// unsatisfied required connections so incomplete drafts can be saved.
    ///
    /// # Errors
    ///
    /// Returns all write-scope validation errors in a [`MessageCollector`].
    pub fn validate_for_write(&self) -> Result<(), MessageCollector> {
        validate_model_file(self, ValidationScope::Write)
    }

    /// Returns descriptive information. The minimum version is the current file
    /// format's requirement, raised only to the highest saved child requirement.
    #[must_use]
    pub const fn metadata(&self) -> &MetadataFile {
        &self.metadata
    }

    /// Returns the text and images drawn in front of the model's contents.
    #[must_use]
    pub fn foreground_decorations(&self) -> &[ForegroundDecoration] {
        &self.foreground_decorations
    }

    /// Returns the shapes drawn behind the model's contents.
    #[must_use]
    pub fn background_decorations(&self) -> &[BackgroundDecoration] {
        &self.background_decorations
    }

    /// Returns the global settings for the model.
    #[must_use]
    pub const fn global_settings(&self) -> &GlobalObjectFrozen {
        &self.global_settings
    }

    /// Returns the ordered component instances with saved GUI and parameter snapshots.
    #[must_use]
    pub fn components(&self) -> &[ComponentInstance] {
        &self.components
    }

    /// Returns the connections between component ports within the model.
    #[must_use]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// Returns the source language and translated text used by the model.
    #[must_use]
    pub const fn translations(&self) -> &TranslationsFile {
        &self.translations
    }

    /// Returns the ordered parameter definitions, including defaults and descriptions.
    #[must_use]
    pub const fn parameter_definition(&self) -> &ParameterObjectDefinition {
        &self.parameter_definition
    }

    /// Returns the ordered variable definitions, including defaults and descriptions.
    #[must_use]
    pub const fn variable_definition(&self) -> &VariableObjectDefinition {
        &self.variable_definition
    }

    /// Returns the ordered declarative boolean constraints.
    #[must_use]
    pub const fn constraint_definition(&self) -> &ConstraintObjectDefinition {
        &self.constraint_definition
    }

    /// Returns the BLAKE3 hash of all validated model data.
    #[must_use]
    pub const fn file_hash(&self) -> [u8; 32] {
        self.file_hash
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.metadata.launder(store);
        self.global_settings.launder(store);
        self.translations.launder(store);
        self.parameter_definition.launder(store);
        self.variable_definition.launder(store);
        self.constraint_definition.launder(store);
        for value in &mut self.foreground_decorations {
            value.launder(store);
        }
        for value in &mut self.background_decorations {
            value.launder(store);
        }
        for value in &mut self.components {
            value.launder(store);
        }
        for value in &mut self.connections {
            value.launder(store);
        }
    }
}

impl PartialEq for ModelFile {
    fn eq(&self, other: &Self) -> bool {
        self.file_hash == other.file_hash
            && self.metadata == other.metadata
            && self.foreground_decorations == other.foreground_decorations
            && self.background_decorations == other.background_decorations
            && self.global_settings == other.global_settings
            && self.components == other.components
            && self.connections == other.connections
            && self.translations == other.translations
            && self.parameter_definition == other.parameter_definition
            && self.variable_definition == other.variable_definition
            && self.constraint_definition == other.constraint_definition
    }
}

#[cfg(test)]
mod tests {
    use super::ModelFile;
    use crate::data::component_instance::tests::instance_requiring;
    use crate::data::metadata_general::MetadataFile;
    use crate::data::translations::TranslationsFile;
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, GlobalObjectDefinition, ParameterObjectDefinition,
        VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::GlobalObjectFrozen;
    use hrafnix_domain::minimum_version::MinimumVersion;
    use std::collections::BTreeMap;

    fn model(saved: MinimumVersion, children: &[MinimumVersion]) -> ModelFile {
        ModelFile::new(
            MetadataFile::new("".into(), "".into(), "".into(), saved),
            Vec::new(),
            Vec::new(),
            &GlobalObjectFrozen::new(GlobalObjectDefinition::builder().finish()),
            children.iter().copied().map(instance_requiring).collect(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::builder().finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::default(),
        )
    }

    #[test]
    fn saved_versions_are_replaced_and_lower_again_when_children_are_removed() {
        let raised = model(MinimumVersion::new(0, 0), &[MinimumVersion::new(2, 0)]);
        assert_eq!(
            raised.metadata().minimum_version(),
            MinimumVersion::new(2, 0)
        );
        let removed = model(raised.metadata().minimum_version(), &[]);
        assert_eq!(
            removed.metadata().minimum_version(),
            MinimumVersion::new(0, 1)
        );
        let higher_saved = model(MinimumVersion::new(9, 9), &[MinimumVersion::new(2, 0)]);
        assert_eq!(
            higher_saved.metadata().minimum_version(),
            MinimumVersion::new(2, 0)
        );
        assert_eq!(higher_saved.file_hash(), raised.file_hash());
    }
}
