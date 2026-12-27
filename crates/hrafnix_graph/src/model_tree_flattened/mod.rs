/// Flattened built-in component nodes.
pub(crate) mod component;
/// Flattened root model snapshots.
pub(crate) mod model;
/// Shared simulation nodes and their attached endpoints.
pub(crate) mod node;

pub(crate) use component::Component;
pub(crate) use model::Model;
pub(crate) use node::{Endpoint, Node};

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::unwrap_used)]
mod tests {
    use super::{Component, Endpoint, Model, Node};
    use crate::model_tree::Port;
    use hrafnix_datastore::definition::{
        NumberDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_expression_engine::prelude::{
        ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
    };
    use hrafnix_keys::{
        BuiltinComponentKey, ComponentKey, ComponentPath, PluginKey, PortKey, parameter_key,
    };
    use hrafnix_shareable_string::SharedStringStore;
    use std::collections::BTreeMap;

    fn sample_component(path: ComponentPath, port_id: &str, port_type: PortType) -> Component {
        let engine = ExpressionEngine::new();
        let param_frozen = ParameterObjectFrozen::new(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_gain"),
                    NumberDefinition::new_with_default("Gain", "2.0"),
                )
                .finish(),
        );
        let var_frozen = VariableObjectFrozen::new(VariableObjectDefinition::builder().finish());
        let (parameters, _) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&param_frozen));
        let (variables, _) =
            engine.evaluate_variables(&parameters, &VariableObjectInputData::new(&var_frozen));

        Component::new(
            path,
            BuiltinComponentKey::new(
                PluginKey::new("signal".into()).unwrap(),
                ComponentKey::new("constant".into()).unwrap(),
                1,
            ),
            vec![Port::new(
                PortKey::new(port_id.into()).unwrap(),
                port_type,
                false,
            )],
            parameters,
            variables,
        )
    }

    #[test]
    fn flattened_model_lookup_and_laundering_preserve_values() {
        let engine = ExpressionEngine::new();
        let src_path = ComponentPath::from_parts(
            ComponentKey::new("subsystem".into()).unwrap(),
            vec![ComponentKey::new("source".into()).unwrap()],
        );
        let dst_path = ComponentPath::new(ComponentKey::new("sink".into()).unwrap());

        let mut components = BTreeMap::new();
        components.insert(
            src_path.clone(),
            sample_component(
                src_path.clone(),
                "out",
                PortType::Output(SignalKind::Scalar),
            ),
        );
        components.insert(
            dst_path.clone(),
            sample_component(dst_path.clone(), "in", PortType::Input(SignalKind::Scalar)),
        );

        let node = Node::new(vec![
            Endpoint::new(src_path.clone(), PortKey::new("out".into()).unwrap(), None),
            Endpoint::new(dst_path.clone(), PortKey::new("in".into()).unwrap(), None),
        ]);

        let original = Model::new(
            "Flattened Model".into(),
            engine.globals().clone(),
            components,
            vec![node],
        );

        assert_eq!(original.component(&src_path).unwrap().path(), &src_path);
        assert_eq!(original.component(&dst_path).unwrap().path(), &dst_path);

        let store = SharedStringStore::new();
        let model_name = store.get("Flattened Model");
        let subsystem_key = store.get("subsystem");
        let source_key = store.get("source");
        let plugin_key = store.get("signal");
        let out_port = store.get("out");
        let gain_key = store.get("p_gain");

        let mut laundered = original.clone();
        assert!(!laundered.display_name().ptr_eq(&model_name));
        laundered.launder(&store);
        assert_eq!(laundered, original);
        assert!(laundered.display_name().ptr_eq(&model_name));

        let (laundered_key, laundered_src) =
            laundered.components().get_key_value(&src_path).unwrap();
        assert!(
            laundered_key
                .root()
                .as_shareable_string()
                .ptr_eq(&subsystem_key)
        );
        assert!(
            laundered_key
                .last()
                .as_shareable_string()
                .ptr_eq(&source_key)
        );
        assert!(
            laundered_src
                .key()
                .plugin()
                .as_shareable_string()
                .ptr_eq(&plugin_key)
        );
        let (parameter_key, _) = laundered_src.parameters().iter().next().unwrap();
        assert!(parameter_key.ptr_eq(&gain_key));
        assert!(
            laundered_src.ports()[0]
                .id()
                .as_shareable_string()
                .ptr_eq(&out_port)
        );
        assert!(
            laundered.nodes()[0].endpoints()[0]
                .component()
                .root()
                .as_shareable_string()
                .ptr_eq(&subsystem_key)
        );
        assert!(
            laundered.nodes()[0].endpoints()[0]
                .port()
                .as_shareable_string()
                .ptr_eq(&out_port)
        );
    }
}
