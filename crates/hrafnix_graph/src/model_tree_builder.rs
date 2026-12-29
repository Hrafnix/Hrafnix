use crate::diagnostics::{
    builtin_source_missing_error, external_source_unresolved_error, missing_component_file_error,
    source_cycle_error, source_stale_error,
};
use crate::model_file_loader::ModelFiles;
use crate::model_tree::{
    BuiltInComponent, Component, Connection, InterfaceComponent, Model, Port, UserComponent,
};
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_built_in_registry::registry;
use hrafnix_common::paths::get_component_relative_path;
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
pub(crate) const MAX_MODEL_TREE_COMPONENTS: usize = 1 << 20;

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
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub(crate) fn generate_model_tree(model: &ModelFiles) -> Result<Model, MessageCollector> {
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
    let path = Utf8Path::new(path.as_str());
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
                .get(get_component_relative_path(Utf8Path::new(path.as_str())).as_path())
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
            let path = Utf8Path::new(path.as_str());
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
            Utf8Path::new(path.as_str()),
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

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::panic)]
mod tests {
    use crate::model_file_loader::ModelFileLoader;
    use crate::model_tree::Component;
    use crate::model_tree_builder::generate_model_tree;
    use crate::test_common::{COMPONENT, MODEL, ProjectDir, instance};
    use hrafnix_domain::port::PortType;
    use hrafnix_files::cache::FileCache;
    use hrafnix_message::path::Path;
    use hrafnix_shareable_string::SharedStringStore;
    use serde_json::json;
    use std::thread;

    #[test]
    fn generates_model_tree_with_nested_user_and_builtin_components() {
        let directory = ProjectDir::new();
        let parent = instance("parent", json!({"type": "file", "path": "parent.hxc"}));
        let top_builtin = instance(
            "top_constant",
            json!({"type": "builtin", "plugin": "signal", "component_key": "constant", "version": 1}),
        );
        directory.write(
            "models/tree.hxm",
            "model",
            MODEL,
            json!([parent, top_builtin]),
        );

        let gain_definition = json!({
            "key": "p_gain",
            "type": "number",
            "description": "Gain",
            "default": "1",
            "constraint": {"type": "none"}
        });
        let mut leaf_a = instance("leaf_a", json!({"type": "file", "path": "leaf.hxc"}));
        leaf_a["parameters"] = json!([{
            "key": "p_gain",
            "type": "number",
            "definition": {"description": "Gain", "default": "1", "constraint": {"type": "none"}},
            "value": "1"
        }]);
        let mut leaf_b = instance("leaf_b", json!({"type": "file", "path": "leaf.hxc"}));
        leaf_b["parameters"] = json!([{
            "key": "p_gain",
            "type": "number",
            "definition": {"description": "Gain", "default": "1", "constraint": {"type": "none"}},
            "value": "2"
        }]);
        directory.write(
            "components/parent.hxc",
            "component",
            COMPONENT,
            json!([leaf_a, leaf_b]),
        );
        let mut leaf_template: serde_json::Value = serde_json::from_str(COMPONENT).unwrap();
        leaf_template["component"]["parameter_definition"] = json!([gain_definition]);
        directory.write(
            "components/leaf.hxc",
            "component",
            &leaf_template.to_string(),
            json!([instance(
                "inner_constant",
                json!({"type": "builtin", "plugin": "signal", "component_key": "constant", "version": 1})
            )]),
        );

        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader.load_model(&directory.0, "tree.hxm".into()).unwrap();
        let tree = generate_model_tree(&files).unwrap();

        assert_eq!(tree.components().len(), 2);
        let Component::User(parent_node) = &tree.components()[0] else {
            panic!("expected user component");
        };
        assert_eq!(parent_node.id().as_str(), "parent");
        assert_eq!(parent_node.components().len(), 2);

        for (child, expected_id) in [
            (&parent_node.components()[0], "leaf_a"),
            (&parent_node.components()[1], "leaf_b"),
        ] {
            let Component::User(leaf) = child else {
                panic!("expected nested user component");
            };
            assert_eq!(leaf.id().as_str(), expected_id);
            assert_eq!(leaf.components().len(), 1);
            let Component::BuiltIn(inner) = &leaf.components()[0] else {
                panic!("expected nested built-in component");
            };
            assert_eq!(inner.id().as_str(), "inner_constant");
            assert_eq!(inner.key().to_string(), "signal.constant@1");
        }
        let (Component::User(first_leaf), Component::User(second_leaf)) =
            (&parent_node.components()[0], &parent_node.components()[1])
        else {
            panic!("expected nested user components");
        };
        assert_eq!(
            first_leaf.parameter_definition(),
            second_leaf.parameter_definition()
        );
        assert_ne!(
            first_leaf.parameters().get("p_gain").unwrap(),
            second_leaf.parameters().get("p_gain").unwrap()
        );

        let Component::BuiltIn(top) = &tree.components()[1] else {
            panic!("expected built-in component");
        };
        assert_eq!(top.id().as_str(), "top_constant");
        assert_eq!(top.key().to_string(), "signal.constant@1");
    }

    #[test]
    fn generate_model_tree_keeps_simulation_ports_interfaces_and_connections() {
        let directory = ProjectDir::new();
        let input_port = |id: &str| {
            json!({
                "id": id, "display_name": "Input", "required": false,
                "type": "input", "kind": "signal",
                "gui_metadata": {"location": {"x": 0, "y": 25}}
            })
        };
        let mut block = instance("block", json!({"type": "file", "path": "block.hxc"}));
        block["ports"] = json!([input_port("signal_in")]);
        directory.write("models/ports.hxm", "model", MODEL, json!([block]));

        let mut sink = instance("sink", json!({"type": "file", "path": "sink.hxc"}));
        sink["ports"] = json!([input_port("x")]);
        let mut block_file: serde_json::Value = serde_json::from_str(COMPONENT).unwrap();
        block_file["component"]["ports"] = json!([input_port("signal_in")]);
        block_file["component"]["interface_components"] = json!([
            {"id": "inlet", "port": "signal_in", "position": {"x": -100, "y": 25}, "rotation": 90}
        ]);
        block_file["component"]["connections"] = json!([{
            "source_component": "inlet", "source_port": "signal_in",
            "destination_component": "sink", "destination_port": "x",
            "line": {"midpoints": [{"x": 5, "y": 5}]}
        }]);
        directory.write(
            "components/block.hxc",
            "component",
            &block_file.to_string(),
            json!([sink]),
        );
        let mut sink_file: serde_json::Value = serde_json::from_str(COMPONENT).unwrap();
        sink_file["component"]["ports"] = json!([input_port("x")]);
        directory.write(
            "components/sink.hxc",
            "component",
            &sink_file.to_string(),
            json!([]),
        );

        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader.load_model(&directory.0, "ports.hxm".into()).unwrap();
        let tree = generate_model_tree(&files).unwrap();

        let [Component::User(block)] = tree.components() else {
            panic!("expected one user component");
        };
        assert_eq!(block.display_name().as_str(), "Example");
        let [port] = block.ports() else {
            panic!("expected one port");
        };
        assert_eq!(port.id().as_str(), "signal_in");
        assert!(matches!(port.port_type(), PortType::Input(_)));
        assert!(!port.required());

        let [interface] = block.interface_components() else {
            panic!("expected one interface component");
        };
        assert_eq!(interface.id().as_str(), "inlet");
        assert_eq!(interface.port().as_str(), "signal_in");

        let [connection] = block.connections() else {
            panic!("expected one connection");
        };
        assert_eq!(connection.source().component().as_str(), "inlet");
        assert_eq!(connection.source().port().as_str(), "signal_in");
        assert_eq!(connection.destination().component().as_str(), "sink");
        assert_eq!(connection.destination().port().as_str(), "x");

        let [Component::User(sink)] = block.components() else {
            panic!("expected nested sink component");
        };
        assert_eq!(sink.ports()[0].id().as_str(), "x");
    }

    #[test]
    fn generate_model_tree_rejects_exponential_expansion_before_building() {
        const LEVELS: usize = 64;
        let directory = ProjectDir::new();
        let pair = |level: usize| {
            let source = json!({"type": "file", "path": format!("level_{level}.hxc")});
            json!([instance("left", source.clone()), instance("right", source)])
        };
        directory.write("models/wide.hxm", "model", MODEL, pair(0));
        for level in 0..LEVELS {
            let children = if level + 1 == LEVELS {
                json!([])
            } else {
                pair(level + 1)
            };
            directory.write(
                &format!("components/level_{level}.hxc"),
                "component",
                COMPONENT,
                children,
            );
        }

        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader.load_model(&directory.0, "wide.hxm".into()).unwrap();
        let errors = generate_model_tree(&files).unwrap_err();
        assert_eq!(errors.len(), 1);
        let error = errors.first().unwrap();
        assert_eq!(
            error.translate_data().message_key(),
            "design_model_tree_too_large"
        );
        assert_eq!(error.file_path(), Some(&Path::new("models/wide.hxm")));
    }

    /// Writes a model whose tree has `2^(levels + 1) - 2` user components plus `extra_builtins`
    /// built-ins.
    fn write_wide_project(directory: &ProjectDir, levels: usize, extra_builtins: usize) {
        let pair = |level: usize| {
            let source = json!({"type": "file", "path": format!("level_{level}.hxc")});
            vec![instance("left", source.clone()), instance("right", source)]
        };
        let mut root = pair(0);
        root.extend((0..extra_builtins).map(|index| {
            instance(
                &format!("constant_{index}"),
                json!({"type": "builtin", "plugin": "signal", "component_key": "constant", "version": 1}),
            )
        }));
        directory.write("models/limit.hxm", "model", MODEL, json!(root));
        for level in 0..levels {
            let next = level.saturating_add(1);
            let children = if next == levels {
                Vec::new()
            } else {
                pair(next)
            };
            directory.write(
                &format!("components/level_{level}.hxc"),
                "component",
                COMPONENT,
                json!(children),
            );
        }
    }

    /// Counts every node in a resolved tree without recursion.
    fn count_components(components: &[Component]) -> usize {
        let mut stack: Vec<&Component> = components.iter().collect();
        let mut count = 0;
        while let Some(component) = stack.pop() {
            count = usize::saturating_add(count, 1);
            if let Component::User(user) = component {
                stack.extend(user.components());
            }
        }
        count
    }

    #[test]
    fn generate_model_tree_builds_a_large_tree_under_the_limit() {
        let directory = ProjectDir::new();
        write_wide_project(&directory, 15, 2);
        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader.load_model(&directory.0, "limit.hxm".into()).unwrap();
        let tree = generate_model_tree(&files).unwrap();
        assert_eq!(count_components(tree.components()), 1 << 16);
    }

    #[test]
    fn generate_model_tree_rejects_one_component_over_the_limit() {
        // 2^20 - 2 user components plus 3 built-ins is MAX_MODEL_TREE_COMPONENTS + 1.
        let directory = ProjectDir::new();
        write_wide_project(&directory, 19, 3);
        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader.load_model(&directory.0, "limit.hxm".into()).unwrap();
        let errors = generate_model_tree(&files).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "design_model_tree_too_large"
        );
    }

    #[test]
    fn builds_and_drops_a_deep_tree_on_a_small_stack() {
        const DEPTH: usize = 1024;
        let directory = ProjectDir::new();
        let reference = |id, level| {
            instance(
                id,
                json!({"type": "file", "path": format!("level_{level}.hxc")}),
            )
        };
        directory.write(
            "models/deep.hxm",
            "model",
            MODEL,
            json!([reference("first", 0), reference("second", 0)]),
        );
        for level in 0..DEPTH {
            let children = if level + 1 == DEPTH {
                json!([])
            } else {
                json!([reference("child", level + 1)])
            };
            directory.write(
                &format!("components/level_{level}.hxc"),
                "component",
                COMPONENT,
                children,
            );
        }

        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader.load_model(&directory.0, "deep.hxm".into()).unwrap();
        thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || {
                let tree = generate_model_tree(&files).unwrap();
                assert_eq!(tree.components().len(), 2);
                for branch in tree.components() {
                    let mut current = std::slice::from_ref(branch);
                    for _ in 0..DEPTH {
                        let [Component::User(child)] = current else {
                            panic!("expected one user component at each level");
                        };
                        current = child.components();
                    }
                    assert_eq!(current.len(), 0);
                }
                let mut cloned = tree.clone();
                assert_eq!(cloned, tree);
                cloned.launder(&SharedStringStore::new());
                assert_eq!(cloned, tree);
                drop(cloned);
                drop(tree);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn generate_model_tree_rejects_cycles_stale_interfaces_and_missing_builtins() {
        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));

        // Cycle
        let cycle_dir = ProjectDir::new();
        let self_ref = json!({"type": "file", "path": "recursive.hxc"});
        cycle_dir.write(
            "models/cycle.hxm",
            "model",
            MODEL,
            json!([instance("root", self_ref.clone())]),
        );
        cycle_dir.write(
            "components/recursive.hxc",
            "component",
            COMPONENT,
            json!([instance("self_child", self_ref)]),
        );
        let cycle_files = loader.load_model(&cycle_dir.0, "cycle.hxm".into()).unwrap();
        let cycle_err = generate_model_tree(&cycle_files).unwrap_err();
        let cycle_err = cycle_err.first().unwrap();
        assert_eq!(
            cycle_err.translate_data().message_key(),
            "design_instance_source_cycle"
        );
        assert_eq!(
            cycle_err.file_path(),
            Some(&Path::new("components/recursive.hxc"))
        );
        assert_eq!(cycle_err.object_path(), Some(&Path::new("self_child")));

        // Multi-hop cycle (a -> b -> a)
        let multi_cycle_dir = ProjectDir::new();
        let a_ref = json!({"type": "file", "path": "a.hxc"});
        let b_ref = json!({"type": "file", "path": "b.hxc"});
        multi_cycle_dir.write(
            "models/multi_cycle.hxm",
            "model",
            MODEL,
            json!([instance("root_a", a_ref.clone())]),
        );
        multi_cycle_dir.write(
            "components/a.hxc",
            "component",
            COMPONENT,
            json!([instance("to_b", b_ref)]),
        );
        multi_cycle_dir.write(
            "components/b.hxc",
            "component",
            COMPONENT,
            json!([instance("back_to_a", a_ref)]),
        );
        let multi_cycle_files = loader
            .load_model(&multi_cycle_dir.0, "multi_cycle.hxm".into())
            .unwrap();
        let multi_cycle_err = generate_model_tree(&multi_cycle_files).unwrap_err();
        let multi_cycle_err = multi_cycle_err.first().unwrap();
        assert_eq!(
            multi_cycle_err.translate_data().message_key(),
            "design_instance_source_cycle"
        );
        assert_eq!(
            multi_cycle_err.file_path(),
            Some(&Path::new("components/b.hxc"))
        );
        assert_eq!(multi_cycle_err.object_path(), Some(&Path::new("back_to_a")));

        // Stale interface
        let stale_dir = ProjectDir::new();
        let mut direct = instance("direct", json!({"type": "file", "path": "child.hxc"}));
        direct["ports"] = json!([{
            "id": "signal_out", "display_name": "Signal", "required": false,
            "type": "output", "kind": "signal",
            "gui_metadata": {"location": {"x": 100, "y": 25}}
        }]);
        stale_dir.write("models/stale.hxm", "model", MODEL, json!([direct]));
        stale_dir.write("components/child.hxc", "component", COMPONENT, json!([]));
        let stale_files = loader.load_model(&stale_dir.0, "stale.hxm".into()).unwrap();
        let stale_err = generate_model_tree(&stale_files).unwrap_err();
        let stale_err = stale_err.first().unwrap();
        assert_eq!(
            stale_err.translate_data().message_key(),
            "design_instance_source_stale"
        );
        assert_eq!(stale_err.file_path(), Some(&Path::new("models/stale.hxm")));
        assert_eq!(stale_err.object_path(), Some(&Path::new("direct")));

        // Missing built-in
        let missing_dir = ProjectDir::new();
        missing_dir.write(
            "models/missing.hxm",
            "model",
            MODEL,
            json!([instance(
                "bad_builtin",
                json!({"type": "builtin", "plugin": "signal", "component_key": "missing", "version": 1})
            )]),
        );
        let missing_files = loader
            .load_model(&missing_dir.0, "missing.hxm".into())
            .unwrap();
        let missing_err = generate_model_tree(&missing_files).unwrap_err();
        let missing_err = missing_err.first().unwrap();
        assert_eq!(
            missing_err.translate_data().message_key(),
            "design_instance_builtin_source_missing"
        );
        assert_eq!(
            missing_err.file_path(),
            Some(&Path::new("models/missing.hxm"))
        );
        assert_eq!(missing_err.object_path(), Some(&Path::new("bad_builtin")));
    }

    #[test]
    fn generate_model_tree_reports_all_source_errors_together() {
        let directory = ProjectDir::new();
        let mut stale = instance("stale", json!({"type": "file", "path": "child.hxc"}));
        stale["ports"] = json!([{
            "id": "signal_out", "display_name": "Signal", "required": false,
            "type": "output", "kind": "signal",
            "gui_metadata": {"location": {"x": 100, "y": 25}}
        }]);
        directory.write(
            "models/errors.hxm",
            "model",
            MODEL,
            json!([
                stale,
                instance(
                    "bad_builtin",
                    json!({"type": "builtin", "plugin": "signal", "component_key": "missing", "version": 1})
                )
            ]),
        );
        directory.write("components/child.hxc", "component", COMPONENT, json!([]));

        let loader = ModelFileLoader::new(FileCache::new(SharedStringStore::new()));
        let files = loader
            .load_model(&directory.0, "errors.hxm".into())
            .unwrap();
        let errors = generate_model_tree(&files).unwrap_err();
        let keys: Vec<_> = errors
            .iter()
            .map(|error| error.translate_data().message_key().to_string())
            .collect();
        assert_eq!(
            keys,
            [
                "design_instance_builtin_source_missing",
                "design_instance_source_stale",
            ]
        );
    }
}
