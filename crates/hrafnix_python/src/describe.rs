//! JSON-compatible dictionary renderers for model and component snapshots.

use super::component::PyPort;
use super::parameter_definition::describe_item_definition;
use hrafnix_datastore::definition::{ConstraintDefinition, ItemDefinitionType};
use hrafnix_datastore::frozen::{ItemFrozen, MapFrozen, MapItemFrozen};
use hrafnix_domain::Icon;
use hrafnix_domain::constant::{
    self, BackgroundDecoration, BackgroundDecorationKind, ComponentInstance, Connection,
    ForegroundDecoration, ForegroundDecorationKind, GuiMetadata, ImageFit, InterfaceComponent,
    Metadata, Position, Translations,
};
use hrafnix_domain::source::ComponentSource;
use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

/// Renders document metadata as a JSON-compatible dictionary.
fn metadata_dict(py: Python<'_>, metadata: &Metadata) -> PyResult<Py<PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("name", metadata.display_name().as_str())?;
    dict.set_item("description", metadata.description().as_str())?;
    dict.set_item("author", metadata.author().as_str())?;
    dict.set_item("minimum_version", metadata.minimum_version().to_string())?;
    Ok(dict.into())
}

/// Renders a 2D position as `[x, y]`.
fn position_list(py: Python<'_>, position: Position) -> PyResult<Py<PyList>> {
    Ok(PyList::new(py, [position.x(), position.y()])?.into())
}

/// Renders component GUI metadata as a dictionary.
fn gui_metadata_dict(py: Python<'_>, gui_metadata: &GuiMetadata) -> PyResult<Py<PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("width", gui_metadata.dimensions().width())?;
    dict.set_item("height", gui_metadata.dimensions().height())?;
    let icon = match gui_metadata.icon() {
        Icon::File(path) => Some(path.as_str()),
        Icon::Builtin => None,
    };
    dict.set_item("icon", icon)?;
    Ok(dict.into())
}

/// Renders a sequence of item definitions as dictionaries.
fn definition_dicts<'a>(
    py: Python<'_>,
    items: impl Iterator<Item = (&'a str, &'a ItemDefinitionType)>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for (key, definition) in items {
        list.append(describe_item_definition(py, key, definition)?)?;
    }
    Ok(list.into())
}

/// Renders a row grid of shareable strings as owned Python-convertible strings.
fn copy_rows(rows: &[Vec<hrafnix_shareable_string::ShareableString>]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(ToString::to_string).collect())
        .collect()
}

/// Returns `Some(param)` when a table's parameter override is non-empty.
fn optional_parameter(parameter: &hrafnix_shareable_string::ShareableString) -> Option<&str> {
    let text = parameter.as_str();
    (!text.is_empty()).then_some(text)
}

/// Renders one map field value as a JSON-compatible Python object.
/// Table fields include `rows`, `parameter`, and, when unit-bearing, `units`.
fn map_item_value(py: Python<'_>, item: &MapItemFrozen) -> PyResult<Py<PyAny>> {
    match item {
        MapItemFrozen::Boolean(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::Choice(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::File(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::Folder(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::Integer(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::Number(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::String(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::Unit(v) => v.value().as_str().into_py_any(py),
        MapItemFrozen::NumberWithUnits(v) => {
            let dict = PyDict::new(py);
            dict.set_item("value", v.value().as_str())?;
            dict.set_item("units", v.units().as_str())?;
            Ok(dict.into_any().into())
        }
        MapItemFrozen::Table(v) => {
            let dict = PyDict::new(py);
            dict.set_item("rows", copy_rows(v.rows()))?;
            dict.set_item("parameter", optional_parameter(v.parameter()))?;
            Ok(dict.into_any().into())
        }
        MapItemFrozen::TableWithUnits(v) => {
            let dict = PyDict::new(py);
            let units: Vec<String> = v.units().iter().map(ToString::to_string).collect();
            dict.set_item("rows", copy_rows(v.rows()))?;
            dict.set_item("units", units)?;
            dict.set_item("parameter", optional_parameter(v.parameter()))?;
            Ok(dict.into_any().into())
        }
    }
}

/// Renders a frozen map as `{entry_key: {field_key: value}}`.
fn map_dict(py: Python<'_>, map: &MapFrozen) -> PyResult<Py<PyDict>> {
    let entries = PyDict::new(py);
    for (entry_key, entry) in map.iter() {
        let fields = PyDict::new(py);
        for (field_key, value) in entry.iter() {
            fields.set_item(field_key.as_str(), map_item_value(py, value)?)?;
        }
        entries.set_item(entry_key.as_str(), fields)?;
    }
    Ok(entries.into())
}

/// Renders one frozen datastore item as a dictionary.
fn frozen_item_dict(py: Python<'_>, key: &str, item: &ItemFrozen) -> PyResult<Py<PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("key", key)?;
    match item {
        ItemFrozen::Boolean(v) => {
            dict.set_item("kind", "boolean")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::Choice(v) => {
            dict.set_item("kind", "choice")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::File(v) => {
            dict.set_item("kind", "file")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::Folder(v) => {
            dict.set_item("kind", "folder")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::Integer(v) => {
            dict.set_item("kind", "integer")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::Number(v) => {
            dict.set_item("kind", "number")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::NumberWithUnits(v) => {
            dict.set_item("kind", "number_with_units")?;
            dict.set_item("value", v.value().as_str())?;
            dict.set_item("units", v.units().as_str())?;
        }
        ItemFrozen::String(v) => {
            dict.set_item("kind", "string")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::Unit(v) => {
            dict.set_item("kind", "unit")?;
            dict.set_item("value", v.value().as_str())?;
        }
        ItemFrozen::Separator(v) => {
            dict.set_item("kind", "separator")?;
            dict.set_item("description", v.definition().description_ref().as_str())?;
        }
        ItemFrozen::Table(v) => {
            dict.set_item("kind", "table")?;
            dict.set_item("rows", copy_rows(v.rows()))?;
            dict.set_item("parameter", optional_parameter(v.parameter()))?;
        }
        ItemFrozen::TableWithUnits(v) => {
            dict.set_item("kind", "table_with_units")?;
            let units: Vec<String> = v.units().iter().map(ToString::to_string).collect();
            dict.set_item("rows", copy_rows(v.rows()))?;
            dict.set_item("units", units)?;
            dict.set_item("parameter", optional_parameter(v.parameter()))?;
        }
        ItemFrozen::Map(v) => {
            dict.set_item("kind", "map")?;
            dict.set_item("entries", map_dict(py, v)?)?;
        }
    }
    Ok(dict.into())
}

/// Renders frozen datastore items in declaration order.
fn frozen_item_dicts<'a>(
    py: Python<'_>,
    items: impl Iterator<Item = (&'a str, &'a ItemFrozen)>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for (key, item) in items {
        list.append(frozen_item_dict(py, key, item)?)?;
    }
    Ok(list.into())
}

/// Renders declarative constraints as dictionaries.
fn constraint_dicts<'a>(
    py: Python<'_>,
    constraints: impl Iterator<Item = &'a ConstraintDefinition>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for constraint in constraints {
        let dict = PyDict::new(py);
        dict.set_item("expression", constraint.expression().as_str())?;
        dict.set_item("message", constraint.message().as_str())?;
        list.append(dict)?;
    }
    Ok(list.into())
}

/// Renders connections as dictionaries.
fn connection_dicts<'a>(
    py: Python<'_>,
    connections: impl Iterator<Item = &'a Connection>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for connection in connections {
        let dict = PyDict::new(py);
        dict.set_item(
            "source",
            [
                connection.source_component().as_str(),
                connection.source_port().as_str(),
            ],
        )?;
        dict.set_item(
            "destination",
            [
                connection.destination_component().as_str(),
                connection.destination_port().as_str(),
            ],
        )?;
        let midpoints = PyList::empty(py);
        for point in connection.line().midpoints() {
            midpoints.append(position_list(py, *point)?)?;
        }
        dict.set_item("midpoints", midpoints)?;
        list.append(dict)?;
    }
    Ok(list.into())
}

/// Renders component instances as dictionaries.
fn component_instance_dicts<'a>(
    py: Python<'_>,
    instances: impl Iterator<Item = &'a ComponentInstance>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for instance in instances {
        let dict = PyDict::new(py);
        dict.set_item("id", instance.id().as_str())?;
        match instance.source() {
            ComponentSource::Builtin { key } => {
                dict.set_item("source_kind", "builtin")?;
                dict.set_item("plugin", key.plugin().as_str())?;
                dict.set_item("component_key", key.component_key().as_str())?;
                dict.set_item("version", key.version())?;
            }
            ComponentSource::File { path } => {
                dict.set_item("source_kind", "file")?;
                dict.set_item("source_path", path.as_str())?;
            }
            ComponentSource::ExternalFile { package, path } => {
                dict.set_item("source_kind", "external_file")?;
                dict.set_item("package", package.name().as_str())?;
                dict.set_item("package_version", package.version().to_string())?;
                dict.set_item("source_path", path.as_str())?;
            }
        }
        dict.set_item("name", instance.metadata().display_name().as_str())?;
        dict.set_item("description", instance.metadata().description().as_str())?;
        dict.set_item("author", instance.metadata().author().as_str())?;
        dict.set_item(
            "minimum_version",
            instance.metadata().minimum_version().to_string(),
        )?;
        dict.set_item("position", position_list(py, instance.position())?)?;
        dict.set_item("rotation", instance.rotation().degrees())?;
        dict.set_item(
            "gui_metadata",
            gui_metadata_dict(py, instance.gui_metadata())?,
        )?;
        let ports = PyList::empty(py);
        for port in instance.ports() {
            let port = PyPort::from_domain(port, port.required());
            ports.append(port.describe(py)?)?;
        }
        dict.set_item("ports", ports)?;
        let required_groups: Vec<Vec<String>> = instance
            .required_port_groups()
            .iter()
            .map(|group| group.iter().map(ToString::to_string).collect())
            .collect();
        dict.set_item("required_port_groups", required_groups)?;
        dict.set_item(
            "parameter_definitions",
            definition_dicts(
                py,
                instance
                    .parameters()
                    .definition()
                    .iter()
                    .map(|(k, v)| (k.as_str(), v)),
            )?,
        )?;
        dict.set_item(
            "parameters",
            frozen_item_dicts(
                py,
                instance
                    .parameters()
                    .ordered_iter()
                    .map(|(k, v)| (k.as_str(), v)),
            )?,
        )?;
        dict.set_item(
            "variables",
            definition_dicts(
                py,
                instance.variables().iter().map(|(k, v)| (k.as_str(), v)),
            )?,
        )?;
        dict.set_item(
            "constraints",
            constraint_dicts(py, instance.constraints().iter())?,
        )?;
        list.append(dict)?;
    }
    Ok(list.into())
}

/// Renders foreground decorations as dictionaries.
fn foreground_decoration_dicts<'a>(
    py: Python<'_>,
    decorations: impl Iterator<Item = &'a ForegroundDecoration>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for decoration in decorations {
        let dict = PyDict::new(py);
        let dimensions = decoration.dimensions();
        dict.set_item("id", decoration.id().as_str())?;
        dict.set_item("position", position_list(py, decoration.position())?)?;
        dict.set_item("dimensions", [dimensions.width(), dimensions.height()])?;
        match decoration.kind() {
            ForegroundDecorationKind::Text(item) => {
                dict.set_item("kind", "text")?;
                dict.set_item("text", item.text().as_str())?;
                dict.set_item("font_size", item.font_size().size())?;
            }
            ForegroundDecorationKind::Image(item) => {
                let fit = match item.fit() {
                    ImageFit::Contain => "contain",
                    ImageFit::Cover => "cover",
                    ImageFit::Fill => "fill",
                };
                dict.set_item("kind", "image")?;
                dict.set_item("image_path", item.path().as_str())?;
                dict.set_item("image_fit", fit)?;
            }
        }
        list.append(dict)?;
    }
    Ok(list.into())
}

/// Renders background decorations as dictionaries.
fn background_decoration_dicts<'a>(
    py: Python<'_>,
    decorations: impl Iterator<Item = &'a BackgroundDecoration>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for decoration in decorations {
        let dict = PyDict::new(py);
        let dimensions = decoration.dimensions();
        let kind = match decoration.kind() {
            BackgroundDecorationKind::Frame => "frame",
        };
        dict.set_item("id", decoration.id().as_str())?;
        dict.set_item("kind", kind)?;
        dict.set_item("position", position_list(py, decoration.position())?)?;
        dict.set_item("dimensions", [dimensions.width(), dimensions.height()])?;
        list.append(dict)?;
    }
    Ok(list.into())
}

/// Renders interface component references as dictionaries.
fn interface_component_dicts<'a>(
    py: Python<'_>,
    interfaces: impl Iterator<Item = &'a InterfaceComponent>,
) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for interface in interfaces {
        let dict = PyDict::new(py);
        dict.set_item("id", interface.id().as_str())?;
        dict.set_item("port", interface.port().as_str())?;
        dict.set_item("position", position_list(py, interface.position())?)?;
        dict.set_item("rotation", interface.rotation().degrees())?;
        list.append(dict)?;
    }
    Ok(list.into())
}

/// Renders document translations as a dictionary.
fn translations_dict(py: Python<'_>, translations: &Translations) -> PyResult<Py<PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("language", translations.language().as_str())?;
    let entries = PyDict::new(py);
    for (source, map) in translations.translations() {
        let locale_entries = PyDict::new(py);
        for (locale, translated) in map {
            locale_entries.set_item(locale.as_str(), translated.as_str())?;
        }
        entries.set_item(source.as_str(), locale_entries)?;
    }
    dict.set_item("entries", entries)?;
    Ok(dict.into())
}

/// Renders a JSON-compatible dictionary describing a model snapshot.
pub(super) fn describe_model(snapshot: &constant::Model, py: Python<'_>) -> PyResult<Py<PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("metadata", metadata_dict(py, snapshot.metadata())?)?;
    dict.set_item(
        "parameter_definitions",
        definition_dicts(
            py,
            snapshot
                .parameter_definition()
                .iter()
                .map(|(k, v)| (k.as_str(), v)),
        )?,
    )?;
    dict.set_item(
        "variable_definitions",
        definition_dicts(
            py,
            snapshot
                .variable_definition()
                .iter()
                .map(|(k, v)| (k.as_str(), v)),
        )?,
    )?;
    dict.set_item(
        "constraints",
        constraint_dicts(py, snapshot.constraint_definition().iter())?,
    )?;
    dict.set_item(
        "foreground_decorations",
        foreground_decoration_dicts(py, snapshot.foreground_decorations().iter())?,
    )?;
    dict.set_item(
        "background_decorations",
        background_decoration_dicts(py, snapshot.background_decorations().iter())?,
    )?;
    dict.set_item(
        "global_settings",
        frozen_item_dicts(
            py,
            snapshot
                .global_settings()
                .ordered_iter()
                .map(|(k, v)| (k.as_str(), v)),
        )?,
    )?;
    dict.set_item(
        "components",
        component_instance_dicts(py, snapshot.components().iter())?,
    )?;
    dict.set_item(
        "connections",
        connection_dicts(py, snapshot.connections().iter())?,
    )?;
    dict.set_item(
        "translations",
        translations_dict(py, snapshot.translations())?,
    )?;
    Ok(dict.into())
}

/// Renders a JSON-compatible dictionary describing a component snapshot.
///
/// `ports` and `required_port_groups` must come from [`PyPort::snapshot_ports_and_groups`]
/// so `required` reflects the derived groups.
pub(super) fn describe_component(
    snapshot: &constant::Component,
    ports: &[PyPort],
    required_port_groups: &[Vec<String>],
    py: Python<'_>,
) -> PyResult<Py<PyDict>> {
    let dict = PyDict::new(py);
    dict.set_item("metadata", metadata_dict(py, snapshot.metadata())?)?;
    dict.set_item(
        "gui_metadata",
        gui_metadata_dict(py, snapshot.gui_metadata())?,
    )?;
    let port_list = PyList::empty(py);
    for port in ports {
        port_list.append(port.describe(py)?)?;
    }
    dict.set_item("ports", port_list)?;
    dict.set_item("required_port_groups", required_port_groups)?;
    dict.set_item(
        "parameter_definitions",
        definition_dicts(
            py,
            snapshot
                .parameter_definition()
                .iter()
                .map(|(k, v)| (k.as_str(), v)),
        )?,
    )?;
    dict.set_item(
        "variable_definitions",
        definition_dicts(
            py,
            snapshot
                .variable_definition()
                .iter()
                .map(|(k, v)| (k.as_str(), v)),
        )?,
    )?;
    dict.set_item(
        "constraints",
        constraint_dicts(py, snapshot.constraint_definition().iter())?,
    )?;
    dict.set_item(
        "foreground_decorations",
        foreground_decoration_dicts(py, snapshot.foreground_decorations().iter())?,
    )?;
    dict.set_item(
        "background_decorations",
        background_decoration_dicts(py, snapshot.background_decorations().iter())?,
    )?;
    dict.set_item(
        "components",
        component_instance_dicts(py, snapshot.components().iter())?,
    )?;
    dict.set_item(
        "interface_components",
        interface_component_dicts(py, snapshot.interface_components().iter())?,
    )?;
    dict.set_item(
        "connections",
        connection_dicts(py, snapshot.connections().iter())?,
    )?;
    dict.set_item(
        "translations",
        translations_dict(py, snapshot.translations())?,
    )?;
    Ok(dict.into())
}
