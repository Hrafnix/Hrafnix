use crate::definitions::built_in_component_definition::built_in_component_definition;
use crate::definitions::built_in_component_definition::unimplemented_component;
use crate::definitions::icon_definition::icon_definition;
use crate::prelude::BuiltInComponentDefinition;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_keys::{ConstBuiltinComponentKey, builtin_component_key};

/// A separate constant verifies discovery does not need to evaluate Rust expressions.
const VERSION: u32 = 10;

/// Registry key of the private dummy component version.
pub(super) const KEY: ConstBuiltinComponentKey =
    builtin_component_key!("registry_test", "dummy", VERSION);

/// Version ten, intentionally discovered before versions two and one.
pub(crate) static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
    KEY,
    "Dummy",
    "A dummy component used by registry tests.",
    category = "math",
    MinimumVersion::new(0, 1),
    hrafnix_datastore::const_parameter_object!([]),
    hrafnix_datastore::const_variable_object!([]),
    icon_definition!("<svg></svg>", (32, 32)),
    [],
    create_component = unimplemented_component,
);
