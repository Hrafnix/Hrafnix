/// Definitions for built-in components.
pub mod built_in_component_definition;
/// Advisory deprecation notices.
pub mod component_deprecation;
/// Component icon definitions.
pub mod icon_definition;
/// Component port definitions.
pub mod port_definition;

pub use built_in_component_definition::*;
pub use component_deprecation::{ComponentDeprecation, DeprecationScope};
pub use icon_definition::*;
pub use port_definition::*;
