//! Editable drawing and metadata values, separate from immutable file snapshots.

use camino::Utf8PathBuf;
pub use hrafnix_common::{port::PortType, source::ComponentSource};
pub use hrafnix_files::data::{
    decoration_background::BackgroundDecorationKind, decoration_foreground::ImageFit,
    graphics::Rotation,
};
use hrafnix_files::{builder, data as file};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_shareable_string::ShareableString;
use std::collections::BTreeMap;

/// A position in signed drawing coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Position {
    /// Horizontal coordinate.
    pub x: i32,
    /// Vertical coordinate.
    pub y: i32,
}

impl From<file::graphics::Position> for Position {
    fn from(value: file::graphics::Position) -> Self {
        Self {
            x: value.x(),
            y: value.y(),
        }
    }
}

impl From<Position> for file::graphics::Position {
    fn from(value: Position) -> Self {
        builder::position(value.x, value.y)
    }
}

/// Unrotated drawing dimensions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dimension {
    /// Width in drawing coordinates.
    pub width: u16,
    /// Height in drawing coordinates.
    pub height: u16,
}

impl From<file::graphics::Dimension> for Dimension {
    fn from(value: file::graphics::Dimension) -> Self {
        Self {
            width: value.width(),
            height: value.height(),
        }
    }
}

impl From<Dimension> for file::graphics::Dimension {
    fn from(value: Dimension) -> Self {
        builder::dimension(value.width, value.height)
    }
}

/// Descriptive metadata for a model or component.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metadata {
    /// Name shown to users.
    pub display_name: ShareableString,
    /// Free-form description.
    pub description: ShareableString,
    /// Author of the design.
    pub author: ShareableString,
    /// Major part of the minimum required Hrafnix version.
    pub minimum_version_major: u16,
    /// Minor part of the minimum required Hrafnix version.
    pub minimum_version_minor: u16,
}

impl From<&file::metadata_general::MetadataFile> for Metadata {
    fn from(value: &file::metadata_general::MetadataFile) -> Self {
        Self {
            display_name: value.display_name().clone(),
            description: value.description().clone(),
            author: value.author().clone(),
            minimum_version_major: value.minimum_version_major(),
            minimum_version_minor: value.minimum_version_minor(),
        }
    }
}

impl From<&Metadata> for file::metadata_general::MetadataFile {
    fn from(value: &Metadata) -> Self {
        builder::metadata(
            value.display_name.clone(),
            value.description.clone(),
            value.author.clone(),
            value.minimum_version_major,
            value.minimum_version_minor,
        )
    }
}

/// Drawing metadata for a component icon and its ports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuiMetadata {
    /// Unrotated icon bounds.
    pub dimensions: Dimension,
    /// Clockwise orientation about the icon center.
    pub rotation: Rotation,
    /// Unresolved icon path.
    pub icon: Utf8PathBuf,
}

impl From<&file::metadata_gui::GuiMetadata> for GuiMetadata {
    fn from(value: &file::metadata_gui::GuiMetadata) -> Self {
        Self {
            dimensions: value.dimensions().into(),
            rotation: value.rotation(),
            icon: value.icon().to_owned(),
        }
    }
}

impl From<&GuiMetadata> for file::metadata_gui::GuiMetadata {
    fn from(value: &GuiMetadata) -> Self {
        builder::gui_metadata(value.dimensions.into(), value.rotation, value.icon.clone())
    }
}

/// A component port and its unrotated icon-local location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    /// Validated port identifier.
    pub id: PortKey,
    /// Functional connection role.
    pub port_type: PortType,
    /// Horizontal position, capped to the icon width in snapshots.
    pub x: u16,
    /// Vertical position, capped to the icon height in snapshots.
    pub y: u16,
}

impl Port {
    /// Builds a port snapshot within the specified icon bounds.
    #[must_use]
    pub fn snapshot(&self, bounds: Dimension) -> file::port::Port {
        builder::port(
            self.id.clone(),
            self.port_type,
            self.x,
            self.y,
            bounds.into(),
        )
    }
}

impl From<&file::port::Port> for Port {
    fn from(value: &file::port::Port) -> Self {
        Self {
            id: value.id().clone(),
            port_type: value.port_type(),
            x: value.gui_metadata().location().x(),
            y: value.gui_metadata().location().y(),
        }
    }
}

/// A wire between two instance or interface ports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// Source component identifier.
    pub from_component: ComponentKey,
    /// Source port identifier.
    pub from_port: PortKey,
    /// Destination component identifier.
    pub to_component: ComponentKey,
    /// Destination port identifier.
    pub to_port: PortKey,
    /// Ordered bend points; consecutive duplicates are collapsed in snapshots.
    pub midpoints: Vec<Position>,
}

impl From<&file::connection::Connection> for Connection {
    fn from(value: &file::connection::Connection) -> Self {
        Self {
            from_component: value.from_component().clone(),
            from_port: value.from_port().clone(),
            to_component: value.to_component().clone(),
            to_port: value.to_port().clone(),
            midpoints: value
                .line()
                .midpoints()
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
        }
    }
}

impl From<&Connection> for file::connection::Connection {
    fn from(value: &Connection) -> Self {
        builder::connection(
            value.from_component.clone(),
            value.from_port.clone(),
            value.to_component.clone(),
            value.to_port.clone(),
            value.midpoints.iter().copied().map(Into::into).collect(),
        )
    }
}

/// An internal connection point for a component's exposed port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceComponent {
    /// Identifier sharing the nested instance namespace.
    pub id: ComponentKey,
    /// Exposed port identifier.
    pub port: PortKey,
    /// Position on the internal canvas.
    pub position: Position,
    /// Clockwise orientation.
    pub rotation: Rotation,
}

impl From<&file::interface_component::InterfaceComponent> for InterfaceComponent {
    fn from(value: &file::interface_component::InterfaceComponent) -> Self {
        Self {
            id: value.id().clone(),
            port: value.port().clone(),
            position: value.position().into(),
            rotation: value.rotation(),
        }
    }
}

impl From<&InterfaceComponent> for file::interface_component::InterfaceComponent {
    fn from(value: &InterfaceComponent) -> Self {
        builder::interface_component(
            value.id.clone(),
            value.port.clone(),
            value.position.into(),
            value.rotation,
        )
    }
}

/// Source language and translations belonging to a design.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translations {
    /// Source language code.
    pub language: ShareableString,
    /// Original text mapped to language codes and translated text.
    pub translations: BTreeMap<ShareableString, BTreeMap<ShareableString, ShareableString>>,
}

impl Default for Translations {
    fn default() -> Self {
        Self {
            language: "en".into(),
            translations: BTreeMap::new(),
        }
    }
}

impl From<&file::translations::TranslationsFile> for Translations {
    fn from(value: &file::translations::TranslationsFile) -> Self {
        Self {
            language: value.language().clone(),
            translations: value.translations().clone(),
        }
    }
}

impl From<&Translations> for file::translations::TranslationsFile {
    fn from(value: &Translations) -> Self {
        builder::translations(value.language.clone(), value.translations.clone())
    }
}

/// Text or image content drawn on the foreground layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForegroundDecorationKind {
    /// Text displayed within its decoration bounds.
    Text {
        /// Displayed text.
        text: ShareableString,
        /// Font size in hundredths of a drawing unit.
        font_size: u16,
    },
    /// An image displayed within its decoration bounds.
    Image {
        /// Unresolved image path.
        path: Utf8PathBuf,
        /// Image fitting mode.
        fit: ImageFit,
    },
}

/// Text or an image sharing the canvas layer with instances and wire bend points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundDecoration {
    /// Decoration identifier.
    pub id: ShareableString,
    /// Canvas position.
    pub position: Position,
    /// Drawing bounds.
    pub dimensions: Dimension,
    /// Content and styling.
    pub kind: ForegroundDecorationKind,
}

impl From<&file::decoration_foreground::ForegroundDecoration> for ForegroundDecoration {
    fn from(value: &file::decoration_foreground::ForegroundDecoration) -> Self {
        use file::decoration_foreground::ForegroundDecorationKind as Kind;
        let kind = match value.kind() {
            Kind::Text(text) => ForegroundDecorationKind::Text {
                text: text.text().clone(),
                font_size: text.font_size().size(),
            },
            Kind::Image(image) => ForegroundDecorationKind::Image {
                path: image.path().to_owned(),
                fit: image.fit(),
            },
        };
        Self {
            id: value.id().clone(),
            position: value.position().into(),
            dimensions: value.dimensions().into(),
            kind,
        }
    }
}

impl From<&ForegroundDecoration> for file::decoration_foreground::ForegroundDecoration {
    fn from(value: &ForegroundDecoration) -> Self {
        let kind = match &value.kind {
            ForegroundDecorationKind::Text { text, font_size } => {
                builder::text(text.clone(), *font_size)
            }
            ForegroundDecorationKind::Image { path, fit } => builder::image(path.clone(), *fit),
        };
        builder::foreground_decoration(
            value.id.clone(),
            value.position.into(),
            value.dimensions.into(),
            kind,
        )
    }
}

/// A shape drawn behind the foreground canvas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundDecoration {
    /// Decoration identifier.
    pub id: ShareableString,
    /// Canvas position.
    pub position: Position,
    /// Drawing bounds.
    pub dimensions: Dimension,
    /// Shape to draw.
    pub kind: BackgroundDecorationKind,
}

impl From<&file::decoration_background::BackgroundDecoration> for BackgroundDecoration {
    fn from(value: &file::decoration_background::BackgroundDecoration) -> Self {
        Self {
            id: value.id().clone(),
            position: value.position().into(),
            dimensions: value.dimensions().into(),
            kind: value.kind().clone(),
        }
    }
}

impl From<&BackgroundDecoration> for file::decoration_background::BackgroundDecoration {
    fn from(value: &BackgroundDecoration) -> Self {
        builder::background_decoration(
            value.id.clone(),
            value.position.into(),
            value.dimensions.into(),
            value.kind.clone(),
        )
    }
}
