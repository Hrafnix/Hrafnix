//! Tests building resolved model trees from loaded model files.

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::panic)]

mod common;

use common::{COMPONENT, MODEL, ProjectDir, instance};
use hrafnix_domain::model_tree::Component;
use hrafnix_domain::port::PortType;
use hrafnix_files::cache::FileCache;
use hrafnix_graph::model_file_loader::ModelFileLoader;
use hrafnix_graph::model_tree_builder::generate_model_tree;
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
            "design_instance_source_stale",
            "design_instance_builtin_source_missing"
        ]
    );
}
