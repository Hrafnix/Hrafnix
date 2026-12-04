//! Drawing contents shared by model and component editors.

use crate::component_instance::ComponentInstance;
use crate::types::{BackgroundDecoration, Connection, ForegroundDecoration};

/// Editable ordered drawing contents.
///
/// Incomplete or invalid edits are retained until repaired. Validation on the
/// containing model or component reports duplicate IDs, dangling wires, and
/// foreground overlaps before a save can replace a file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Canvas {
    /// Text and images on the foreground layer.
    pub foreground_decorations: Vec<ForegroundDecoration>,
    /// Shapes on the separate background layer.
    pub background_decorations: Vec<BackgroundDecoration>,
    /// Component instances in drawing order.
    pub components: Vec<ComponentInstance>,
    /// Wires between instance or interface ports.
    pub connections: Vec<Connection>,
}
