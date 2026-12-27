//! Convenience imports for built-in component definitions and plugin modules.
//!
//! ```
//! use hrafnix_built_in_registry::prelude::{BuiltInComponentDefinition, signal};
//!
//! let component: &BuiltInComponentDefinition = &signal::math::atan_v1::DEFINITION;
//! assert_eq!(component.display_name(), "Arctangent");
//! ```

pub use crate::components::{electric, hydraulic, mechanical, petri_net, pneumatic, signal};
pub use crate::definitions::built_in_component_definition::{
    BuiltInComponentDefinition, ConstraintCheckFn, CreateComponentFn,
};
pub use crate::definitions::component_deprecation::{ComponentDeprecation, DeprecationScope};
pub use crate::definitions::icon_definition::IconDefinition;
pub use crate::definitions::port_definition::PortDefinition;
