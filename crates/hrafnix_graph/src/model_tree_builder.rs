use crate::diagnostics::{
    builtin_source_missing_error, external_source_unresolved_error, missing_component_file_error,
    source_cycle_error, source_stale_error,
};
use crate::model_file_loader::ModelFiles;
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_built_in_registry::registry;
use hrafnix_common::paths::get_component_relative_path;
use hrafnix_domain::model_tree::{
    BuiltInComponent, Component, Connection, InterfaceComponent, Model, Port, UserComponent,
};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::cache::CachedFile;
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::component_instance::ComponentInstance;
use hrafnix_files::data::connection::Connection as ConnectionFile;
use hrafnix_files::data::interface_component::InterfaceComponent as InterfaceComponentFile;
use hrafnix_files::data::port::Port as PortFile;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Maximum number of resolved component nodes in a generated model tree (2^20).
///
/// Repeated references to the same component file are expanded into independent
/// subtrees, so the resolved size can grow exponentially with nesting depth.
pub const MAX_MODEL_TREE_COMPONENTS: usize = 1 << 20;

/// DFS visit state for iterative component dependency ordering.
enum VisitState {
    /// The component is currently on the active traversal path.
    Visiting,
    /// All transitive dependencies of this component have been ordered.
    Visited,
}

/// Active component frame during iterative dependency-order traversal.
struct OrderFrame {
    /// Project-relative path of the component file.
    path: Utf8PathBuf,
    /// Component file being traversed.
    file: Arc<CachedFile<ComponentFile>>,
    /// Index of the next child instance to inspect in document order.
    next_instance: usize,
}

/// Bottom-up dependency order and reference counts for reachable local component files.
struct ComponentOrder {
    /// Component files ordered with dependencies before their dependents.
    files: Vec<(Utf8PathBuf, Arc<CachedFile<ComponentFile>>)>,
    /// Total number of parent instances referencing each component file.
    use_counts: BTreeMap<Utf8PathBuf, usize>,
}

/// Resolved component definition and its direct child nodes, keyed by component file path.
struct ResolvedComponentFile {
    /// The loaded component file snapshot.
    file: Arc<CachedFile<ComponentFile>>,
    /// Resolved direct child components of this component file.
    children: Vec<Component>,
    /// Number of remaining parent instances referencing this component file.
    remaining_uses: usize,
}

/// Builds a resolved [`Model`] tree from a loaded [`ModelFiles`] snapshot.
///
/// Each saved [`ComponentInstance`] is expanded into either [`Component::BuiltIn`] or
/// [`Component::User`]. The tree is meant for simulation, so drawing data (placement, GUI
/// metadata, decorations, port locations, and connection lines) and document translations are
/// omitted. From document metadata, only display names are kept for diagnostics. Datastore
/// definitions retain their descriptions.
///
/// Local user components are first topologically ordered iteratively from leaves to roots,
/// then resolved into a map keyed by component file path before assembling the final model
/// tree. Repeated non-cyclic references to the same component
/// file produce independent [`UserComponent`] subtrees with their own instance ID
/// and parameter values.
///
/// # Errors
///
/// Returns every source diagnostic from [`ModelFiles::validate_sources`] (missing built-ins,
/// stale local component interfaces, and dependency cycles) at once. Otherwise returns a
/// single localized [`Message`] if an instance references an unresolved external package
/// component or a missing local component file, or if the expanded tree would exceed
/// [`MAX_MODEL_TREE_COMPONENTS`] nodes. The size is checked before any node is built.
pub fn generate_model_tree(model: &ModelFiles) -> Result<Model, MessageCollector> {
    let diagnostics = model.validate_sources();
    if diagnostics.has_errors() {
        return Err(diagnostics);
    }
    build_model_tree(model).map_err(MessageCollector::from)
}

/// Builds the tree after source validation, stopping at the first unexpected inconsistency.
fn build_model_tree(model: &ModelFiles) -> Result<Model, Message> {
    let model_file = model.model_file().file();
    let order = resolve_component_order(model)?;
    check_expanded_size(model, &order)?;
    let ComponentOrder { files, use_counts } = order;
    let mut resolved_files: BTreeMap<Utf8PathBuf, ResolvedComponentFile> = BTreeMap::new();

    for (path, component_file) in files {
        let children = resolve_instances(
            component_file.file().components(),
            &path,
            &mut resolved_files,
        )?;
        let remaining_uses = use_counts.get(&path).copied().unwrap_or(0);
        resolved_files.insert(
            path,
            ResolvedComponentFile {
                file: component_file,
                children,
                remaining_uses,
            },
        );
    }

    let components = resolve_instances(
        model_file.components(),
        model.model_relative_path(),
        &mut resolved_files,
    )?;

    Ok(Model::new(
        model_file.metadata().display_name().clone(),
        model_file.global_settings(),
        components,
        convert_connections(model_file.connections()),
        model_file.parameter_definition().clone(),
        model_file.variable_definition().clone(),
        model_file.constraint_definition().clone(),
    ))
}

/// Computes a bottom-up topological order of reachable local component files and their use counts.
fn resolve_component_order(model: &ModelFiles) -> Result<ComponentOrder, Message> {
    let mut states: BTreeMap<Utf8PathBuf, VisitState> = BTreeMap::new();
    let mut order = ComponentOrder {
        files: Vec::new(),
        use_counts: BTreeMap::new(),
    };
    let mut stack: Vec<OrderFrame> = Vec::new();

    for root_instance in model.model_file().file().components() {
        visit_reference(
            model,
            root_instance,
            model.model_relative_path(),
            &mut states,
            &mut order.use_counts,
            &mut stack,
        )?;

        while let Some(frame) = stack.last_mut() {
            let file = Arc::clone(&frame.file);
            let Some(instance) = file.file().components().get(frame.next_instance) else {
                if let Some(finished) = stack.pop() {
                    states.insert(finished.path.clone(), VisitState::Visited);
                    order.files.push((finished.path, finished.file));
                }
                continue;
            };
            frame.next_instance = frame.next_instance.saturating_add(1);
            let parent_path = frame.path.clone();
            visit_reference(
                model,
                instance,
                &parent_path,
                &mut states,
                &mut order.use_counts,
                &mut stack,
            )?;
        }
    }

    Ok(order)
}

/// Counts a local component reference and pushes its file onto `stack` on first visit.
fn visit_reference(
    model: &ModelFiles,
    instance: &ComponentInstance,
    parent_path: &Utf8Path,
    states: &mut BTreeMap<Utf8PathBuf, VisitState>,
    use_counts: &mut BTreeMap<Utf8PathBuf, usize>,
    stack: &mut Vec<OrderFrame>,
) -> Result<(), Message> {
    let ComponentSource::File { path } = instance.source() else {
        return Ok(());
    };
    let relative_path = get_component_relative_path(path);
    let Some(file) = model.component_files().get(&relative_path) else {
        return Err(missing_component_file_error(
            &relative_path,
            &Path::new(parent_path.as_str()),
            instance.id().as_str(),
        ));
    };

    match states.get(&relative_path) {
        Some(VisitState::Visiting) => {
            return Err(source_cycle_error(
                path,
                &Path::new(parent_path.as_str()),
                instance.id().as_str(),
            ));
        }
        Some(VisitState::Visited) => {}
        None => {
            states.insert(relative_path.clone(), VisitState::Visiting);
            stack.push(OrderFrame {
                path: relative_path.clone(),
                file: Arc::clone(file),
                next_instance: 0,
            });
        }
    }
    let count = use_counts.entry(relative_path).or_insert(0);
    *count = count.saturating_add(1);
    Ok(())
}

/// Rejects models whose fully expanded tree would exceed [`MAX_MODEL_TREE_COMPONENTS`] nodes.
fn check_expanded_size(model: &ModelFiles, order: &ComponentOrder) -> Result<(), Message> {
    let mut sizes: BTreeMap<&Utf8Path, usize> = BTreeMap::new();
    for (path, component_file) in &order.files {
        let size = expanded_size(component_file.file().components(), &sizes);
        sizes.insert(path.as_path(), size);
    }
    if expanded_size(model.model_file().file().components(), &sizes) > MAX_MODEL_TREE_COMPONENTS {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "design_model_tree_too_large",
        )
        .with_param("limit", MAX_MODEL_TREE_COMPONENTS.to_string())
        .with_file_path(Some(Path::new(model.model_relative_path().as_str())))
        .build());
    }
    Ok(())
}

/// Counts the nodes `instances` expand into, capped just above the limit to avoid overflow.
fn expanded_size(instances: &[ComponentInstance], sizes: &BTreeMap<&Utf8Path, usize>) -> usize {
    let cap = MAX_MODEL_TREE_COMPONENTS.saturating_add(1);
    instances.iter().fold(0_usize, |total, instance| {
        let nested = match instance.source() {
            ComponentSource::File { path } => sizes
                .get(get_component_relative_path(path).as_path())
                .copied()
                .unwrap_or(0),
            ComponentSource::Builtin { .. } | ComponentSource::ExternalFile { .. } => 0,
        };
        total.saturating_add(1).saturating_add(nested).min(cap)
    })
}

/// Resolves an ordered slice of component instances into model-tree [`Component`] nodes
/// using the already-resolved component map.
fn resolve_instances(
    instances: &[ComponentInstance],
    parent_path: &Utf8Path,
    resolved_files: &mut BTreeMap<Utf8PathBuf, ResolvedComponentFile>,
) -> Result<Vec<Component>, Message> {
    let mut components = Vec::with_capacity(instances.len());
    for instance in instances {
        components.push(resolve_instance(instance, parent_path, resolved_files)?);
    }
    Ok(components)
}

/// Resolves a single component instance into a built-in or user-defined [`Component`].
fn resolve_instance(
    instance: &ComponentInstance,
    parent_path: &Utf8Path,
    resolved_files: &mut BTreeMap<Utf8PathBuf, ResolvedComponentFile>,
) -> Result<Component, Message> {
    match instance.source() {
        ComponentSource::Builtin { key } => {
            if registry::get(key).is_none() {
                return Err(builtin_source_missing_error(
                    key,
                    &Path::new(parent_path.as_str()),
                    instance.id().as_str(),
                ));
            }
            Ok(Component::BuiltIn(BuiltInComponent::new(
                instance.id().clone(),
                key.clone(),
                instance.metadata().display_name().clone(),
                convert_ports(instance.ports()),
                instance.parameters().clone(),
            )))
        }
        ComponentSource::File { path } => {
            let relative_path = get_component_relative_path(path);
            let Some(entry) = resolved_files.get_mut(relative_path.as_path()) else {
                return Err(missing_component_file_error(
                    &relative_path,
                    &Path::new(parent_path.as_str()),
                    instance.id().as_str(),
                ));
            };
            let cached_file = Arc::clone(&entry.file);
            let component_file = cached_file.file();

            if component_file.interface_hash() != instance.interface_hash() {
                return Err(source_stale_error(
                    path,
                    &Path::new(parent_path.as_str()),
                    instance.id().as_str(),
                ));
            }

            entry.remaining_uses = entry.remaining_uses.saturating_sub(1);
            let children = if entry.remaining_uses == 0 {
                resolved_files
                    .remove(relative_path.as_path())
                    .map_or_else(Vec::new, |resolved| resolved.children)
            } else {
                entry.children.clone()
            };

            Ok(Component::User(UserComponent::new(
                instance.id().clone(),
                component_file.metadata().display_name().clone(),
                component_file.source().clone(),
                convert_ports(component_file.ports()),
                children,
                convert_interface_components(component_file.interface_components()),
                convert_connections(component_file.connections()),
                instance.parameters().clone(),
                component_file.variable_definition().clone(),
                component_file.constraint_definition().clone(),
            )))
        }
        ComponentSource::ExternalFile { package, path } => Err(external_source_unresolved_error(
            package,
            path,
            &Path::new(parent_path.as_str()),
            Some(instance.id().as_str()),
        )),
    }
}

/// Drops display and drawing data from saved ports.
fn convert_ports(ports: &[PortFile]) -> Vec<Port> {
    ports
        .iter()
        .map(|port| Port::new(port.id().clone(), port.port_type(), port.required()))
        .collect()
}

/// Drops drawing paths from saved connections.
fn convert_connections(connections: &[ConnectionFile]) -> Vec<Connection> {
    connections
        .iter()
        .map(|connection| {
            Connection::new(
                connection.source_component().clone(),
                connection.source_port().clone(),
                connection.destination_component().clone(),
                connection.destination_port().clone(),
            )
        })
        .collect()
}

/// Drops placement from saved interface components.
fn convert_interface_components(interfaces: &[InterfaceComponentFile]) -> Vec<InterfaceComponent> {
    interfaces
        .iter()
        .map(|interface| InterfaceComponent::new(interface.id().clone(), interface.port().clone()))
        .collect()
}
