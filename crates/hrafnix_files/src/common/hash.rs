use crate::data::component::ComponentFile;
use crate::data::component_instance::ComponentInstance;
use crate::data::connection::Connection;
use crate::data::interface_component::InterfaceComponent;
use crate::data::metadata_general::MetadataFile;
use crate::data::model::ModelFile;
use crate::data::port::Port;
use crate::data::translations::TranslationsFile;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_domain::Icon;
use hrafnix_domain::constant::decoration_background::{
    BackgroundDecoration, BackgroundDecorationKind,
};
use hrafnix_domain::constant::decoration_foreground::{
    ForegroundDecoration, ForegroundDecorationKind, ImageFit,
};
use hrafnix_domain::constant::metadata_gui::GuiMetadata;
use hrafnix_domain::constant::{dimension::Dimension, position::Position, rotation::Rotation};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::PortType;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::PortKey;

/// Hashes all validated component data, including its unresolved provenance.
pub(crate) fn component_file_hash(component: &ComponentFile) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"ComponentFile");
    hasher.update(&component.interface_hash());
    update_source_hash(&mut hasher, component.source());
    update_foreground_decorations_hash(&mut hasher, component.foreground_decorations());
    update_background_decorations_hash(&mut hasher, component.background_decorations());
    update_components_hash(&mut hasher, component.components());
    update_interface_components_hash(&mut hasher, component.interface_components());
    update_connections_hash(&mut hasher, component.connections());
    update_translations_hash(&mut hasher, component.translations());
    *hasher.finalize().as_bytes()
}

/// Hashes all validated model data.
pub(crate) fn model_file_hash(model: &ModelFile) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"ModelFile");
    update_metadata_hash(&mut hasher, model.metadata());
    hasher.update(&model.parameter_definition().hash());
    hasher.update(&model.variable_definition().hash());
    hasher.update(&model.constraint_definition().hash());
    hasher.update(&model.global_settings().definition().hash());
    hasher.update(&model.global_settings().hash());
    update_foreground_decorations_hash(&mut hasher, model.foreground_decorations());
    update_background_decorations_hash(&mut hasher, model.background_decorations());
    update_components_hash(&mut hasher, model.components());
    update_connections_hash(&mut hasher, model.connections());
    update_translations_hash(&mut hasher, model.translations());
    *hasher.finalize().as_bytes()
}

/// Hashes the external interface shared by a component definition and its saved instances.
///
/// A file-backed instance whose snapshot matches its child component has an equal
/// hash. Instance provenance and placement are excluded.
pub(crate) fn interface_hash(
    metadata: &MetadataFile,
    gui_metadata: &GuiMetadata,
    ports: &[Port],
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    constraint_definition: &ConstraintObjectDefinition,
    required_port_groups: &[Vec<PortKey>],
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"ComponentInterface");
    update_metadata_hash(&mut hasher, metadata);
    update_gui_metadata_hash(&mut hasher, gui_metadata);
    update_ports_hash(&mut hasher, ports);
    hasher.update(&parameter_definition.hash());
    hasher.update(&variable_definition.hash());
    hasher.update(&constraint_definition.hash());
    update_port_groups_hash(&mut hasher, required_port_groups);
    *hasher.finalize().as_bytes()
}

/// Hashes an instance's shared interface together with its source and rotation.
pub(crate) fn instance_hash(
    interface_hash: [u8; 32],
    source: &ComponentSource,
    rotation: Rotation,
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"ComponentInstance");
    hasher.update(&interface_hash);
    update_source_hash(&mut hasher, source);
    hasher.update(&rotation.degrees().to_le_bytes());
    *hasher.finalize().as_bytes()
}

/// Adds file metadata to a hash.
fn update_metadata_hash(hasher: &mut blake3::Hasher, metadata: &MetadataFile) {
    hasher.update(b"MetadataFile");
    update_string_hash(hasher, metadata.display_name().as_str());
    update_string_hash(hasher, metadata.description().as_str());
    update_string_hash(hasher, metadata.author().as_str());
    update_minimum_version_hash(hasher, metadata.minimum_version());
}

/// Adds both parts of a minimum Hrafnix version to a hash.
fn update_minimum_version_hash(hasher: &mut blake3::Hasher, minimum_version: MinimumVersion) {
    hasher.update(&minimum_version.major().to_le_bytes());
    hasher.update(&minimum_version.minor().to_le_bytes());
}

/// Adds unresolved component provenance to a hash.
fn update_source_hash(hasher: &mut blake3::Hasher, source: &ComponentSource) {
    match source {
        ComponentSource::ExternalFile { package, path } => {
            hasher.update(&[0]);
            hasher.update(b"ExternalFile");
            update_string_hash(hasher, package.name().as_str());
            hasher.update(&package.version().major().to_le_bytes());
            hasher.update(&package.version().minor().to_le_bytes());
            hasher.update(&package.version().patch().to_le_bytes());
            update_string_hash(hasher, path.as_str());
        }
        ComponentSource::File { path } => {
            hasher.update(&[1]);
            hasher.update(b"File");
            update_string_hash(hasher, path.as_str());
        }
        ComponentSource::Builtin { key } => {
            hasher.update(&[2]);
            hasher.update(b"Builtin");
            update_string_hash(hasher, key.plugin().as_str());
            update_string_hash(hasher, key.component_key().as_str());
            hasher.update(&key.version().to_le_bytes());
        }
    }
}

/// Adds component drawing metadata to a hash.
fn update_gui_metadata_hash(hasher: &mut blake3::Hasher, metadata: &GuiMetadata) {
    hasher.update(b"GuiMetadata");
    hasher.update(&metadata.dimensions().width().to_le_bytes());
    hasher.update(&metadata.dimensions().height().to_le_bytes());
    match metadata.icon() {
        Icon::File(path) => {
            hasher.update(&[0]);
            update_string_hash(hasher, path.as_str());
        }
        Icon::Builtin => {
            hasher.update(&[1]);
        }
    }
}

/// Adds ordered functional ports and their drawing metadata to a hash.
fn update_ports_hash(hasher: &mut blake3::Hasher, ports: &[Port]) {
    update_length_hash(hasher, ports.len());
    for port in ports {
        update_string_hash(hasher, port.id().as_str());
        update_string_hash(hasher, port.display_name().as_str());
        hasher.update(&[u8::from(port.required())]);
        hasher.update(&[port_type_discriminant(port.port_type())]);
        let domain = match port.port_type() {
            PortType::Input(kind)
            | PortType::Output(kind)
            | PortType::BidirectionalSignal(kind)
            | PortType::InputMulti(kind) => kind.as_str(),
            PortType::Power(kind, _)
            | PortType::PowerMulti(kind, _)
            | PortType::PowerRead(kind) => kind.as_str(),
            PortType::PetriNet(_) | PortType::PetriNetMulti(_) => "petri_net",
            PortType::Unknown => "unknown",
        };
        update_string_hash(hasher, domain);
        hasher.update(&port.gui_metadata().location().x().to_le_bytes());
        hasher.update(&port.gui_metadata().location().y().to_le_bytes());
    }
}

/// Adds ordered foreground decorations and their styles to a hash.
fn update_foreground_decorations_hash(
    hasher: &mut blake3::Hasher,
    decorations: &[ForegroundDecoration],
) {
    update_length_hash(hasher, decorations.len());
    for decoration in decorations {
        update_string_hash(hasher, decoration.id().as_str());
        update_position_hash(hasher, decoration.position());
        update_dimension_hash(hasher, decoration.dimensions());
        match decoration.kind() {
            ForegroundDecorationKind::Text(text) => {
                hasher.update(&[0]);
                update_string_hash(hasher, text.text().as_str());
                hasher.update(&text.font_size().size().to_le_bytes());
            }
            ForegroundDecorationKind::Image(image) => {
                hasher.update(&[1]);
                update_string_hash(hasher, image.path().as_str());
                hasher.update(&[match image.fit() {
                    ImageFit::Contain => 0,
                    ImageFit::Cover => 1,
                    ImageFit::Fill => 2,
                }]);
            }
        }
    }
}

/// Adds ordered background decorations to a hash.
fn update_background_decorations_hash(
    hasher: &mut blake3::Hasher,
    decorations: &[BackgroundDecoration],
) {
    update_length_hash(hasher, decorations.len());
    for decoration in decorations {
        update_string_hash(hasher, decoration.id().as_str());
        update_position_hash(hasher, decoration.position());
        update_dimension_hash(hasher, decoration.dimensions());
        hasher.update(&[match decoration.kind() {
            BackgroundDecorationKind::Frame => 0,
        }]);
    }
}

/// Adds ordered instances, including their saved interfaces and expressions.
fn update_components_hash(hasher: &mut blake3::Hasher, components: &[ComponentInstance]) {
    update_length_hash(hasher, components.len());
    for component in components {
        update_string_hash(hasher, component.id().as_str());
        update_port_groups_hash(hasher, component.required_port_groups());
        update_source_hash(hasher, component.source());
        update_metadata_hash(hasher, component.metadata());
        update_position_hash(hasher, component.position());
        hasher.update(&component.rotation().degrees().to_le_bytes());
        update_gui_metadata_hash(hasher, component.gui_metadata());
        update_ports_hash(hasher, component.ports());
        hasher.update(&component.parameters().definition().hash());
        hasher.update(&component.parameters().hash());
        hasher.update(&component.variables().hash());
        hasher.update(&component.constraints().hash());
    }
}

/// Adds saved alternative required-port groups to an interface hash.
fn update_port_groups_hash(hasher: &mut blake3::Hasher, groups: &[Vec<PortKey>]) {
    update_length_hash(hasher, groups.len());
    for group in groups {
        update_length_hash(hasher, group.len());
        for key in group {
            update_string_hash(hasher, key.as_str());
        }
    }
}

/// Adds ordered references to exposed ports and their internal drawing placement.
fn update_interface_components_hash(
    hasher: &mut blake3::Hasher,
    components: &[InterfaceComponent],
) {
    update_length_hash(hasher, components.len());
    for interface in components {
        update_string_hash(hasher, interface.id().as_str());
        update_string_hash(hasher, interface.port().as_str());
        update_position_hash(hasher, interface.position());
        hasher.update(&interface.rotation().degrees().to_le_bytes());
    }
}

/// Adds ordered connection endpoints and drawing paths to a hash.
fn update_connections_hash(hasher: &mut blake3::Hasher, connections: &[Connection]) {
    update_length_hash(hasher, connections.len());
    for connection in connections {
        update_string_hash(hasher, connection.source_component().as_str());
        update_string_hash(hasher, connection.source_port().as_str());
        update_string_hash(hasher, connection.destination_component().as_str());
        update_string_hash(hasher, connection.destination_port().as_str());
        update_length_hash(hasher, connection.line().midpoints().len());
        for midpoint in connection.line().midpoints() {
            update_position_hash(hasher, *midpoint);
        }
    }
}

/// Adds translations in deterministic key and language order to a hash.
fn update_translations_hash(hasher: &mut blake3::Hasher, translations: &TranslationsFile) {
    update_string_hash(hasher, translations.language().as_str());
    update_length_hash(hasher, translations.translations().len());
    for (original, languages) in translations.translations() {
        update_string_hash(hasher, original.as_str());
        update_length_hash(hasher, languages.len());
        for (language, translated) in languages {
            update_string_hash(hasher, language.as_str());
            update_string_hash(hasher, translated.as_str());
        }
    }
}

/// Adds signed drawing coordinates to a hash.
fn update_position_hash(hasher: &mut blake3::Hasher, position: Position) {
    hasher.update(&position.x().to_le_bytes());
    hasher.update(&position.y().to_le_bytes());
}

/// Adds drawing dimensions to a hash.
fn update_dimension_hash(hasher: &mut blake3::Hasher, dimensions: Dimension) {
    hasher.update(&dimensions.width().to_le_bytes());
    hasher.update(&dimensions.height().to_le_bytes());
}

/// Adds a length-prefixed UTF-8 string to a hash.
fn update_string_hash(hasher: &mut blake3::Hasher, value: &str) {
    update_length_hash(hasher, value.len());
    hasher.update(value.as_bytes());
}

/// Adds a platform-independent collection or string length to a hash.
fn update_length_hash(hasher: &mut blake3::Hasher, length: usize) {
    hasher.update(&u64::try_from(length).unwrap_or(u64::MAX).to_le_bytes());
}

/// Returns the stable interface encoding for a port type.
const fn port_type_discriminant(port_type: PortType) -> u8 {
    use hrafnix_domain::port::PortCausality;
    match port_type {
        PortType::Input(_) => 0,
        PortType::Output(_) => 1,
        PortType::Power(_, PortCausality::C) => 2,
        PortType::BidirectionalSignal(_) => 3,
        PortType::Power(_, PortCausality::Q) => 4,
        PortType::PowerMulti(_, PortCausality::C) => 5,
        PortType::InputMulti(_) => 6,
        PortType::PetriNet(PortCausality::C) => 7,
        PortType::PetriNetMulti(PortCausality::C) => 8,
        PortType::Unknown => 9,
        PortType::PowerMulti(_, PortCausality::Q) => 10,
        PortType::PetriNet(PortCausality::Q) => 11,
        PortType::PetriNetMulti(PortCausality::Q) => 12,
        PortType::PowerRead(_) => 13,
    }
}
