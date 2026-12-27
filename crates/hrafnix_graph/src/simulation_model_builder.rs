use crate::diagnostics::builtin_unregistered_error;
use crate::model_tree_flattened::{
    Component as FlatComponent, Endpoint as FlatEndpoint, Model as FlatModel, Node as FlatNode,
};
use hrafnix_built_in_registry::registry;
use hrafnix_keys::ComponentPath;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_simulation_types::{
    SimulationComponent, SimulationEndpoint, SimulationModel, SimulationNode,
};
use std::collections::BTreeMap;

/// Converts a flattened model into an executable [`SimulationModel`] by instantiating
/// each component through the built-in registry.
///
/// Unregistered component keys and factory errors are collected across all components
/// and attributed to each component's hierarchical object path.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if any component key is unregistered or fails to
/// construct.
pub(crate) fn build_simulation_model(
    model: &FlatModel,
) -> Result<SimulationModel, MessageCollector> {
    build_simulation_model_from_lookup(model, |component| {
        registry::create_component(
            component.key(),
            component.parameters(),
            component.variables(),
        )
    })
}

/// Converts a flattened model into an executable [`SimulationModel`] using a custom
/// component factory closure.
///
/// All component construction errors are collected and attributed to each component's
/// hierarchical object path.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `create_component` fails for any component.
#[cfg(test)]
pub(crate) fn build_simulation_model_with<F>(
    model: &FlatModel,
    mut create_component: F,
) -> Result<SimulationModel, MessageCollector>
where
    F: FnMut(&FlatComponent) -> Result<SimulationComponent, MessageCollector>,
{
    build_simulation_model_from_lookup(model, |component| Some(create_component(component)))
}

/// Shared conversion implementation supporting both registry lookup (`Option<Result<..>>`)
/// and direct custom factories.
fn build_simulation_model_from_lookup<F>(
    model: &FlatModel,
    mut lookup_and_create: F,
) -> Result<SimulationModel, MessageCollector>
where
    F: FnMut(&FlatComponent) -> Option<Result<SimulationComponent, MessageCollector>>,
{
    let mut diagnostics = MessageCollector::new();
    let mut components = BTreeMap::new();
    let mut had_error = false;

    for (path, component) in model.components() {
        let diagnostic_path = object_path(path);
        match lookup_and_create(component) {
            Some(Ok(sim_component)) => {
                components.insert(path.clone(), sim_component);
            }
            Some(Err(errors)) => {
                had_error = true;
                diagnostics.extend_with_object_path_prefix(&diagnostic_path, errors);
            }
            None => {
                had_error = true;
                diagnostics.push(builtin_unregistered_error(
                    component.key(),
                    &diagnostic_path,
                ));
            }
        }
    }

    if had_error || !diagnostics.is_empty() {
        return Err(diagnostics);
    }

    let nodes = model.nodes().iter().map(convert_node).collect();
    Ok(SimulationModel::new(
        model.display_name().clone(),
        model.global_settings().clone(),
        components,
        nodes,
    ))
}

/// Converts a flattened domain node into a [`SimulationNode`].
fn convert_node(node: &FlatNode) -> SimulationNode {
    SimulationNode::new(node.endpoints().iter().map(convert_endpoint).collect())
}

/// Converts a flattened domain endpoint into a [`SimulationEndpoint`].
fn convert_endpoint(endpoint: &FlatEndpoint) -> SimulationEndpoint {
    SimulationEndpoint::new(
        endpoint.component().clone(),
        endpoint.port().clone(),
        endpoint.subport(),
    )
}

/// Builds a diagnostic object path from a component path.
fn object_path(path: &ComponentPath) -> Path {
    path.segments().iter().fold(
        Path::new(path.root().as_shareable_string().clone()),
        |acc, segment| acc.with_segment(segment.as_shareable_string().clone()),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::model_tree::Port;
    use hrafnix_datastore::definition::{
        NumberDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_expression_engine::prelude::{
        ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
    };
    use hrafnix_keys::{BuiltinComponentKey, ComponentKey, PluginKey, PortKey, parameter_key};
    use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
    use hrafnix_simulation_types::{
        PortData, SignalComponent, SimulationComponentKind, SimulationContext,
    };
    use std::sync::{Arc, Mutex};

    #[derive(Debug)]
    struct CountingSignal {
        steps: Arc<Mutex<u32>>,
    }

    impl SignalComponent for CountingSignal {
        fn initialize(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData,
        ) -> Result<(), MessageCollector> {
            let mut steps = self.steps.lock().unwrap();
            *steps = steps.saturating_add(1);
            Ok(())
        }
    }

    fn sample_component(
        path: ComponentPath,
        plugin: &str,
        name: &str,
        port_id: &str,
        port_type: PortType,
    ) -> FlatComponent {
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

        FlatComponent::new(
            path,
            BuiltinComponentKey::new(
                PluginKey::new(plugin.into()).unwrap(),
                ComponentKey::new(name.into()).unwrap(),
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

    fn sample_flat_model(
        first_component: (&str, &str),
        second_component: (&str, &str),
    ) -> (FlatModel, ComponentPath, ComponentPath) {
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
                first_component.0,
                first_component.1,
                "out",
                PortType::Output(SignalKind::Scalar),
            ),
        );
        components.insert(
            dst_path.clone(),
            sample_component(
                dst_path.clone(),
                second_component.0,
                second_component.1,
                "in",
                PortType::Input(SignalKind::Scalar),
            ),
        );

        let node = FlatNode::new(vec![
            FlatEndpoint::new(
                src_path.clone(),
                PortKey::new("out".into()).unwrap(),
                Some(0),
            ),
            FlatEndpoint::new(dst_path.clone(), PortKey::new("in".into()).unwrap(), None),
        ]);

        let model = FlatModel::new(
            "Converted Model".into(),
            engine.globals().clone(),
            components,
            vec![node],
        );
        (model, src_path, dst_path)
    }

    #[test]
    fn build_simulation_model_with_converts_components_and_nodes() {
        let (flat, src_path, dst_path) = sample_flat_model(("signal", "gain"), ("signal", "sink"));
        let steps = Arc::new(Mutex::new(0));

        let mut sim_model = build_simulation_model_with(&flat, |_component| {
            Ok(SimulationComponent::from_signal(CountingSignal {
                steps: Arc::clone(&steps),
            }))
        })
        .unwrap();

        assert_eq!(sim_model.display_name(), flat.display_name());
        assert_eq!(sim_model.global_settings(), flat.global_settings());
        assert_eq!(sim_model.components().len(), 2);
        assert_eq!(
            sim_model.component(&src_path).unwrap().kind(),
            SimulationComponentKind::Signal
        );
        assert_eq!(
            sim_model.component(&dst_path).unwrap().kind(),
            SimulationComponentKind::Signal
        );

        assert_eq!(sim_model.nodes().len(), 1);
        let endpoints = sim_model.nodes()[0].endpoints();
        assert_eq!(endpoints.len(), 2);
        assert_eq!(endpoints[0].component(), &src_path);
        assert_eq!(endpoints[0].port().as_str(), "out");
        assert_eq!(endpoints[0].subport(), Some(0));
        assert_eq!(endpoints[1].component(), &dst_path);
        assert_eq!(endpoints[1].port().as_str(), "in");
        assert_eq!(endpoints[1].subport(), None);

        let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
        let mut ports = PortData::new();
        assert!(
            sim_model
                .component_mut(&src_path)
                .unwrap()
                .simulate_one_timestep(&context, &mut ports)
                .is_ok()
        );
        assert_eq!(*steps.lock().unwrap(), 1);
    }

    #[test]
    fn build_simulation_model_reports_unregistered_and_unimplemented_with_object_paths() {
        let (flat, _, _) = sample_flat_model(("signal", "gain"), ("signal", "missing"));

        let errors = build_simulation_model(&flat).unwrap_err();
        assert_eq!(errors.len(), 2);

        let entries: Vec<(&str, Option<String>)> = errors
            .iter()
            .map(|message| {
                (
                    message.translate_data().message_key().as_str(),
                    message.object_path().map(ToString::to_string),
                )
            })
            .collect();

        assert_eq!(
            entries,
            vec![
                (
                    "design_instance_builtin_source_missing",
                    Some("sink".to_string()),
                ),
                (
                    "built_in_registry_simulation_not_implemented",
                    Some("subsystem/source".to_string()),
                ),
            ]
        );
    }

    #[test]
    fn build_simulation_model_with_prefixes_nested_factory_error_paths() {
        let (flat, _, _) = sample_flat_model(("signal", "gain"), ("signal", "sink"));

        let errors = build_simulation_model_with(&flat, |component| {
            if component.key().component_key().as_str() == "gain" {
                let mut collector = MessageCollector::new();
                collector.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Component,
                        "factory_param_invalid",
                    )
                    .with_object_path(Path::new("p_gain"))
                    .build(),
                );
                Err(collector)
            } else {
                Ok(SimulationComponent::from_signal(CountingSignal {
                    steps: Arc::new(Mutex::new(0)),
                }))
            }
        })
        .unwrap_err();

        assert_eq!(errors.len(), 1);
        let message = errors.first().unwrap();
        assert_eq!(
            message.translate_data().message_key().as_str(),
            "factory_param_invalid"
        );
        assert_eq!(
            message.object_path().map(ToString::to_string).as_deref(),
            Some("subsystem/source/p_gain")
        );
    }
}
