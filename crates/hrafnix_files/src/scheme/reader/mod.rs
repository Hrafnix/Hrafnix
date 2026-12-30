//! Reader selection by the document's `file-version` tag.

/// Version 1 JSON and TOML file and nested-value deserialization.
pub mod v1;

/// Component file version dispatch.
pub(crate) mod component;
/// Model file version dispatch.
pub(crate) mod model;
/// Monte Carlo specification version dispatch.
pub(crate) mod monte_carlo;
/// Project manifest version dispatch.
pub(crate) mod project;
/// Project test specification version dispatch.
pub(crate) mod test;
