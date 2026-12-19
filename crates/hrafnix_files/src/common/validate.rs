use crate::common::file::{COMPONENT_EXTENSION, ensure_file_name, is_valid_icon_file_name};
use crate::data::component::ComponentFile;
use crate::data::component_instance::ComponentInstance;
use crate::data::connection::Connection;
use crate::data::interface_component::InterfaceComponent;
use crate::data::model::ModelFile;
use crate::data::port::Port;
use hrafnix_datastore::definition::ConstraintObjectDefinition;
use hrafnix_domain::connections::{can_connect, interface_matches};
use hrafnix_domain::constant::decoration_foreground::ForegroundDecoration;
use hrafnix_domain::constant::{BackgroundDecoration, Dimension, Position, Rotation};
use hrafnix_domain::port::PortType;
use hrafnix_domain::source::ComponentSource;
use hrafnix_domain::{Icon, MINIMUM_COMPONENT_SIZE};
use hrafnix_keys::{ComponentKey, PortKey};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Display;

/// Which checks a validation pass runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValidationScope {
    /// Every check, as reported by explicit `validate` calls.
    Full,
    /// Checks required to save, omitting unsatisfied required-port connections so
    /// incompletely wired documents can still be saved while editing.
    Write,
}

/// Checks a component file's semantic and canvas invariants, returning all errors if any exist.
pub(crate) fn validate_component_file(
    component: &ComponentFile,
    scope: ValidationScope,
) -> Result<(), MessageCollector> {
    let errors = collect_component_errors(component, scope);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Checks a model file's semantic and canvas invariants, returning all errors if any exist.
pub(crate) fn validate_model_file(
    model: &ModelFile,
    scope: ValidationScope,
) -> Result<(), MessageCollector> {
    let errors = collect_model_errors(model, scope);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Collects semantic and canvas validation errors for a component file.
pub(crate) fn collect_component_errors(
    component: &ComponentFile,
    scope: ValidationScope,
) -> MessageCollector {
    let mut errors = MessageCollector::new();
    collect_component_dimension_errors(component.gui_metadata().dimensions(), &mut errors);
    match component.gui_metadata().icon() {
        Icon::Builtin => errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_component_builtin_icon",
            )
            .build(),
        ),
        Icon::File(path) if !is_valid_icon_file_name(path) => {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_invalid_component_icon_path",
                )
                .with_param("path", path.as_str())
                .build(),
            );
        }
        Icon::File(_) => {}
    }
    collect_component_interface_errors(
        component.interface_components(),
        component.components(),
        component.ports(),
        &mut errors,
    );
    collect_decoration_id_errors(
        component
            .components()
            .iter()
            .map(|instance| instance.id().as_str())
            .chain(
                component
                    .interface_components()
                    .iter()
                    .map(|interface| interface.id().as_str()),
            ),
        component.foreground_decorations(),
        component.background_decorations(),
        &mut errors,
    );
    collect_component_multi_port_errors(component.ports(), &mut errors);
    collect_connection_endpoint_errors(
        component.connections(),
        &connection_endpoints(
            component.components(),
            component.interface_components(),
            component.ports(),
        ),
        &mut errors,
    );
    super::required::collect_required_port_errors(
        component.components(),
        component.interface_components(),
        component.ports(),
        component.connections(),
        scope == ValidationScope::Full,
        &mut errors,
    );
    collect_canvas_overlap_errors(
        component.foreground_decorations(),
        component.components(),
        component.interface_components(),
        component.connections(),
        &mut errors,
    );
    collect_constraint_errors(component.constraint_definition(), &mut errors);
    errors
}

/// Collects semantic and canvas validation errors for a model file.
pub(crate) fn collect_model_errors(model: &ModelFile, scope: ValidationScope) -> MessageCollector {
    let mut errors = collect_component_instance_errors(model.components());
    collect_decoration_id_errors(
        model
            .components()
            .iter()
            .map(|instance| instance.id().as_str()),
        model.foreground_decorations(),
        model.background_decorations(),
        &mut errors,
    );
    collect_connection_endpoint_errors(
        model.connections(),
        &connection_endpoints(model.components(), &[], &[]),
        &mut errors,
    );
    super::required::collect_required_port_errors(
        model.components(),
        &[],
        &[],
        model.connections(),
        scope == ValidationScope::Full,
        &mut errors,
    );
    collect_canvas_overlap_errors(
        model.foreground_decorations(),
        model.components(),
        &[],
        model.connections(),
        &mut errors,
    );
    collect_constraint_errors(model.constraint_definition(), &mut errors);
    errors
}

/// Appends localized errors for document constraints with blank expressions or messages.
///
/// Child instance snapshots are not checked here: they mirror the child component, which is
/// fixed at its source, and blank expressions still fail expression validation.
fn collect_constraint_errors(
    constraints: &ConstraintObjectDefinition,
    errors: &mut MessageCollector,
) {
    for (index, constraint) in constraints.iter().enumerate() {
        let item_path = Path::new("constraints").with_segment(index.to_string());
        for (value, key) in [
            (constraint.expression(), "files_empty_constraint_expression"),
            (constraint.message(), "files_empty_constraint_message"),
        ] {
            if value.as_str().trim().is_empty() {
                errors.push(
                    MessageBuilder::new(MessageLevel::Error, MessageCategory::File, key)
                        .with_item_path(item_path.clone())
                        .build(),
                );
            }
        }
    }
}

/// Checks decorations against both decoration lists and the document's nodes.
fn collect_decoration_id_errors<'a>(
    node_ids: impl IntoIterator<Item = &'a str>,
    foreground: &'a [ForegroundDecoration],
    background: &'a [BackgroundDecoration],
    errors: &mut MessageCollector,
) {
    let mut used: BTreeSet<_> = node_ids.into_iter().collect();
    for id in foreground
        .iter()
        .map(|decoration| decoration.id().as_str())
        .chain(background.iter().map(|decoration| decoration.id().as_str()))
    {
        if !used.insert(id) {
            errors.push(
                duplicate_key_error("files_duplicate_document_id", &id)
                    .into_builder()
                    .with_object_path(Path::new(id))
                    .build(),
            );
        }
    }
}

/// Appends semantic validation errors for a component's ports, nested instances,
/// and interface components.
fn collect_component_interface_errors(
    interfaces: &[InterfaceComponent],
    components: &[ComponentInstance],
    ports: &[Port],
    errors: &mut MessageCollector,
) {
    collect_port_errors(ports, errors);
    for component in components {
        collect_instance_port_errors(component, errors);
    }
    collect_duplicate_keys(
        components
            .iter()
            .map(ComponentInstance::id)
            .chain(interfaces.iter().map(InterfaceComponent::id)),
        "files_duplicate_component_id",
        errors,
    );
    let declared_ports: BTreeSet<_> = ports.iter().map(Port::id).collect();
    for interface in interfaces {
        if !declared_ports.contains(interface.port()) {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_interface_component_unknown_port",
                )
                .with_param("key", interface.port().as_str())
                .with_object_path(Path::new(interface.id().as_str()))
                .build(),
            );
        }
    }
    collect_duplicate_keys(
        interfaces.iter().map(InterfaceComponent::port),
        "files_duplicate_interface_component_port",
        errors,
    );
    collect_component_source_path_errors(components, errors);
    collect_component_instance_icon_errors(components, errors);
    collect_component_instance_dimension_errors(components, errors);
}

/// Collects all semantic validation errors for component instances: repeated
/// component identifiers, repeated port identifiers or unknown types within snapshots,
/// structurally invalid component source paths, built-in icons without built-in
/// sources, and undersized component dimensions.
fn collect_component_instance_errors(components: &[ComponentInstance]) -> MessageCollector {
    let mut errors = MessageCollector::new();
    collect_duplicate_keys(
        components.iter().map(ComponentInstance::id),
        "files_duplicate_component_id",
        &mut errors,
    );
    for component in components {
        collect_instance_port_errors(component, &mut errors);
    }
    collect_component_source_path_errors(components, &mut errors);
    collect_component_instance_icon_errors(components, &mut errors);
    collect_component_instance_dimension_errors(components, &mut errors);
    errors
}

/// Appends validation errors for instances whose built-in icon cannot resolve
/// because their source is not a built-in component, or whose file icon is not a
/// valid file name directly within `data/icons/`.
fn collect_component_instance_icon_errors(
    components: &[ComponentInstance],
    errors: &mut MessageCollector,
) {
    for component in components {
        match component.gui_metadata().icon() {
            Icon::Builtin if !matches!(component.source(), ComponentSource::Builtin { .. }) => {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_component_instance_builtin_icon",
                    )
                    .with_param("component", component.id().as_str())
                    .with_object_path(Path::new(component.id().as_str()))
                    .build(),
                );
            }
            Icon::File(path) if !is_valid_icon_file_name(path) => {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_invalid_component_instance_icon_path",
                    )
                    .with_params(HashMap::from([
                        ("component".into(), component.id().as_str().into()),
                        ("path".into(), path.as_str().into()),
                    ]))
                    .with_object_path(Path::new(component.id().as_str()))
                    .build(),
                );
            }
            Icon::Builtin | Icon::File(_) => {}
        }
    }
}

/// Appends duplicate-ID and unknown-type errors for one port scope.
fn collect_port_errors(ports: &[Port], errors: &mut MessageCollector) {
    collect_duplicate_keys(
        ports.iter().map(Port::id),
        "files_duplicate_port_id",
        errors,
    );
    for port in ports {
        if port.port_type() == PortType::Unknown {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_unknown_port_type",
                )
                .with_param("key", port.id().as_str())
                .with_object_path(Path::new(port.id().as_str()))
                .build(),
            );
        }
    }
}

/// Reports nested port diagnostics relative to their component instance.
fn collect_instance_port_errors(component: &ComponentInstance, errors: &mut MessageCollector) {
    let mut port_errors = MessageCollector::new();
    collect_port_errors(component.ports(), &mut port_errors);
    errors.extend_with_object_path_prefix(&Path::new(component.id().as_str()), port_errors);
}

/// Appends a validation error if a component definition's dimensions are smaller
/// than [`MINIMUM_COMPONENT_SIZE`] on either axis.
fn collect_component_dimension_errors(dimensions: Dimension, errors: &mut MessageCollector) {
    if dimensions.width() < MINIMUM_COMPONENT_SIZE || dimensions.height() < MINIMUM_COMPONENT_SIZE {
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_component_dimensions_too_small",
            )
            .with_params(HashMap::from([
                ("width".into(), dimensions.width().to_string().into()),
                ("height".into(), dimensions.height().to_string().into()),
                ("minimum".into(), MINIMUM_COMPONENT_SIZE.to_string().into()),
            ]))
            .build(),
        );
    }
}

/// Appends validation errors for component instances whose dimensions are smaller
/// than [`MINIMUM_COMPONENT_SIZE`] on either axis.
fn collect_component_instance_dimension_errors(
    components: &[ComponentInstance],
    errors: &mut MessageCollector,
) {
    for component in components {
        let dimensions = component.gui_metadata().dimensions();
        if dimensions.width() < MINIMUM_COMPONENT_SIZE
            || dimensions.height() < MINIMUM_COMPONENT_SIZE
        {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_component_instance_dimensions_too_small",
                )
                .with_params(HashMap::from([
                    ("component".into(), component.id().as_str().into()),
                    ("width".into(), dimensions.width().to_string().into()),
                    ("height".into(), dimensions.height().to_string().into()),
                    ("minimum".into(), MINIMUM_COMPONENT_SIZE.to_string().into()),
                ]))
                .with_object_path(Path::new(component.id().as_str()))
                .build(),
            );
        }
    }
}

/// Appends validation errors for file-backed component instances whose source
/// path is not a valid `.hxc` file name directly within `components/`.
fn collect_component_source_path_errors(
    components: &[ComponentInstance],
    errors: &mut MessageCollector,
) {
    for component in components {
        let path = match component.source() {
            ComponentSource::File { path } | ComponentSource::ExternalFile { path, .. } => path,
            ComponentSource::Builtin { .. } => continue,
        };
        if ensure_file_name(path, COMPONENT_EXTENSION).is_err() {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_invalid_component_source_path",
                )
                .with_params(HashMap::from([
                    ("component".into(), component.id().as_str().into()),
                    ("path".into(), path.as_str().into()),
                ]))
                .with_object_path(Path::new(component.id().as_str()))
                .build(),
            );
        }
    }
}

/// Type metadata for a connection endpoint.
#[derive(Debug, Clone, Copy)]
pub(super) struct ConnectionPort {
    /// Absent only for an interface reference already rejected by interface validation.
    pub(super) port_type: Option<PortType>,
    /// Distinguishes exposed interface ports from nested instance ports.
    pub(super) is_interface: bool,
}

impl ConnectionPort {
    /// Checks ordinary compatibility, or interface matching with the exposed port
    /// first, excluding unknown types.
    pub(super) fn compatible_with(self, other: Self) -> bool {
        let (Some(first), Some(second)) = (self.port_type, other.port_type) else {
            return false;
        };
        if self.is_interface == other.is_interface {
            can_connect(first, second)
        } else if self.is_interface {
            interface_matches(first, second)
        } else {
            interface_matches(second, first)
        }
    }
}

/// Registered component identifiers and the ports they expose.
pub(super) type ConnectionEndpoints<'a> =
    BTreeMap<&'a ComponentKey, BTreeMap<&'a PortKey, ConnectionPort>>;

/// Maps each connectable component identifier to its typed port endpoints.
///
/// Nested instances expose their saved snapshot ports; interface components expose
/// only the containing component's port they reference.
pub(super) fn connection_endpoints<'a>(
    components: &'a [ComponentInstance],
    interfaces: &'a [InterfaceComponent],
    ports: &'a [Port],
) -> ConnectionEndpoints<'a> {
    let mut endpoints = ConnectionEndpoints::new();
    for component in components {
        endpoints
            .entry(component.id())
            .or_default()
            .extend(component.ports().iter().map(|port| {
                (
                    port.id(),
                    ConnectionPort {
                        port_type: Some(port.port_type()),
                        is_interface: false,
                    },
                )
            }));
    }
    let declared_ports: BTreeMap<_, _> = ports
        .iter()
        .map(|port| (port.id(), port.port_type()))
        .collect();
    for interface in interfaces {
        endpoints.entry(interface.id()).or_default().insert(
            interface.port(),
            ConnectionPort {
                port_type: declared_ports.get(interface.port()).copied(),
                is_interface: true,
            },
        );
    }
    endpoints
}

/// Returns whether `port_type` gives each connection its own subport.
pub(super) const fn is_multi_port(port_type: PortType) -> bool {
    matches!(
        port_type,
        PortType::PowerMulti(_) | PortType::InputMulti(_) | PortType::PetriNetMulti
    )
}

/// Appends errors for multi-type ports declared by a component file.
///
/// Each connection to a multiport gets its own subport, which a component file's
/// fixed internal wiring cannot provide. Its exposed ports are therefore single;
/// one may still attach to a nested multiport, using one subport.
fn collect_component_multi_port_errors(ports: &[Port], errors: &mut MessageCollector) {
    for port in ports {
        if is_multi_port(port.port_type()) {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_component_multi_port",
                )
                .with_params(HashMap::from([
                    ("port".into(), port.id().as_str().into()),
                    ("type".into(), port.port_type().as_str().into()),
                ]))
                .with_object_path(Path::new(port.id().as_str()))
                .build(),
            );
        }
    }
}

/// Checks endpoint existence and basic compatibility after port/interface validation.
fn collect_connection_endpoint_errors(
    connections: &[Connection],
    endpoints: &ConnectionEndpoints<'_>,
    errors: &mut MessageCollector,
) {
    let mut seen_connections = BTreeSet::new();
    for connection in connections {
        let source = resolve_connection_endpoint(
            connection.source_component(),
            connection.source_port(),
            endpoints,
            errors,
        );
        let destination = resolve_connection_endpoint(
            connection.destination_component(),
            connection.destination_port(),
            endpoints,
            errors,
        );
        let (Some(source), Some(destination)) = (source, destination) else {
            continue;
        };
        if connection.source_component() == connection.destination_component()
            && connection.source_port() == connection.destination_port()
        {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_connection_self",
                )
                .with_params(
                    [
                        (
                            "component".into(),
                            connection.source_component().as_str().into(),
                        ),
                        ("port".into(), connection.source_port().as_str().into()),
                    ]
                    .into(),
                )
                .build(),
            );
            continue;
        }
        // Missing interface definitions and unknown types already have declaration errors.
        let (Some(source_type), Some(destination_type)) = (source.port_type, destination.port_type)
        else {
            continue;
        };
        if matches!(source_type, PortType::Unknown) || matches!(destination_type, PortType::Unknown)
        {
            continue;
        }
        let compatible = source.compatible_with(destination);
        if !compatible {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_connection_incompatible_ports",
                )
                .with_params(
                    [
                        (
                            "source_component".into(),
                            connection.source_component().as_str().into(),
                        ),
                        (
                            "source_port".into(),
                            connection.source_port().as_str().into(),
                        ),
                        (
                            "destination_component".into(),
                            connection.destination_component().as_str().into(),
                        ),
                        (
                            "destination_port".into(),
                            connection.destination_port().as_str().into(),
                        ),
                    ]
                    .into(),
                )
                .build(),
            );
            continue;
        }
        let source_endpoint = (connection.source_component(), connection.source_port());
        let destination_endpoint = (
            connection.destination_component(),
            connection.destination_port(),
        );
        let pair = if source_endpoint <= destination_endpoint {
            (source_endpoint, destination_endpoint)
        } else {
            (destination_endpoint, source_endpoint)
        };
        if !seen_connections.insert(pair) {
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::File,
                    "files_connection_duplicate",
                )
                .with_params(
                    [
                        (
                            "source_component".into(),
                            connection.source_component().as_str().into(),
                        ),
                        (
                            "source_port".into(),
                            connection.source_port().as_str().into(),
                        ),
                        (
                            "destination_component".into(),
                            connection.destination_component().as_str().into(),
                        ),
                        (
                            "destination_port".into(),
                            connection.destination_port().as_str().into(),
                        ),
                    ]
                    .into(),
                )
                .build(),
            );
        }
    }
}

/// Resolves an endpoint, reporting its missing component or port independently.
fn resolve_connection_endpoint(
    component: &ComponentKey,
    port: &PortKey,
    endpoints: &ConnectionEndpoints<'_>,
    errors: &mut MessageCollector,
) -> Option<ConnectionPort> {
    let Some(ports) = endpoints.get(component) else {
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_connection_unknown_component",
            )
            .with_param("component", component.as_str())
            .with_object_path(Path::new(component.as_str()))
            .build(),
        );
        return None;
    };
    let Some(info) = ports.get(port) else {
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_connection_unknown_port",
            )
            .with_params(
                [
                    ("component".into(), component.as_str().into()),
                    ("port".into(), port.as_str().into()),
                ]
                .into(),
            )
            .with_object_path(Path::from((component.as_str(), port.as_str())))
            .build(),
        );
        return None;
    };
    Some(*info)
}

/// Axis-aligned bounding box in doubled integer coordinates so half-unit
/// centers from odd-dimension quarter-turn rotations remain exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CanvasBounds {
    /// Minimum X coordinate multiplied by 2.
    min_x2: i64,
    /// Maximum X coordinate multiplied by 2.
    max_x2: i64,
    /// Minimum Y coordinate multiplied by 2.
    min_y2: i64,
    /// Maximum Y coordinate multiplied by 2.
    max_y2: i64,
}

impl CanvasBounds {
    /// Creates a zero-area point bound.
    fn point(position: Position) -> Self {
        let left = i64::from(position.x()).saturating_mul(2);
        let top = i64::from(position.y()).saturating_mul(2);
        Self {
            min_x2: left,
            max_x2: left,
            min_y2: top,
            max_y2: top,
        }
    }

    /// Creates a bounding box from a top-left position, unrotated dimensions,
    /// and clockwise quarter-turn rotation about the center.
    fn rect(position: Position, dimensions: Dimension, rotation: Rotation) -> Self {
        let left = i64::from(position.x()).saturating_mul(2);
        let top = i64::from(position.y()).saturating_mul(2);
        let width = i64::from(dimensions.width());
        let height = i64::from(dimensions.height());
        match rotation {
            Rotation::Degrees0 | Rotation::Degrees180 => Self {
                min_x2: left,
                max_x2: left.saturating_add(width.saturating_mul(2)),
                min_y2: top,
                max_y2: top.saturating_add(height.saturating_mul(2)),
            },
            Rotation::Degrees90 | Rotation::Degrees270 => {
                let horizontal_center = left.saturating_add(width);
                let vertical_center = top.saturating_add(height);
                Self {
                    min_x2: horizontal_center.saturating_sub(height),
                    max_x2: horizontal_center.saturating_add(height),
                    min_y2: vertical_center.saturating_sub(width),
                    max_y2: vertical_center.saturating_add(width),
                }
            }
        }
    }

    /// Returns whether two bounds overlap (touching edges are allowed;
    /// points strictly inside a box or equal to another point overlap).
    const fn overlaps(self, other: Self) -> bool {
        axes_overlap(self.min_x2, self.max_x2, other.min_x2, other.max_x2)
            && axes_overlap(self.min_y2, self.max_y2, other.min_y2, other.max_y2)
    }
}

/// Checks 1D overlap where touching endpoints do not overlap, but two equal
/// zero-length points do.
const fn axes_overlap(a_min: i64, a_max: i64, b_min: i64, b_max: i64) -> bool {
    debug_assert!(a_min <= a_max, "canvas bounds must be ordered");
    debug_assert!(b_min <= b_max, "canvas bounds must be ordered");
    if a_min == a_max && b_min == b_max {
        a_min == b_min
    } else {
        a_min < b_max && b_min < a_max
    }
}

/// A canvas element whose diagnostic label is built only when it is reported.
#[derive(Clone, Copy)]
enum CanvasElement<'a> {
    /// A foreground decoration.
    ForegroundDecoration(&'a ForegroundDecoration),
    /// A nested component instance.
    Component(&'a ComponentInstance),
    /// An internal connection point for an exposed port.
    InterfaceComponent(&'a InterfaceComponent),
    /// A bend point of a connection, identified by its index in the midpoint list.
    ConnectionMidpoint(&'a Connection, usize),
}

impl CanvasElement<'_> {
    /// Returns the human-readable identifier used in overlap diagnostics.
    fn label(self) -> String {
        match self {
            Self::ForegroundDecoration(decoration) => {
                format!("foreground_decoration:{}", decoration.id())
            }
            Self::Component(component) => format!("component:{}", component.id()),
            Self::InterfaceComponent(interface) => {
                format!("interface_component:{}", interface.id())
            }
            Self::ConnectionMidpoint(connection, index) => format!(
                "connection:{}.{}-{}.{}[{index}]",
                connection.source_component(),
                connection.source_port(),
                connection.destination_component(),
                connection.destination_port(),
            ),
        }
    }
}

/// Appends one overlap summary with the total pair count and first example among
/// foreground decorations, component instances, interface components, and connection midpoints.
///
/// The reported example is the overlapping pair that comes first in canvas iteration order.
fn collect_canvas_overlap_errors(
    foreground_decorations: &[ForegroundDecoration],
    components: &[ComponentInstance],
    interface_components: &[InterfaceComponent],
    connections: &[Connection],
    errors: &mut MessageCollector,
) {
    let mut items: Vec<(CanvasElement<'_>, CanvasBounds)> = Vec::new();
    for decoration in foreground_decorations {
        items.push((
            CanvasElement::ForegroundDecoration(decoration),
            CanvasBounds::rect(
                decoration.position(),
                decoration.dimensions(),
                Rotation::Degrees0,
            ),
        ));
    }
    for component in components {
        items.push((
            CanvasElement::Component(component),
            CanvasBounds::rect(
                component.position(),
                component.gui_metadata().dimensions(),
                component.rotation(),
            ),
        ));
    }
    for interface in interface_components {
        items.push((
            CanvasElement::InterfaceComponent(interface),
            CanvasBounds::point(interface.position()),
        ));
    }
    for connection in connections {
        for (index, midpoint) in connection.line().midpoints().iter().enumerate() {
            items.push((
                CanvasElement::ConnectionMidpoint(connection, index),
                CanvasBounds::point(*midpoint),
            ));
        }
    }
    let Some((count, (first, second))) = count_overlaps(items.iter().map(|(_, bounds)| *bounds))
    else {
        return;
    };
    debug_assert!(count > 0);
    debug_assert!(first < second && second < items.len());
    let (Some((first, _)), Some((second, _))) = (items.get(first), items.get(second)) else {
        return;
    };
    let mut error = MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_canvas_overlap",
    )
    .with_params(
        [
            ("first".into(), first.label().into()),
            ("second".into(), second.label().into()),
        ]
        .into(),
    )
    .build();
    error.override_occurrence_count(count);
    errors.push(error);
}

/// Counts overlapping pairs and returns the count with the pair of indices that comes
/// first in iteration order, or `None` when nothing overlaps.
///
/// A sweep counts active Y intervals using endpoint indexes, without enumerating
/// overlapping pairs. Binary-searching the first non-isolated prefix preserves
/// the diagnostic example in O(n log^2 n) time, including on dense canvases.
fn count_overlaps(bounds: impl IntoIterator<Item = CanvasBounds>) -> Option<(u64, (usize, usize))> {
    let bounds: Vec<_> = bounds.into_iter().collect();
    if bounds.len() < 2 {
        return None;
    }
    let mut y_coordinates: Vec<_> = bounds
        .iter()
        .flat_map(|bounds| {
            let (start, end) = closed_overlap_range(bounds.min_y2, bounds.max_y2);
            [start, end]
        })
        .collect();
    y_coordinates.sort_unstable();
    y_coordinates.dedup();
    let mut events = Vec::with_capacity(bounds.len().saturating_mul(2));
    for (index, bounds) in bounds.iter().enumerate() {
        let (start_x, end_x) = closed_overlap_range(bounds.min_x2, bounds.max_x2);
        let (start_y, end_y) = closed_overlap_range(bounds.min_y2, bounds.max_y2);
        let start_y = y_coordinates.partition_point(|coordinate| *coordinate < start_y);
        let end_y = y_coordinates.partition_point(|coordinate| *coordinate < end_y);
        for (x, ending) in [(start_x, false), (end_x, true)] {
            events.push(CanvasSweepEvent {
                x,
                ending,
                index,
                start_y,
                end_y,
            });
        }
    }
    // Closed ranges include equal points, so starts precede ends at the same X.
    events.sort_unstable_by_key(|event| (event.x, event.ending));
    let count = count_swept_overlaps(&events, y_coordinates.len(), 0);
    if count == 0 {
        return None;
    }

    // Removing isolated elements at the front leaves the total unchanged.
    let mut first = 0;
    let mut last = bounds.len().saturating_sub(2);
    while first < last {
        let middle = first.saturating_add(last.saturating_sub(first) / 2);
        if count_swept_overlaps(&events, y_coordinates.len(), middle.saturating_add(1)) < count {
            last = middle;
        } else {
            first = middle.saturating_add(1);
        }
    }
    let mut remaining = bounds.iter().enumerate().skip(first);
    let (_, first_bounds) = remaining.next()?;
    let (second, _) = remaining.find(|(_, bounds)| first_bounds.overlaps(**bounds))?;
    Some((u64::try_from(count).unwrap_or(u64::MAX), (first, second)))
}

/// Encodes open rectangle interiors and zero-length points as closed integer ranges.
///
/// The extra coordinate between endpoints preserves overlap between interiors,
/// while excluding points on an edge. Canvas coordinates fit comfortably in i64.
const fn closed_overlap_range(min: i64, max: i64) -> (i64, i64) {
    debug_assert!(min <= max, "canvas bounds must be ordered before encoding");
    let start = min.saturating_mul(2);
    let end = max.saturating_mul(2);
    if min == max {
        (start, end)
    } else {
        (start.saturating_add(1), end.saturating_sub(1))
    }
}

/// Insertion or removal of one canvas bound during the X sweep.
#[derive(Debug)]
struct CanvasSweepEvent {
    /// Encoded horizontal coordinate.
    x: i64,
    /// Whether this event removes rather than inserts the bound.
    ending: bool,
    /// Original canvas iteration index.
    index: usize,
    /// Compressed inclusive lower Y endpoint.
    start_y: usize,
    /// Compressed inclusive upper Y endpoint.
    end_y: usize,
}

/// Counts overlaps among bounds at or after `first_index` in canvas order.
///
/// `u128` keeps the comparison between suffix counts exact even if the public
/// occurrence count would saturate.
fn count_swept_overlaps(
    events: &[CanvasSweepEvent],
    coordinate_count: usize,
    first_index: usize,
) -> u128 {
    let mut starts = CanvasEndpointCounts::new(coordinate_count);
    let mut ends = CanvasEndpointCounts::new(coordinate_count);
    let mut count = 0_u128;
    for event in events.iter().filter(|event| event.index >= first_index) {
        debug_assert!(event.start_y <= event.end_y && event.end_y < coordinate_count);
        let inserting = !event.ending;
        if inserting {
            let started = starts.prefix_sum(event.end_y.saturating_add(1));
            let ended = ends.prefix_sum(event.start_y);
            debug_assert!(
                ended <= started,
                "ended intervals must be a subset of started intervals"
            );
            let overlapping = started.saturating_sub(ended);
            count = count.saturating_add(u128::from(overlapping));
        }
        starts.update(event.start_y, inserting);
        ends.update(event.end_y, inserting);
    }
    debug_assert_eq!(
        starts.prefix_sum(coordinate_count),
        0,
        "all sweep intervals must be removed"
    );
    debug_assert_eq!(
        ends.prefix_sum(coordinate_count),
        0,
        "all sweep intervals must be removed"
    );
    count
}

/// Fenwick tree counting active endpoints in compressed coordinate order.
#[derive(Debug)]
struct CanvasEndpointCounts {
    /// One-based partial sums; entry zero is unused.
    tree: Vec<u64>,
}

impl CanvasEndpointCounts {
    /// Creates an empty endpoint index.
    fn new(coordinate_count: usize) -> Self {
        Self {
            tree: vec![0; coordinate_count.saturating_add(1)],
        }
    }

    /// Inserts or removes one endpoint.
    fn update(&mut self, coordinate: usize, inserting: bool) {
        debug_assert!(
            coordinate < self.tree.len().saturating_sub(1),
            "endpoint updates must stay within the endpoint index",
        );
        let mut index = coordinate.saturating_add(1);
        while let Some(count) = self.tree.get_mut(index) {
            *count = if inserting {
                count.saturating_add(1)
            } else {
                debug_assert!(*count > 0, "cannot remove an endpoint from an empty count");
                count.saturating_sub(1)
            };
            index = index.saturating_add(index & index.wrapping_neg());
        }
    }

    /// Counts endpoints strictly before the given compressed coordinate.
    #[allow(
        clippy::indexing_slicing,
        reason = "The sweep only queries compressed endpoint indices within the tree."
    )]
    fn prefix_sum(&self, mut end: usize) -> u64 {
        debug_assert!(
            end < self.tree.len(),
            "prefix queries must stay within the endpoint index"
        );
        let mut sum = 0_u64;
        while end != 0 {
            sum = sum.saturating_add(self.tree[end]);
            end &= end.saturating_sub(1);
        }
        sum
    }
}

/// Appends a localized error for each key that repeats an earlier key, in iteration order.
fn collect_duplicate_keys<'a, K: Ord + Display + 'a>(
    keys: impl IntoIterator<Item = &'a K>,
    message_key: &'static str,
    errors: &mut MessageCollector,
) {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            let key = key.to_string();
            errors.push(
                duplicate_key_error(message_key, &key)
                    .into_builder()
                    .with_object_path(Path::new(key))
                    .build(),
            );
        }
    }
}

/// Rejects the first key that repeats an earlier key, in iteration order.
///
/// `message_key` is the localized diagnostic, which receives the repeated key as `key`.
pub(crate) fn ensure_unique_keys<'a, K: Ord + Display + 'a>(
    keys: impl IntoIterator<Item = &'a K>,
    message_key: &'static str,
) -> Result<(), Message> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            return Err(duplicate_key_error(message_key, key));
        }
    }
    Ok(())
}

/// Collects entries read in file order, rejecting the first repeated key.
pub(crate) fn unique_entries<K: Ord + Display, T>(
    entries: impl IntoIterator<Item = (K, T)>,
    message_key: &'static str,
) -> Result<BTreeMap<K, T>, Message> {
    let mut map = BTreeMap::new();
    for (key, value) in entries {
        if map.contains_key(&key) {
            return Err(duplicate_key_error(message_key, &key));
        }
        map.insert(key, value);
    }
    Ok(map)
}

/// Reports a repeated key with the given localized diagnostic.
fn duplicate_key_error(message_key: &'static str, key: &impl Display) -> Message {
    MessageBuilder::new(MessageLevel::Error, MessageCategory::File, message_key)
        .with_param("key", key.to_string())
        .build()
}

/// Reports an incompatible connection role and domain.
pub(crate) fn invalid_port_kind_error(port_type: &str, kind: &str) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_invalid_port_kind",
    )
    .with_params(
        [
            ("type".into(), port_type.into()),
            ("kind".into(), kind.into()),
        ]
        .into(),
    )
    .build()
}

/// Rejects the first default row whose width differs from the table's column count.
pub(crate) fn validate_default_rows(
    rows: &[Vec<String>],
    column_count: usize,
) -> Result<(), Message> {
    rows.iter()
        .enumerate()
        .find(|(_, row)| row.len() != column_count)
        .map_or(Ok(()), |(index, row)| {
            Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_table_default_row_width",
            )
            .with_params(
                [
                    ("row".into(), index.to_string().into()),
                    ("values".into(), row.len().to_string().into()),
                    ("columns".into(), column_count.to_string().into()),
                ]
                .into(),
            )
            .build())
        })
}

/// Rejects a table whose unit list does not have one entry per column.
pub(crate) fn validate_unit_count(unit_count: usize, column_count: usize) -> Result<(), Message> {
    if unit_count == column_count {
        return Ok(());
    }
    Err(MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_table_unit_count_mismatch",
    )
    .with_params(
        [
            ("units".into(), unit_count.to_string().into()),
            ("columns".into(), column_count.to_string().into()),
        ]
        .into(),
    )
    .build())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_shareable_string::{ShareableString, SharedStringStore};
    use hrafnix_translation::generate_translation_map;

    /// Checks that every supported language substitutes all parameters.
    fn assert_translates_everywhere(message: &Message, english: &str) {
        let map = generate_translation_map(&SharedStringStore::new());
        let key = message.translate_data().message_key().as_str();
        assert_eq!(
            message
                .translated_message(&map, "en")
                .as_ref()
                .map(ShareableString::as_str),
            Some(english),
            "{key}"
        );
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            let translated = message.translated_message(&map, language).unwrap();
            assert!(!translated.as_str().contains("%{"), "{key}: {language}");
            for value in message.translate_data().message_params().values() {
                assert!(
                    translated.as_str().contains(value.as_str()),
                    "{key}: {language}: {value}"
                );
            }
            if language != "en" {
                assert_ne!(translated.as_str(), english, "{key}: {language}");
            }
        }
    }

    #[test]
    fn incompatible_port_kinds_have_localized_diagnostics() {
        for (port_type, kind) in [("input", "hydraulic"), ("power", "signal")] {
            assert_translates_everywhere(
                &invalid_port_kind_error(port_type, kind),
                &format!("Port type '{port_type}' does not support kind '{kind}'"),
            );
        }
    }

    #[test]
    fn builtin_icon_errors_have_localized_diagnostics() {
        assert_translates_everywhere(
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_component_builtin_icon",
            )
            .build(),
            "Component file icons must reference a file because component files have no built-in source",
        );
        assert_translates_everywhere(
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_component_instance_builtin_icon",
            )
            .with_param("component", "pump")
            .build(),
            "Component 'pump' uses a built-in icon, but its source is not a built-in component",
        );
    }

    #[test]
    fn invalid_icon_path_errors_have_localized_diagnostics() {
        assert_translates_everywhere(
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_invalid_component_icon_path",
            )
            .with_param("path", "../pump.svg")
            .build(),
            "Component icon file name '../pump.svg' must be 1-64 lowercase letters, digits, or underscores starting with a letter, followed by '.svg' or '.png', and must not be a reserved device name",
        );
        assert_translates_everywhere(
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_invalid_component_instance_icon_path",
            )
            .with_params(HashMap::from([
                ("component".into(), "pump".into()),
                ("path".into(), "../pump.svg".into()),
            ]))
            .build(),
            "Component 'pump' icon file name '../pump.svg' must be 1-64 lowercase letters, digits, or underscores starting with a letter, followed by '.svg' or '.png', and must not be a reserved device name",
        );
    }

    #[test]
    fn icon_file_names_must_be_plain_names_in_the_icons_directory() {
        for valid in ["pump.svg", "pump_2.png", "a.svg"] {
            assert!(is_valid_icon_file_name(valid.into()), "{valid}");
        }
        for invalid in [
            "",
            ".svg",
            "pump",
            "pump.jpg",
            "Pump.svg",
            "pump.SVG",
            "pump-icon.svg",
            "pump icon.svg",
            "../pump.svg",
            "./pump.svg",
            "icons/pump.svg",
            r"icons\pump.svg",
            "/pump.svg",
            r"C:\pump.svg",
            "con.svg",
            "lpt1.png",
        ] {
            assert!(!is_valid_icon_file_name(invalid.into()), "{invalid}");
        }
    }

    #[test]
    fn component_multi_port_has_localized_diagnostic() {
        assert_translates_everywhere(
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_component_multi_port",
            )
            .with_params(HashMap::from([
                ("port".into(), "flow".into()),
                ("type".into(), "power-multi".into()),
            ]))
            .build(),
            "Component port 'flow' cannot be a multiport (power-multi); expose a single port and connect it to a nested multiport instead",
        );
    }

    #[test]
    fn exposed_type_mismatch_has_localized_diagnostic() {
        assert_translates_everywhere(
            &MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "files_required_ports_exposed_type_mismatch",
            )
            .with_params(HashMap::from([
                ("component".into(), "pump".into()),
                ("ports".into(), "inlet".into()),
                ("exposed".into(), "flow".into()),
            ]))
            .build(),
            "Component 'pump' requires a connection to at least one of these ports: inlet. They reach only exposed ports of an incompatible type (flow); requirements are inherited only through exposed ports of the same role and domain",
        );
    }

    #[test]
    fn self_connection_has_localized_diagnostic() {
        let message = MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "files_connection_self",
        )
        .with_params(
            [
                ("component".into(), "pump".into()),
                ("port".into(), "flow".into()),
            ]
            .into(),
        )
        .build();
        assert_translates_everywhere(&message, "Port 'pump.flow' cannot connect to itself");
    }

    #[test]
    fn duplicate_connection_has_localized_diagnostic() {
        let message = MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "files_connection_duplicate",
        )
        .with_params(
            [
                ("source_component".into(), "pump".into()),
                ("source_port".into(), "out".into()),
                ("destination_component".into(), "valve".into()),
                ("destination_port".into(), "in".into()),
            ]
            .into(),
        )
        .build();
        assert_translates_everywhere(
            &message,
            "Duplicate connection between 'pump.out' and 'valve.in'",
        );
    }

    #[test]
    fn duplicate_keys_have_localized_diagnostics() {
        let cases = [
            ("files_duplicate_port_id", "Duplicate port ID 'pump'"),
            (
                "files_duplicate_interface_component_port",
                "Duplicate interface component for port 'pump'",
            ),
            (
                "files_duplicate_component_id",
                "Duplicate component ID 'pump'",
            ),
            (
                "files_duplicate_parameter_key",
                "Duplicate parameter key 'pump'",
            ),
            ("files_duplicate_global_key", "Duplicate global key 'pump'"),
            (
                "files_duplicate_variable_key",
                "Duplicate variable key 'pump'",
            ),
            ("files_duplicate_column_key", "Duplicate column key 'pump'"),
            (
                "files_duplicate_map_item_key",
                "Duplicate map item key 'pump'",
            ),
            (
                "files_duplicate_map_entry_key",
                "Duplicate map entry key 'pump'",
            ),
            (
                "files_duplicate_dependency_key",
                "Duplicate dependency name 'pump'",
            ),
            (
                "files_duplicate_translation_key",
                "Duplicate translation key 'pump'",
            ),
            (
                "files_duplicate_translation_language",
                "Duplicate translation language 'pump'",
            ),
        ];
        for (message_key, english) in cases {
            let keys = ["a", "pump", "b", "pump", "a"];
            let error = ensure_unique_keys(&keys, message_key).unwrap_err();
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(error.translate_data().message_key().as_str(), message_key);
            assert_translates_everywhere(&error, english);

            let entries = keys.into_iter().map(|key| (key, ()));
            assert_eq!(unique_entries(entries, message_key).unwrap_err(), error);
        }
        assert!(ensure_unique_keys(&["a", "b"], "files_duplicate_column_key").is_ok());
        assert_eq!(
            unique_entries([("b", 2), ("a", 1)], "files_duplicate_column_key").unwrap(),
            BTreeMap::from([("a", 1), ("b", 2)])
        );
    }

    #[test]
    fn table_shape_errors_have_localized_diagnostics() {
        let rows = vec![vec!["1".to_owned(); 2], vec!["1".to_owned(); 3]];
        assert!(validate_default_rows(&rows[..1], 2).is_ok());
        let error = validate_default_rows(&rows, 2).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_table_default_row_width"
        );
        assert_translates_everywhere(
            &error,
            "Table default row 1 has 3 values but the table has 2 columns",
        );

        assert!(validate_unit_count(2, 2).is_ok());
        let error = validate_unit_count(1, 3).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_table_unit_count_mismatch"
        );
        assert_translates_everywhere(
            &error,
            "Table unit count 1 does not match its column count 3",
        );
    }

    #[test]
    fn unknown_interface_ports_have_localized_diagnostics() {
        use hrafnix_domain::constant::{position::Position, rotation::Rotation};
        use hrafnix_keys::{component_key, port_key};

        let interfaces = [InterfaceComponent::new(
            component_key!("inlet").into(),
            port_key!("flow").into(),
            Position::new(0, 0),
            Rotation::Degrees0,
        )];
        let mut errors = MessageCollector::new();
        collect_component_interface_errors(&interfaces, &[], &[], &mut errors);
        assert_eq!(errors.len(), 1);
        assert_translates_everywhere(
            errors.first().unwrap(),
            "Interface component references unknown port 'flow'",
        );
    }

    #[test]
    fn canvas_bounds_handles_touching_edges_points_rotations_and_extremes() {
        let a = CanvasBounds::rect(
            Position::new(0, 0),
            Dimension::new(100, 50),
            Rotation::Degrees0,
        );
        // Touching right and bottom edges do not overlap.
        let right_touch = CanvasBounds::rect(
            Position::new(100, 0),
            Dimension::new(20, 50),
            Rotation::Degrees0,
        );
        let bottom_touch = CanvasBounds::rect(
            Position::new(0, 50),
            Dimension::new(100, 20),
            Rotation::Degrees0,
        );
        assert!(!a.overlaps(right_touch));
        assert!(!a.overlaps(bottom_touch));
        // Point on edge does not overlap; point strictly inside does.
        assert!(!a.overlaps(CanvasBounds::point(Position::new(0, 0))));
        assert!(!a.overlaps(CanvasBounds::point(Position::new(100, 25))));
        assert!(a.overlaps(CanvasBounds::point(Position::new(50, 25))));
        // Equal points overlap; distinct points do not.
        assert!(
            CanvasBounds::point(Position::new(10, 20))
                .overlaps(CanvasBounds::point(Position::new(10, 20)))
        );
        assert!(
            !CanvasBounds::point(Position::new(10, 20))
                .overlaps(CanvasBounds::point(Position::new(11, 20)))
        );
        // 90-degree rotation of 100x50 at (0, 0) centers at (50, 25) -> x in [25, 75], y in [-25, 75].
        let rotated = CanvasBounds::rect(
            Position::new(0, 0),
            Dimension::new(100, 50),
            Rotation::Degrees90,
        );
        assert!(rotated.overlaps(CanvasBounds::point(Position::new(50, -10))));
        assert!(!rotated.overlaps(CanvasBounds::point(Position::new(10, 25))));
        assert!(!rotated.overlaps(CanvasBounds::point(Position::new(25, 0))));
        // Extreme i32 coordinates do not overflow.
        let max_box = CanvasBounds::rect(
            Position::new(i32::MAX, i32::MAX),
            Dimension::new(u16::MAX, u16::MAX),
            Rotation::Degrees90,
        );
        let min_box = CanvasBounds::rect(
            Position::new(i32::MIN, i32::MIN),
            Dimension::new(u16::MAX, u16::MAX),
            Rotation::Degrees270,
        );
        assert!(!max_box.overlaps(min_box));
    }

    #[test]
    fn canvas_overlap_errors_have_localized_diagnostics() {
        use hrafnix_domain::constant::connection_line::ConnectionLine;
        use hrafnix_domain::constant::decoration_foreground::{
            ForegroundDecorationKind, TextDecoration,
        };
        use hrafnix_domain::constant::font_size::FontSize;
        use hrafnix_keys::{component_key, port_key};

        let decorations = [ForegroundDecoration::new(
            "label".into(),
            Position::new(0, 0),
            Dimension::new(100, 50),
            ForegroundDecorationKind::Text(TextDecoration::new(
                "Title".into(),
                FontSize::new(1200),
            )),
        )];
        let connections = [Connection::new(
            component_key!("a").into(),
            port_key!("out").into(),
            component_key!("b").into(),
            port_key!("in_port").into(),
            ConnectionLine::new(vec![Position::new(50, 25)]),
        )];
        let mut errors = MessageCollector::new();
        collect_canvas_overlap_errors(&decorations, &[], &[], &connections, &mut errors);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors.first().unwrap().occurrence_count(), 1);
        assert_translates_everywhere(
            errors.first().unwrap(),
            "Canvas elements 'foreground_decoration:label' and 'connection:a.out-b.in_port[0]' overlap",
        );
    }

    #[test]
    fn canvas_overlap_summary_counts_repeated_bend_points_and_preserves_other_errors() {
        use hrafnix_domain::constant::connection_line::ConnectionLine;
        use hrafnix_keys::{component_key, port_key};

        let connections = [
            Connection::new(
                component_key!("a").into(),
                port_key!("out").into(),
                component_key!("b").into(),
                port_key!("in_port").into(),
                // The consecutive repeat collapses; the later return to (0, 0) does not.
                ConnectionLine::new(vec![
                    Position::new(-10, -10),
                    Position::new(0, 0),
                    Position::new(0, 0),
                    Position::new(10, 10),
                    Position::new(0, 0),
                ]),
            ),
            Connection::new(
                component_key!("c").into(),
                port_key!("out").into(),
                component_key!("d").into(),
                port_key!("in_port").into(),
                ConnectionLine::new(vec![Position::new(10, 10), Position::new(10, 10)]),
            ),
        ];
        assert_eq!(connections[0].line().midpoints().len(), 4);
        assert_eq!(connections[1].line().midpoints(), &[Position::new(10, 10)]);
        let semantic_error = duplicate_key_error("files_duplicate_component_id", &"a");
        let mut errors = MessageCollector::from(semantic_error.clone());
        collect_canvas_overlap_errors(&[], &[], &[], &connections, &mut errors);
        assert_eq!(errors.len(), 2);
        assert_eq!(errors.first(), Some(&semantic_error));
        assert_eq!(errors.first().unwrap().occurrence_count(), 1);
        assert_eq!(errors.get(1).unwrap().occurrence_count(), 2);
        assert_translates_everywhere(
            errors.get(1).unwrap(),
            "Canvas elements 'connection:a.out-b.in_port[1]' and 'connection:a.out-b.in_port[3]' overlap",
        );
    }

    #[test]
    fn endpoint_counts_support_boundary_queries_and_balanced_removals() {
        let mut counts = CanvasEndpointCounts::new(3);
        counts.update(0, true);
        counts.update(2, true);
        assert_eq!(counts.prefix_sum(0), 0);
        assert_eq!(counts.prefix_sum(1), 1);
        assert_eq!(counts.prefix_sum(3), 2);
        counts.update(0, false);
        counts.update(2, false);
        assert_eq!(counts.prefix_sum(3), 0);
        assert_eq!(CanvasEndpointCounts::new(0).prefix_sum(0), 0);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "cannot remove an endpoint from an empty count")]
    fn endpoint_counts_reject_unbalanced_removals() {
        CanvasEndpointCounts::new(1).update(0, false);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "endpoint updates must stay within the endpoint index")]
    fn endpoint_counts_reject_updates_outside_the_index() {
        CanvasEndpointCounts::new(1).update(1, true);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "canvas bounds must be ordered before encoding")]
    fn overlap_encoding_rejects_reversed_bounds() {
        closed_overlap_range(1, 0);
    }

    #[test]
    fn swept_overlaps_match_all_pairs_comparison() {
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = |modulus: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i32::try_from((state >> 33) % modulus).unwrap()
        };
        for _ in 0..50 {
            let bounds: Vec<CanvasBounds> = (0..60)
                .map(|_| {
                    let position = Position::new(next(200) - 100, next(200) - 100);
                    match next(3) {
                        0 => CanvasBounds::point(position),
                        kind => CanvasBounds::rect(
                            position,
                            Dimension::new(
                                u16::try_from(next(40)).unwrap(),
                                u16::try_from(next(40)).unwrap(),
                            ),
                            if kind == 1 {
                                Rotation::Degrees0
                            } else {
                                Rotation::Degrees90
                            },
                        ),
                    }
                })
                .collect();
            assert_eq!(
                count_overlaps(bounds.iter().copied()),
                all_pairs_overlap_summary(&bounds),
            );
        }
        assert_eq!(count_overlaps([]), None);
    }

    /// Reference implementation independent of the indexed sweep.
    fn all_pairs_overlap_summary(bounds: &[CanvasBounds]) -> Option<(u64, (usize, usize))> {
        let mut count = 0_u64;
        let mut first_pair = None;
        for (first_index, first) in bounds.iter().enumerate() {
            for (second_index, second) in bounds.iter().enumerate().skip(first_index + 1) {
                if first.overlaps(*second) {
                    count += 1;
                    first_pair.get_or_insert((first_index, second_index));
                }
            }
        }
        first_pair.map(|pair| (count, pair))
    }

    #[test]
    fn swept_overlaps_preserve_edges_degenerate_bounds_and_canvas_order() {
        let bounds: Vec<_> = (-2..=2)
            .flat_map(|x| {
                (-2..=2).flat_map(move |y| {
                    (0..=2).flat_map(move |width| {
                        (0..=2).map(move |height| {
                            CanvasBounds::rect(
                                Position::new(x, y),
                                Dimension::new(width, height),
                                Rotation::Degrees0,
                            )
                        })
                    })
                })
            })
            .collect();
        for offset in 0..bounds.len() {
            let reordered: Vec<_> = bounds
                .iter()
                .cycle()
                .skip(offset)
                .take(bounds.len())
                .copied()
                .collect();
            assert_eq!(
                count_overlaps(reordered.iter().copied()),
                all_pairs_overlap_summary(&reordered),
                "offset {offset}",
            );
        }

        let points = [
            Position::new(100, 100),
            Position::new(50, 50),
            Position::new(-100, -100),
            Position::new(-100, -100),
            Position::new(100, 100),
        ];
        assert_eq!(
            count_overlaps(points.into_iter().map(CanvasBounds::point)),
            Some((2, (0, 4))),
        );
        assert_eq!(
            count_overlaps(points[1..4].iter().copied().map(CanvasBounds::point)),
            Some((1, (1, 2))),
        );

        let extremes = [
            CanvasBounds::point(Position::new(i32::MIN, i32::MIN)),
            CanvasBounds::point(Position::new(i32::MAX, i32::MAX)),
            CanvasBounds::rect(
                Position::new(i32::MIN, i32::MIN),
                Dimension::new(u16::MAX, u16::MAX),
                Rotation::Degrees0,
            ),
            CanvasBounds::rect(
                Position::new(i32::MAX, i32::MAX),
                Dimension::new(u16::MAX, 1),
                Rotation::Degrees90,
            ),
        ];
        assert_eq!(
            count_overlaps(extremes),
            all_pairs_overlap_summary(&extremes),
        );
    }

    #[test]
    fn large_aligned_canvases_have_no_overlaps() {
        for vertical in [true, false] {
            let bounds = (0..100_000).map(|index| {
                let (x, y) = if vertical { (0, index) } else { (index, 0) };
                CanvasBounds::point(Position::new(x, y))
            });
            assert_eq!(count_overlaps(bounds), None);
        }
        let rectangles = (0..100_000).map(|index| {
            CanvasBounds::rect(
                Position::new(0, index * 2),
                Dimension::new(10, 1),
                Rotation::Degrees0,
            )
        });
        assert_eq!(count_overlaps(rectangles), None);

        let isolated_prefix = (0..100_000)
            .chain(std::iter::once(99_999))
            .map(|y| CanvasBounds::point(Position::new(0, y)));
        assert_eq!(
            count_overlaps(isolated_prefix),
            Some((1, (99_999, 100_000))),
        );
    }

    #[test]
    fn large_dense_canvases_count_pairs_without_enumerating_them() {
        let count = 100_000_u64;
        let point = CanvasBounds::point(Position::new(0, 0));
        assert_eq!(
            count_overlaps(std::iter::repeat_n(point, usize::try_from(count).unwrap())),
            Some((count * (count - 1) / 2, (0, 1))),
        );
        let alternating = (0..count)
            .map(|index| CanvasBounds::point(Position::new(0, i32::try_from(index % 2).unwrap())));
        assert_eq!(
            count_overlaps(alternating),
            Some((count / 2 * (count / 2 - 1), (0, 2))),
        );
        let rectangles = (0..count).map(|index| {
            CanvasBounds::rect(
                Position::new(i32::try_from(index % 100).unwrap(), 0),
                Dimension::new(100, 100),
                Rotation::Degrees0,
            )
        });
        assert_eq!(
            count_overlaps(rectangles),
            Some((count * (count - 1) / 2, (0, 1))),
        );
    }

    #[test]
    fn blank_constraint_fields_fail_validation() {
        use crate::data::metadata_general::MetadataFile;
        use crate::data::translations::TranslationsFile;
        use hrafnix_datastore::definition::{
            ConstraintDefinition, GlobalObjectDefinition, ParameterObjectDefinition,
            VariableObjectDefinition,
        };
        use hrafnix_datastore::frozen::GlobalObjectFrozen;
        use hrafnix_domain::constant::GuiMetadata;
        use hrafnix_domain::minimum_version::MinimumVersion;

        let valid = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("p_a <= p_b", "a_exceeds_b"))
            .finish();
        let mut errors = MessageCollector::new();
        collect_constraint_errors(&valid, &mut errors);
        assert!(errors.is_empty());

        let invalid = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new("   ", "err"))
            .with(ConstraintDefinition::new("p_a <= p_b", ""))
            .finish();
        collect_constraint_errors(&invalid, &mut errors);
        assert_eq!(errors.len(), 2);
        let keys: Vec<_> = errors
            .iter()
            .map(|msg| msg.translate_data().message_key().as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "files_empty_constraint_expression",
                "files_empty_constraint_message",
            ]
        );
        assert_translates_everywhere(
            errors.iter().next().unwrap(),
            "Constraint expression must not be empty.",
        );
        assert_translates_everywhere(
            errors.iter().nth(1).unwrap(),
            "Constraint message must not be empty.",
        );
        let item_paths: Vec<_> = errors
            .iter()
            .map(|msg| msg.item_path().map(ToString::to_string))
            .collect();
        assert_eq!(
            item_paths,
            vec![
                Some("constraints/0".to_owned()),
                Some("constraints/1".to_owned())
            ]
        );

        let metadata = MetadataFile::new(
            "Test".into(),
            "".into(),
            "".into(),
            MinimumVersion::new(0, 1),
        );
        let model = ModelFile::new(
            metadata.clone(),
            Vec::new(),
            Vec::new(),
            &GlobalObjectFrozen::new(GlobalObjectDefinition::default()),
            Vec::new(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            invalid.clone(),
        );
        assert_eq!(model.validate_for_write().unwrap_err().len(), 2);

        let component = ComponentFile::new(
            metadata.clone(),
            ComponentSource::File {
                path: "test.hxc".into(),
            },
            GuiMetadata::new(Dimension::new(32, 32), Icon::File("icon.svg".into())),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            invalid.clone(),
        )
        .unwrap();
        assert_eq!(component.validate_for_write().unwrap_err().len(), 2);

        let child = ComponentInstance::new(
            hrafnix_keys::component_key!("child").into(),
            ComponentSource::File {
                path: "child.hxc".into(),
            },
            metadata.clone(),
            Position::new(0, 0),
            Rotation::Degrees0,
            GuiMetadata::new(Dimension::new(32, 32), Icon::File("icon.svg".into())),
            Vec::new(),
            hrafnix_datastore::frozen::ParameterObjectFrozen::new(
                ParameterObjectDefinition::default(),
            ),
            VariableObjectDefinition::default(),
            invalid,
            Vec::new(),
        );
        let model_with_bad_child = ModelFile::new(
            metadata.clone(),
            Vec::new(),
            Vec::new(),
            &GlobalObjectFrozen::new(GlobalObjectDefinition::default()),
            vec![child.clone()],
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        );
        model_with_bad_child.validate_for_write().unwrap();

        let component_with_bad_child = ComponentFile::new(
            metadata,
            ComponentSource::File {
                path: "test.hxc".into(),
            },
            GuiMetadata::new(Dimension::new(32, 32), Icon::File("icon.svg".into())),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![child],
            Vec::new(),
            Vec::new(),
            TranslationsFile::new("en".into(), BTreeMap::new()),
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
            ConstraintObjectDefinition::default(),
        )
        .unwrap();
        component_with_bad_child.validate_for_write().unwrap();
    }
}
