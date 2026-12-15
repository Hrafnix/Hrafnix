/// Immutable component instance snapshots.
pub mod component_instance;
/// Immutable connections between component ports.
pub mod connection;
/// Intermediate points along connection drawing paths.
pub mod connection_line;
/// Shapes drawn behind model and component contents.
pub mod decoration_background;
/// Text and images drawn in front of model and component contents.
pub mod decoration_foreground;
/// Dimensions in drawing coordinates.
pub mod dimension;
/// Font sizes stored in hundredths.
pub mod font_size;
/// Immutable connection points for exposed component ports.
pub mod interface_component;
/// Immutable descriptive metadata.
pub mod metadata;
/// Component drawing dimensions and icons.
pub mod metadata_gui;
/// Port drawing metadata.
pub mod metadata_port_gui;
/// Immutable functional component ports.
pub mod port;
/// Nonnegative locations within component icons.
pub mod port_location;
/// Positions in drawing coordinates.
pub mod position;
/// Clockwise quarter-turn rotations.
pub mod rotation;
/// Immutable source languages and translated text.
pub mod translations;

pub use component::Component;
pub use component_instance::ComponentInstance;
pub use connection::{Connection, ConnectionEndpoint};
pub use connection_line::ConnectionLine;
pub use decoration_background::{BackgroundDecoration, BackgroundDecorationKind};
pub use decoration_foreground::{
    ForegroundDecoration, ForegroundDecorationKind, ImageDecoration, ImageFit, TextDecoration,
};
pub use dimension::Dimension;
pub use font_size::FontSize;
pub use interface_component::InterfaceComponent;
pub use metadata::Metadata;
pub use metadata_gui::GuiMetadata;
pub use metadata_port_gui::PortGuiMetadata;
pub use model::Model;
pub use port::Port;
pub use port_location::PortLocation;
pub use position::Position;
pub use rotation::Rotation;
pub use translations::Translations;
/// Coherent immutable component-definition snapshots.
pub mod component;
/// Coherent immutable model snapshots.
pub mod model;
