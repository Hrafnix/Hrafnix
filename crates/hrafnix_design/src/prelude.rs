//! Convenience re-exports for common design types.
//!
//! Using the prelude allows you to quickly import the primary design handles:
//!
//! ```rust
//! use hrafnix_design::prelude::*;
//! ```

pub use crate::component::Component;
pub use crate::model::Model;
pub use crate::project::Project;
pub use hrafnix_validation::file_level_validation::FileValidationMode;
