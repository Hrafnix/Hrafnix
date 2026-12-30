//! JSON and TOML serialization of file data in the current format.

use hrafnix_domain::minimum_version::MinimumVersion;

/// Lowest Hrafnix version that can read model and component files written in the
/// current format, before raising it for saved child requirements.
pub(crate) const FORMAT_MINIMUM_VERSION: MinimumVersion = MinimumVersion::new(0, 1);

const _: () = assert!(
    !FORMAT_MINIMUM_VERSION.is_newer_than(MinimumVersion::CURRENT),
    "this build must be able to read the format it writes"
);

/// Component file envelope and contents.
pub(crate) mod component;
/// Saved component instances.
pub(crate) mod component_instance;
/// Connections and their drawing paths.
pub(crate) mod connection;
/// Shared datastore definitions and frozen values.
pub(crate) mod datastore;
/// Background decorations.
pub(crate) mod decoration_background;
/// Foreground decorations.
pub(crate) mod decoration_foreground;
/// Ordered declarative constraint definitions.
pub(crate) mod definition_constraint;
/// Ordered parameter definitions, preserving descriptions and defaults.
pub(crate) mod definition_parameter;
/// Ordered variable definitions, preserving descriptions and defaults.
pub(crate) mod definition_variable;
/// Ordered frozen global values with embedded definitions.
pub(crate) mod frozen_global;
/// Ordered frozen parameter values with embedded definitions.
pub(crate) mod frozen_parameter;
/// Geometry and styling values.
pub(crate) mod graphics;
/// Internal connection points for exposed component ports.
pub(crate) mod interface_component;
/// General metadata.
pub(crate) mod metadata_general;
/// Component drawing metadata.
pub(crate) mod metadata_gui;
/// Model file envelope and contents.
pub(crate) mod model;
/// Monte Carlo specification TOML envelope and contents.
pub(crate) mod monte_carlo;
/// Project TOML envelope and package contents.
pub(crate) mod package;
/// Functional component ports and their drawing metadata.
pub(crate) mod port;
/// Component source references.
pub(crate) mod source;
/// Project test specification TOML envelope and contents.
pub(crate) mod test;
/// Source languages and translated text.
pub(crate) mod translations;
