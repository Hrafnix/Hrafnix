/// Resolved built-in component nodes.
pub(crate) mod built_in_component;
/// Resolved component enum (built-in or user-defined).
pub(crate) mod component;
/// Resolved connections without drawing paths.
pub(crate) mod connection;
/// Resolved exposed-port connection points without drawing data.
pub(crate) mod interface_component;
/// Resolved root model snapshots.
pub(crate) mod model;
/// Resolved functional ports without display or drawing data.
pub(crate) mod port;
/// Resolved user-defined component nodes.
pub(crate) mod user_component;

pub(crate) use built_in_component::BuiltInComponent;
pub(crate) use component::Component;
pub(crate) use connection::Connection;
pub(crate) use interface_component::InterfaceComponent;
pub(crate) use model::Model;
pub(crate) use port::Port;
pub(crate) use user_component::UserComponent;

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::{BuiltInComponent, Component, Model, UserComponent};
    use hrafnix_datastore::definition::{
        ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::ParameterObjectFrozen;
    use hrafnix_domain::source::ComponentSource;
    use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey};
    use hrafnix_model_settings::default_model_global_settings;
    use hrafnix_shareable_string::SharedStringStore;
    use std::thread;

    fn sample_builtin(id: &str) -> BuiltInComponent {
        BuiltInComponent::new(
            ComponentKey::new(id.into()).unwrap(),
            BuiltinComponentKey::new(
                PluginKey::new("signal".into()).unwrap(),
                ComponentKey::new("constant".into()).unwrap(),
                1,
            ),
            "Constant".into(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
        )
    }

    fn sample_user(id: &str, children: Vec<Component>) -> UserComponent {
        UserComponent::new(
            ComponentKey::new(id.into()).unwrap(),
            "User Block".into(),
            ComponentSource::File {
                path: "user.hxc".into(),
            },
            Vec::new(),
            children,
            Vec::new(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::builder().finish(),
        )
    }

    #[test]
    fn model_tree_laundering_interns_nested_strings_without_changing_values() {
        let store = SharedStringStore::new();
        let model_name = store.get("Root Model");
        let user_id = store.get("user_block");
        let builtin_id = store.get("builtin_leaf");
        let plugin = store.get("signal");

        let user = sample_user(
            "user_block",
            vec![Component::BuiltIn(sample_builtin("builtin_leaf"))],
        );
        let original = Model::new(
            "Root Model".into(),
            default_model_global_settings(),
            vec![Component::User(user)],
            Vec::new(),
            ParameterObjectDefinition::builder().finish(),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::builder().finish(),
        );

        let mut laundered = original.clone();
        assert!(!laundered.display_name().ptr_eq(&model_name));
        laundered.launder(&store);
        assert_eq!(laundered, original);
        assert!(laundered.display_name().ptr_eq(&model_name));

        let Component::User(user_node) = &laundered.components()[0] else {
            panic!("expected user component");
        };
        assert!(user_node.id().as_shareable_string().ptr_eq(&user_id));

        let Component::BuiltIn(builtin_node) = &user_node.components()[0] else {
            panic!("expected built-in component");
        };
        assert!(builtin_node.id().as_shareable_string().ptr_eq(&builtin_id));
        assert!(
            builtin_node
                .key()
                .plugin()
                .as_shareable_string()
                .ptr_eq(&plugin)
        );
    }

    #[test]
    fn user_component_clone_preserves_mixed_nested_child_order() {
        let nested = sample_user(
            "nested",
            vec![
                Component::User(sample_user("deep_leaf", Vec::new())),
                Component::BuiltIn(sample_builtin("inner_builtin")),
            ],
        );
        let root = sample_user(
            "root",
            vec![
                Component::BuiltIn(sample_builtin("first_builtin")),
                Component::User(nested),
                Component::BuiltIn(sample_builtin("last_builtin")),
            ],
        );

        let cloned = root.clone();
        assert_eq!(cloned, root);
        assert_eq!(cloned.components().len(), 3);
        assert_eq!(cloned.components()[0].id().as_str(), "first_builtin");
        assert_eq!(cloned.components()[1].id().as_str(), "nested");
        assert_eq!(cloned.components()[2].id().as_str(), "last_builtin");

        let Component::User(cloned_nested) = &cloned.components()[1] else {
            panic!("expected nested user component");
        };
        assert_eq!(cloned_nested.components().len(), 2);
        assert_eq!(cloned_nested.components()[0].id().as_str(), "deep_leaf");
        assert_eq!(cloned_nested.components()[1].id().as_str(), "inner_builtin");
    }

    #[test]
    fn user_component_equality_detects_nested_differences() {
        let base = sample_user(
            "root",
            vec![Component::User(sample_user(
                "mid",
                vec![Component::BuiltIn(sample_builtin("leaf"))],
            ))],
        );
        let different_leaf = sample_user(
            "root",
            vec![Component::User(sample_user(
                "mid",
                vec![Component::BuiltIn(sample_builtin("other_leaf"))],
            ))],
        );
        let different_mid = sample_user(
            "root",
            vec![Component::User(sample_user(
                "other_mid",
                vec![Component::BuiltIn(sample_builtin("leaf"))],
            ))],
        );
        let variant_mismatch = sample_user(
            "root",
            vec![Component::User(sample_user(
                "mid",
                vec![Component::User(sample_user("leaf", Vec::new()))],
            ))],
        );
        let extra_child = sample_user(
            "root",
            vec![Component::User(sample_user(
                "mid",
                vec![
                    Component::BuiltIn(sample_builtin("leaf")),
                    Component::BuiltIn(sample_builtin("extra")),
                ],
            ))],
        );

        assert_ne!(base, different_leaf);
        assert_ne!(base, different_mid);
        assert_ne!(base, variant_mismatch);
        assert_ne!(base, extra_child);
    }

    #[test]
    fn deep_user_component_clone_eq_launder_and_drop_on_small_stack() {
        const DEPTH: usize = 1024;
        thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut root = sample_user(
                    "level_0",
                    vec![Component::BuiltIn(sample_builtin("deep_builtin"))],
                );
                for _ in 1..DEPTH {
                    root = sample_user("level", vec![Component::User(root)]);
                }

                let mut cloned = root.clone();
                assert_eq!(cloned, root);

                let store = SharedStringStore::new();
                let leaf_id = store.get("deep_builtin");
                cloned.launder(&store);
                assert_eq!(cloned, root);

                let mut current = &cloned;
                for _ in 1..DEPTH {
                    let [Component::User(child)] = current.components() else {
                        panic!("expected nested user component");
                    };
                    current = child;
                }
                let [Component::BuiltIn(leaf)] = current.components() else {
                    panic!("expected deepest built-in component");
                };
                assert!(leaf.id().as_shareable_string().ptr_eq(&leaf_id));

                assert!(format!("{root:?}").contains("components: 1"));

                drop(cloned);
                drop(root);
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
