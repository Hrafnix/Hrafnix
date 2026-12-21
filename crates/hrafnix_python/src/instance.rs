use super::diagnostics::message_error;
use hrafnix_design::component::ComponentEditError;
use hrafnix_domain::constant::ConnectionEndpoint;
use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey, PortKey};
use hrafnix_message::message::Message;
use hrafnix_shareable_string::SharedStringTranslationMap;
use pyo3::exceptions::{PyKeyError, PyTypeError};
use pyo3::prelude::*;

/// Builds a design endpoint from a Python (component ID, port ID) pair.
pub(super) fn connection_endpoint(
    (component, port): (String, String),
) -> Result<ConnectionEndpoint, Message> {
    let component = ComponentKey::new(component.into())?;
    let port = PortKey::new(port.into())?;
    Ok(ConnectionEndpoint::new(component, port))
}

/// Parses the exact built-in registry key supplied by Python.
pub(super) fn builtin_key(
    plugin: &str,
    component_key: &str,
    version: u32,
) -> Result<BuiltinComponentKey, Message> {
    let plugin = PluginKey::new(plugin.into())?;
    let component = ComponentKey::new(component_key.into())?;
    Ok(BuiltinComponentKey::new(plugin, component, version))
}

/// Maps typed design editing failures to the public Python exceptions.
pub(super) fn component_edit_error(
    error: ComponentEditError,
    translations: &SharedStringTranslationMap,
) -> PyErr {
    match error {
        ComponentEditError::Diagnostic(message) => message_error(&message, translations),
        ComponentEditError::UnknownParameter(key) => PyKeyError::new_err(key),
        ComponentEditError::NonNumericParameter(key) => {
            PyTypeError::new_err(format!("parameter '{key}' is not numeric"))
        }
    }
}
