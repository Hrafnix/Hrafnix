//! Built-in component registry discovery and search for Python.

use super::component::PyPort;
use super::constraint::PyConstraint;
use super::parameter_definition::{PyParameterDefinition, PyVariableDefinition};
use hrafnix_built_in_registry::definitions::built_in_component_definition::BuiltInComponentDefinition;
use hrafnix_built_in_registry::definitions::component_deprecation::DeprecationScope;
use hrafnix_built_in_registry::registry;
use hrafnix_built_in_registry::search::SearchDatabase;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey};
use hrafnix_shareable_string::SharedStringTranslationMap;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Language used for built-in display text and search indexing.
const LANGUAGE: &str = "en";

/// Builds the English palette search index using an existing translation catalog.
pub(super) fn build_search_database(translations: &SharedStringTranslationMap) -> SearchDatabase {
    SearchDatabase::new(LANGUAGE, translations)
}

/// Metadata describing a registered built-in component definition.
#[pyclass(module = "hrafnix", name = "BuiltinComponentInfo", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PyBuiltinComponentInfo {
    /// Plugin identifier.
    plugin: String,
    /// Component identifier within the plugin.
    component_key: String,
    /// Built-in definition version.
    version: u32,
    /// Palette category identifier.
    category: String,
    /// English display name.
    display_name: String,
    /// English description.
    description: String,
    /// Additional English search terms.
    search_terms: Vec<String>,
    /// Minimum Hrafnix version required, as `major.minor`.
    minimum_version: String,
    /// Whether this component version is deprecated.
    deprecated: bool,
    /// Deprecation scope (`"component"` or `"version"`), when deprecated.
    deprecation_scope: Option<String>,
    /// Deprecation reason, when deprecated.
    deprecation_reason: Option<String>,
    /// Planned Hrafnix removal release as `major.minor`, when deprecated.
    removal_version: Option<String>,
    /// Suggested user action, when deprecated.
    suggested_action: Option<String>,
    /// Suggested replacement as `plugin.component_key@version`, when deprecated.
    suggested_component: Option<String>,
    /// Ordered functional port identifiers.
    port_ids: Vec<String>,
    /// Ordered parameter identifiers.
    parameter_keys: Vec<String>,
    /// Ordered functional port definitions; each access returns detached copies.
    ports: Vec<PyPort>,
    /// Ordered parameter definitions.
    parameters: Vec<PyParameterDefinition>,
    /// Ordered variable definitions.
    variables: Vec<PyVariableDefinition>,
    /// Declarative constraints.
    constraints: Vec<PyConstraint>,
}

impl PyBuiltinComponentInfo {
    /// Converts a registry built-in definition into its Python representation.
    pub(super) fn from_definition(
        definition: &BuiltInComponentDefinition,
        translations: &SharedStringTranslationMap,
    ) -> Self {
        let key = definition.key();
        let parameter_definition = definition.parameters().into_definition();
        let parameter_keys = parameter_definition
            .iter()
            .map(|(param_key, _)| param_key.to_string())
            .collect();
        let parameters = PyParameterDefinition::from_domain(&parameter_definition);
        let variables = definition
            .variables()
            .items()
            .iter()
            .map(|(var_key, item)| {
                PyVariableDefinition::from_item(
                    var_key.as_str().to_owned(),
                    &item.into_definition(),
                )
            })
            .collect();
        let deprecation = definition.deprecation();
        let ports: Vec<PyPort> = definition
            .ports()
            .iter()
            .map(PyPort::from_builtin_definition)
            .collect();
        let port_ids = definition
            .ports()
            .iter()
            .map(|port| port.id().as_str().to_owned())
            .collect();
        let constraints = definition
            .constraint_definition()
            .iter()
            .map(PyConstraint::from_domain)
            .collect();
        Self {
            plugin: key.plugin().as_str().to_owned(),
            component_key: key.component_key().as_str().to_owned(),
            version: key.version(),
            category: definition.category_key().category().to_owned(),
            display_name: definition.display_name().to_owned(),
            description: definition.description().to_owned(),
            search_terms: definition
                .search_terms()
                .iter()
                .map(|&term| {
                    translations
                        .get_translation(term, LANGUAGE, None)
                        .map_or_else(|| term.to_owned(), |text| text.to_string())
                })
                .collect(),
            minimum_version: definition.minimum_version().to_string(),
            deprecated: deprecation.is_some(),
            deprecation_scope: deprecation.map(|dep| {
                match dep.scope() {
                    DeprecationScope::Component => "component",
                    DeprecationScope::Version => "version",
                }
                .to_owned()
            }),
            deprecation_reason: deprecation.map(|dep| dep.reason().to_owned()),
            removal_version: deprecation.map(|dep| dep.removal_version().to_string()),
            suggested_action: deprecation.map(|dep| dep.suggested_action().to_owned()),
            suggested_component: deprecation
                .and_then(|dep| dep.suggested_component())
                .map(|suggested| suggested.to_string()),
            port_ids,
            parameter_keys,
            ports,
            parameters,
            variables,
            constraints,
        }
    }
}

#[pymethods]
impl PyBuiltinComponentInfo {
    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "BuiltinComponentInfo(plugin={:?}, component_key={:?}, version={})",
            self.plugin, self.component_key, self.version
        )
    }
}

/// Parses Python plugin and component identifiers, reporting malformed keys distinctly.
fn parse_keys(plugin: &str, component_key: &str) -> PyResult<(PluginKey, ComponentKey)> {
    let plugin_key = PluginKey::new(plugin.into())
        .map_err(|_| PyValueError::new_err(format!("invalid plugin key '{plugin}'")))?;
    let component = ComponentKey::new(component_key.into())
        .map_err(|_| PyValueError::new_err(format!("invalid component key '{component_key}'")))?;
    Ok((plugin_key, component))
}

/// Returns all registered built-in plugin identifiers in ascending lexical order.
pub(super) fn list_builtin_plugins() -> Vec<String> {
    registry::plugins().map(ToString::to_string).collect()
}

/// Lists all registered built-in components, optionally filtered by plugin name.
pub(super) fn list_builtin_components(
    plugin: Option<&str>,
    translations: &SharedStringTranslationMap,
) -> Vec<PyBuiltinComponentInfo> {
    registry::definitions()
        .filter(|definition| plugin.is_none_or(|name| definition.key().plugin().as_str() == name))
        .map(|definition| PyBuiltinComponentInfo::from_definition(definition, translations))
        .collect()
}

/// Returns a built-in component's registered versions in ascending numeric order.
pub(super) fn list_builtin_versions(plugin: &str, component_key: &str) -> PyResult<Vec<u32>> {
    let (plugin_key, component) = parse_keys(plugin, component_key)?;
    registry::versions(&plugin_key, &component)
        .map(Iterator::collect)
        .ok_or_else(|| {
            PyValueError::new_err(format!(
                "unknown built-in component '{plugin}.{component_key}'"
            ))
        })
}

/// Returns one registered built-in component, defaulting to its latest version.
pub(super) fn get_builtin_component(
    plugin: &str,
    component_key: &str,
    version: Option<u32>,
    translations: &SharedStringTranslationMap,
) -> PyResult<PyBuiltinComponentInfo> {
    let (plugin_key, component) = parse_keys(plugin, component_key)?;
    let definition = match version {
        Some(version) => registry::get(&BuiltinComponentKey::new(plugin_key, component, version)),
        None => registry::latest(&plugin_key, &component),
    };
    let definition = definition.ok_or_else(|| match version {
        Some(version) => PyValueError::new_err(format!(
            "unknown built-in component '{plugin}.{component_key}@{version}'"
        )),
        None => PyValueError::new_err(format!(
            "unknown built-in component '{plugin}.{component_key}'"
        )),
    })?;
    Ok(PyBuiltinComponentInfo::from_definition(
        definition,
        translations,
    ))
}

/// Returns latest built-in versions matching every query word in English, most relevant first.
pub(super) fn search_builtin_components(
    query: &str,
    search_db: &SearchDatabase,
    translations: &SharedStringTranslationMap,
) -> Vec<PyBuiltinComponentInfo> {
    search_db
        .search(query)
        .into_iter()
        .map(|definition| PyBuiltinComponentInfo::from_definition(definition, translations))
        .collect()
}
