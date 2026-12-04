//! Builds immutable file snapshots for authoring tools.
//!
//! Builders compute fresh hashes and normalize port bounds and consecutive wire
//! midpoints. They allow semantic errors so editors can retain unfinished work;
//! use the format validators before saving. File-data constructors stay private.

use crate::data::{
    component::ComponentFile,
    component_instance::ComponentInstance,
    connection::{Connection, ConnectionLine},
    decoration_background::{BackgroundDecoration, BackgroundDecorationKind},
    decoration_foreground::{
        ForegroundDecoration, ForegroundDecorationKind, ImageDecoration, ImageFit, TextDecoration,
    },
    graphics::{Dimension, FontSize, Position, Rotation},
    interface_component::InterfaceComponent,
    metadata_general::MetadataFile,
    metadata_gui::GuiMetadata,
    model::ModelFile,
    port::{Port, PortGuiMetadata, PortLocation},
    translations::TranslationsFile,
};
use camino::Utf8PathBuf;
use hrafnix_common::{port::PortType, source::ComponentSource};
use hrafnix_datastore::{
    definition::{ParameterObjectDefinition, VariableObjectDefinition},
    frozen::{GlobalObjectFrozen, ParameterObjectFrozen},
};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::ShareableString;
use std::collections::BTreeMap;

/// Contents used to build a model snapshot.
#[derive(Debug)]
pub struct ModelBuilder {
    /// Descriptive metadata.
    pub metadata: MetadataFile,
    /// Foreground drawing elements.
    pub foreground_decorations: Vec<ForegroundDecoration>,
    /// Background drawing elements.
    pub background_decorations: Vec<BackgroundDecoration>,
    /// Frozen global expressions and their definitions.
    pub global_settings: GlobalObjectFrozen,
    /// Saved component instances.
    pub components: Vec<ComponentInstance>,
    /// Port connections.
    pub connections: Vec<Connection>,
    /// Source language and translations.
    pub translations: TranslationsFile,
    /// Parameter schema.
    pub parameter_definition: ParameterObjectDefinition,
    /// Variable schema.
    pub variable_definition: VariableObjectDefinition,
}

impl ModelBuilder {
    /// Computes a new file snapshot without semantic validation.
    #[must_use]
    pub fn build(self) -> ModelFile {
        ModelFile::new(
            self.metadata,
            self.foreground_decorations,
            self.background_decorations,
            self.global_settings,
            self.components,
            self.connections,
            self.translations,
            self.parameter_definition,
            self.variable_definition,
        )
    }
}

/// Contents used to build a user component snapshot.
#[derive(Debug)]
pub struct ComponentBuilder {
    /// Descriptive metadata.
    pub metadata: MetadataFile,
    /// Unresolved source provenance.
    pub source: ComponentSource,
    /// Icon bounds and orientation.
    pub gui_metadata: GuiMetadata,
    /// Exposed ports.
    pub ports: Vec<Port>,
    /// Foreground drawing elements.
    pub foreground_decorations: Vec<ForegroundDecoration>,
    /// Background drawing elements.
    pub background_decorations: Vec<BackgroundDecoration>,
    /// Saved nested instances.
    pub components: Vec<ComponentInstance>,
    /// Internal connection points for exposed ports.
    pub interface_components: Vec<InterfaceComponent>,
    /// Port connections.
    pub connections: Vec<Connection>,
    /// Source language and translations.
    pub translations: TranslationsFile,
    /// Parameter schema.
    pub parameter_definition: ParameterObjectDefinition,
    /// Variable schema.
    pub variable_definition: VariableObjectDefinition,
}

impl ComponentBuilder {
    /// Computes new file and interface hashes without semantic validation.
    #[must_use]
    pub fn build(self) -> ComponentFile {
        let ports = bounded_ports(self.ports, self.gui_metadata.dimensions());
        ComponentFile::new(
            self.metadata,
            self.source,
            self.gui_metadata,
            ports,
            self.foreground_decorations,
            self.background_decorations,
            self.components,
            self.interface_components,
            self.connections,
            self.translations,
            self.parameter_definition,
            self.variable_definition,
        )
    }
}

/// Builds descriptive metadata.
#[must_use]
pub const fn metadata(
    display_name: ShareableString,
    description: ShareableString,
    author: ShareableString,
    minimum_version_major: u16,
    minimum_version_minor: u16,
) -> MetadataFile {
    MetadataFile::new(
        display_name,
        description,
        author,
        minimum_version_major,
        minimum_version_minor,
    )
}

/// Builds a drawing position.
#[must_use]
pub const fn position(x: i32, y: i32) -> Position {
    Position::new(x, y)
}

/// Builds drawing dimensions.
#[must_use]
pub const fn dimension(width: u16, height: u16) -> Dimension {
    Dimension::new(width, height)
}

/// Builds icon drawing metadata.
#[must_use]
pub const fn gui_metadata(
    dimensions: Dimension,
    rotation: Rotation,
    icon: Utf8PathBuf,
) -> GuiMetadata {
    GuiMetadata::new(dimensions, rotation, icon)
}

/// Builds a port, capping its location to the containing icon bounds.
#[must_use]
pub fn port(id: PortKey, kind: PortType, x: u16, y: u16, bounds: Dimension) -> Port {
    Port::new(
        id,
        kind,
        PortGuiMetadata::new(PortLocation::new(
            x.min(bounds.width()),
            y.min(bounds.height()),
        )),
    )
}

/// Builds an instance with a freshly computed interface hash.
#[must_use]
pub fn component_instance(
    id: ComponentKey,
    source: ComponentSource,
    position: Position,
    gui_metadata: GuiMetadata,
    ports: Vec<Port>,
    parameters: ParameterObjectFrozen,
) -> ComponentInstance {
    let ports = bounded_ports(ports, gui_metadata.dimensions());
    ComponentInstance::new(id, source, position, gui_metadata, ports, parameters)
}

/// Applies the same port normalization as the readers and writers.
fn bounded_ports(ports: Vec<Port>, bounds: Dimension) -> Vec<Port> {
    ports
        .into_iter()
        .map(|value| {
            port(
                value.id().clone(),
                value.port_type(),
                value.gui_metadata().location().x(),
                value.gui_metadata().location().y(),
                bounds,
            )
        })
        .collect()
}

/// Builds an exposed port's internal connection point.
#[must_use]
pub const fn interface_component(
    id: ComponentKey,
    port: PortKey,
    position: Position,
    rotation: Rotation,
) -> InterfaceComponent {
    InterfaceComponent::new(id, port, position, rotation)
}

/// Builds a wire, collapsing consecutive repeated midpoints.
#[must_use]
pub fn connection(
    from_component: ComponentKey,
    from_port: PortKey,
    to_component: ComponentKey,
    to_port: PortKey,
    midpoints: Vec<Position>,
) -> Connection {
    Connection::new(
        from_component,
        from_port,
        to_component,
        to_port,
        ConnectionLine::new(midpoints),
    )
}

/// Builds a source-language translation table.
#[must_use]
pub const fn translations(
    language: ShareableString,
    values: BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>>,
) -> TranslationsFile {
    TranslationsFile::new(language, values)
}

/// Builds a foreground drawing element.
#[must_use]
pub const fn foreground_decoration(
    id: ShareableString,
    position: Position,
    dimensions: Dimension,
    kind: ForegroundDecorationKind,
) -> ForegroundDecoration {
    ForegroundDecoration::new(id, position, dimensions, kind)
}

/// Builds text with a font size in hundredths of a drawing unit.
#[must_use]
pub const fn text(text: ShareableString, font_size: u16) -> ForegroundDecorationKind {
    ForegroundDecorationKind::Text(TextDecoration::new(text, FontSize::new(font_size)))
}

/// Builds an image decoration's content.
#[must_use]
pub const fn image(path: Utf8PathBuf, fit: ImageFit) -> ForegroundDecorationKind {
    ForegroundDecorationKind::Image(ImageDecoration::new(path, fit))
}

/// Builds a background drawing element.
#[must_use]
pub const fn background_decoration(
    id: ShareableString,
    position: Position,
    dimensions: Dimension,
    kind: BackgroundDecorationKind,
) -> BackgroundDecoration {
    BackgroundDecoration::new(id, position, dimensions, kind)
}
