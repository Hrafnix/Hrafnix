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
/// Component drawing dimensions, rotation, and icons.
pub mod metadata_gui;
/// Port drawing metadata.
pub mod metadata_port_gui;
/// Nonnegative locations within component icons.
pub mod port_location;
/// Positions in drawing coordinates.
pub mod position;
/// Clockwise quarter-turn rotations.
pub mod rotation;

pub use connection_line::ConnectionLine;
pub use decoration_background::{BackgroundDecoration, BackgroundDecorationKind};
pub use decoration_foreground::{
    ForegroundDecoration, ForegroundDecorationKind, ImageDecoration, ImageFit, TextDecoration,
};
pub use dimension::Dimension;
pub use font_size::FontSize;
pub use metadata_gui::GuiMetadata;
pub use metadata_port_gui::PortGuiMetadata;
pub use port_location::PortLocation;
pub use position::Position;
pub use rotation::Rotation;
