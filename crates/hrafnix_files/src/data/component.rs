use crate::common::hash::{component_file_hash, interface_hash};
use crate::common::validate::{ValidationScope, validate_component_file};
use crate::data::component_instance::{ComponentInstance, lowest_minimum_version};
use crate::data::connection::Connection;
use crate::data::interface_component::InterfaceComponent;
use crate::data::metadata_general::MetadataFile;
use crate::data::port::Port;
use crate::data::translations::TranslationsFile;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_domain::constant::decoration_background::BackgroundDecoration;
use hrafnix_domain::constant::decoration_foreground::ForegroundDecoration;
use hrafnix_domain::constant::metadata_gui::GuiMetadata;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::PortKey;
use hrafnix_message::message::Message;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeSet;

/// Represents User component data from a Hrafnix component file.
#[derive(Debug, Clone)]
pub struct ComponentFile {
    /// Descriptive information about the component.
    metadata: MetadataFile,
    /// Unresolved provenance of the loaded component file.
    source: ComponentSource,
    /// Unrotated drawing dimensions and icon associated with the component.
    gui_metadata: GuiMetadata,
    /// Ordered functional ports and their drawing metadata.
    ports: Vec<Port>,
    /// Required exposed-port alternatives derived from the saved internal connections.
    required_port_groups: Vec<Vec<PortKey>>,
    /// Text and images drawn in front of the component's contents.
    foreground_decorations: Vec<ForegroundDecoration>,
    /// Shapes drawn behind the component's contents.
    background_decorations: Vec<BackgroundDecoration>,
    /// Ordered nested component instances with saved GUI, port, and parameter snapshots.
    components: Vec<ComponentInstance>,
    /// Internal connection points for ports exposed by this component.
    interface_components: Vec<InterfaceComponent>,
    /// Connections between component ports within the component.
    connections: Vec<Connection>,
    /// Source language and translated text used by the component.
    translations: TranslationsFile,
    /// Ordered parameter definitions, including defaults and descriptions.
    parameter_definition: ParameterObjectDefinition,
    /// Ordered variable definitions, including defaults and descriptions.
    variable_definition: VariableObjectDefinition,
    /// Ordered declarative boolean constraints.
    constraint_definition: ConstraintObjectDefinition,
    /// BLAKE3 hash of all validated component data, including source provenance.
    file_hash: [u8; 32],
    /// BLAKE3 hash of the external interface shared with matching saved instances.
    interface_hash: [u8; 32],
}

impl ComponentFile {
    /// Creates a component, replaces its minimum version with the lowest one able to
    /// open it, derives its required-port groups and port `required` flags from the
    /// internal wiring (replacing saved flags), and computes its hashes.
    ///
    /// # Errors
    ///
    /// Returns a localized error if deriving required groups exceeds the fixed expansion limit.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        metadata: MetadataFile,
        source: ComponentSource,
        gui_metadata: GuiMetadata,
        ports: Vec<Port>,
        foreground_decorations: Vec<ForegroundDecoration>,
        background_decorations: Vec<BackgroundDecoration>,
        components: Vec<ComponentInstance>,
        interface_components: Vec<InterfaceComponent>,
        connections: Vec<Connection>,
        translations: TranslationsFile,
        parameter_definition: ParameterObjectDefinition,
        variable_definition: VariableObjectDefinition,
        constraint_definition: ConstraintObjectDefinition,
    ) -> Result<Self, Message> {
        let mut metadata = metadata;
        metadata.set_minimum_version(lowest_minimum_version(&components));
        let required_port_groups = crate::common::required::derive_required_port_groups(
            &components,
            &interface_components,
            &ports,
            &connections,
        )?;
        let mut ports = ports;
        let required: BTreeSet<_> = required_port_groups.iter().flatten().collect();
        for port in &mut ports {
            port.set_required(required.contains(port.id()));
        }
        let interface_hash = interface_hash(
            &metadata,
            &gui_metadata,
            &ports,
            &parameter_definition,
            &variable_definition,
            &constraint_definition,
            &required_port_groups,
        );
        let mut foreground_decorations = foreground_decorations;
        foreground_decorations.sort_by(|a, b| a.id().cmp(b.id()));
        let mut background_decorations = background_decorations;
        background_decorations.sort_by(|a, b| a.id().cmp(b.id()));
        let mut components = components;
        components.sort_by(|a, b| a.id().cmp(b.id()));
        let mut interface_components = interface_components;
        interface_components.sort_by(|a, b| a.id().cmp(b.id()));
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
        let mut component = Self {
            metadata,
            source,
            gui_metadata,
            ports,
            required_port_groups,
            foreground_decorations,
            background_decorations,
            components,
            interface_components,
            connections,
            translations,
            parameter_definition,
            variable_definition,
            constraint_definition,
            file_hash: [0; 32],
            interface_hash,
        };
        component.file_hash = component_file_hash(&component);
        Ok(component)
    }

    /// Checks semantic and canvas invariants without modifying this snapshot or accessing disk.
    ///
    /// Uses the same validation as component file writes, plus required-port connection
    /// checks that writes skip. Reads do not run these checks.
    ///
    /// # Errors
    ///
    /// Returns all localized errors for duplicate document object or port identifiers,
    /// unknown port types, undersized component or instance dimensions (below 10x10),
    /// invalid icon references (built-in icons on component files or file-backed
    /// instances, or invalid icon file names),
    /// invalid component source file names, unknown or duplicate
    /// interface port references, unknown or incompatible connection endpoints,
    /// declared multi ports,
    /// invalid required-port groups, missing required connections (not checked by
    /// writes), and
    /// overlapping canvas elements. Overlaps are aggregated into one error with the total pair count in
    /// [`Message::occurrence_count`].
    /// Identical diagnostics are grouped in the returned [`MessageCollector`].
    pub fn validate(&self) -> Result<(), MessageCollector> {
        validate_component_file(self, ValidationScope::Full)
    }

    /// Checks semantic and canvas invariants enforced on writes without accessing disk.
    ///
    /// Matches [`write_component_file`](crate::formats::component::write_component_file):
    /// allows unsatisfied required connections so incomplete drafts can be saved.
    ///
    /// # Errors
    ///
    /// Returns all write-scope validation errors in a [`MessageCollector`].
    pub fn validate_for_write(&self) -> Result<(), MessageCollector> {
        validate_component_file(self, ValidationScope::Write)
    }

    /// Returns descriptive information. The minimum version is the current file
    /// format's requirement, raised only to the highest saved child requirement.
    #[must_use]
    pub const fn metadata(&self) -> &MetadataFile {
        &self.metadata
    }

    /// Returns the unresolved provenance of the loaded component file.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns the unrotated drawing dimensions and icon associated with the component.
    #[must_use]
    pub const fn gui_metadata(&self) -> &GuiMetadata {
        &self.gui_metadata
    }

    /// Returns the ordered functional ports and their drawing metadata.
    ///
    /// Each port's `required` flag is derived on construction from membership in
    /// [`Self::required_port_groups`]; saved flags are replaced, never preserved.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns derived external requirements (including single-port groups);
    /// connecting any group member satisfies it.
    #[must_use]
    pub fn required_port_groups(&self) -> &[Vec<PortKey>] {
        &self.required_port_groups
    }

    /// Returns the text and images drawn in front of the component's contents.
    #[must_use]
    pub fn foreground_decorations(&self) -> &[ForegroundDecoration] {
        &self.foreground_decorations
    }

    /// Returns the shapes drawn behind the component's contents.
    #[must_use]
    pub fn background_decorations(&self) -> &[BackgroundDecoration] {
        &self.background_decorations
    }

    /// Returns the ordered nested component instances with saved GUI, port, and parameter snapshots.
    #[must_use]
    pub fn components(&self) -> &[ComponentInstance] {
        &self.components
    }

    /// Returns the ordered internal connection points for exposed ports.
    #[must_use]
    pub fn interface_components(&self) -> &[InterfaceComponent] {
        &self.interface_components
    }

    /// Returns the connections between component ports within the component.
    #[must_use]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// Returns the source language and translated text used by the component.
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

    /// Returns the BLAKE3 hash of all validated component data, including source provenance.
    #[must_use]
    pub const fn file_hash(&self) -> [u8; 32] {
        self.file_hash
    }

    /// Returns the BLAKE3 hash of the external interface: metadata, GUI metadata,
    /// ports, parameter and variable definitions, declarative constraints, and
    /// derived required-port groups.
    ///
    /// Equals [`ComponentInstance::interface_hash`] for an instance whose snapshot
    /// matches this component. Source provenance affects only [`Self::file_hash`].
    #[must_use]
    pub const fn interface_hash(&self) -> [u8; 32] {
        self.interface_hash
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        for group in &mut self.required_port_groups {
            for key in group {
                key.launder(store);
            }
        }
        self.metadata.launder(store);
        self.source.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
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
        for value in &mut self.interface_components {
            value.launder(store);
        }
        for value in &mut self.connections {
            value.launder(store);
        }
    }
}

impl PartialEq for ComponentFile {
    fn eq(&self, other: &Self) -> bool {
        self.file_hash == other.file_hash
            && self.interface_hash == other.interface_hash
            && self.metadata == other.metadata
            && self.source == other.source
            && self.gui_metadata == other.gui_metadata
            && self.ports == other.ports
            && self.required_port_groups == other.required_port_groups
            && self.foreground_decorations == other.foreground_decorations
            && self.background_decorations == other.background_decorations
            && self.components == other.components
            && self.interface_components == other.interface_components
            && self.connections == other.connections
            && self.translations == other.translations
            && self.parameter_definition == other.parameter_definition
            && self.variable_definition == other.variable_definition
            && self.constraint_definition == other.constraint_definition
    }
}
