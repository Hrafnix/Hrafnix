use crate::diagnostics::builtin_unregistered_error;
use crate::model_tree_flattened::{
    Component as FlatComponent, Endpoint as FlatEndpoint, Model as FlatModel, Node as FlatNode,
};
use hrafnix_built_in_registry::registry;
use hrafnix_domain::port::PortType;
use hrafnix_keys::{ComponentPath, PortKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_simulation_types::{
    ComponentPortBindings, MultiPortBinding, NodeKind, SimulationComponent, SimulationEndpoint,
    SimulationModel, SimulationNode,
};
use std::collections::{BTreeMap, BTreeSet};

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
#[cfg_attr(feature = "hotpath", hotpath::measure)]
pub(crate) fn build_simulation_model(
    model: &FlatModel,
) -> Result<SimulationModel, MessageCollector> {
    build_simulation_model_from_lookup(model, |component, ports| {
        registry::create_component(
            component.key(),
            component.parameters(),
            component.variables(),
            ports,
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
    F: FnMut(
        &FlatComponent,
        &ComponentPortBindings,
    ) -> Result<SimulationComponent, MessageCollector>,
{
    build_simulation_model_from_lookup(model, |component, ports| {
        Some(create_component(component, ports))
    })
}

/// Shared conversion implementation supporting both registry lookup (`Option<Result<..>>`)
/// and direct custom factories.
fn build_simulation_model_from_lookup<F>(
    model: &FlatModel,
    mut lookup_and_create: F,
) -> Result<SimulationModel, MessageCollector>
where
    F: FnMut(
        &FlatComponent,
        &ComponentPortBindings,
    ) -> Option<Result<SimulationComponent, MessageCollector>>,
{
    let mut diagnostics = MessageCollector::new();
    let nodes = build_simulation_nodes(model, &mut diagnostics);
    let mut bindings_by_component = ComponentPortBindings::from_nodes(&nodes);
    for (path, component) in model.components() {
        let entry = bindings_by_component.entry(path.clone()).or_default();
        for port in component.ports() {
            if port.port_type().is_multi_port()
                && !entry
                    .multi_ports()
                    .iter()
                    .any(|binding| binding.key() == port.id())
            {
                entry.push_multi_port(MultiPortBinding::new(
                    port.id().clone(),
                    Vec::new(),
                    port.port_type(),
                ));
            }
        }
    }
    let empty_bindings = ComponentPortBindings::new();

    let mut components = BTreeMap::new();
    let mut had_error = false;

    for (path, component) in model.components() {
        let diagnostic_path = object_path(path);
        let ports = bindings_by_component.get(path).unwrap_or(&empty_bindings);
        match lookup_and_create(component, ports) {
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

    Ok(SimulationModel::new(
        model.display_name().clone(),
        model.global_settings().clone(),
        components,
        nodes,
        bindings_by_component,
    ))
}

/// Converts flattened shared nodes into typed [`SimulationNode`]s and creates private local
/// nodes for any unconnected single ports so every declared single port has backing storage.
fn build_simulation_nodes(
    model: &FlatModel,
    diagnostics: &mut MessageCollector,
) -> Vec<SimulationNode> {
    let mut nodes = Vec::with_capacity(model.nodes().len());
    let mut bound_single_ports: BTreeSet<(&ComponentPath, &PortKey)> = BTreeSet::new();

    for flat_node in model.nodes() {
        if let Some(sim_node) = convert_node(model, flat_node, diagnostics) {
            for endpoint in flat_node.endpoints() {
                bound_single_ports.insert((endpoint.component(), endpoint.port()));
            }
            nodes.push(sim_node);
        }
    }

    for (path, component) in model.components() {
        for port in component.ports() {
            if port.port_type().is_multi_port() || bound_single_ports.contains(&(path, port.id())) {
                continue;
            }
            if let Some(kind) = NodeKind::from_port_type(port.port_type()) {
                nodes.push(SimulationNode::new(
                    kind,
                    vec![SimulationEndpoint::new(
                        path.clone(),
                        port.id().clone(),
                        None,
                        port.port_type(),
                    )],
                ));
            } else {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Component,
                        "simulation_port_unknown_type",
                    )
                    .with_object_path(object_path(path))
                    .with_param("port", port.id().as_str())
                    .build(),
                );
            }
        }
    }

    nodes
}

/// Converts a flattened domain node into a typed [`SimulationNode`].
fn convert_node(
    model: &FlatModel,
    node: &FlatNode,
    diagnostics: &mut MessageCollector,
) -> Option<SimulationNode> {
    let mut endpoints = Vec::with_capacity(node.endpoints().len());
    let mut resolved_kind: Option<NodeKind> = None;

    for endpoint in node.endpoints() {
        let Some(port_type) = lookup_port_type(model, endpoint) else {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_node_endpoint_missing",
                )
                .with_object_path(object_path(endpoint.component()))
                .with_param("port", endpoint.port().as_str())
                .build(),
            );
            continue;
        };

        let Some(kind) = NodeKind::from_port_type(port_type) else {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "simulation_port_unknown_type",
                )
                .with_object_path(object_path(endpoint.component()))
                .with_param("port", endpoint.port().as_str())
                .build(),
            );
            continue;
        };

        if let Some(existing) = resolved_kind {
            if existing != kind {
                diagnostics.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::Component,
                        "simulation_node_kind_mismatch",
                    )
                    .with_object_path(object_path(endpoint.component()))
                    .with_param("expected", existing.as_str())
                    .with_param("actual", kind.as_str())
                    .build(),
                );
                continue;
            }
        } else {
            resolved_kind = Some(kind);
        }

        endpoints.push(SimulationEndpoint::new(
            endpoint.component().clone(),
            endpoint.port().clone(),
            endpoint.subport(),
            port_type,
        ));
    }

    resolved_kind.map(|kind| SimulationNode::new(kind, endpoints))
}

/// Resolves the [`PortType`] of `endpoint` from its owning component in `model`.
fn lookup_port_type(model: &FlatModel, endpoint: &FlatEndpoint) -> Option<PortType> {
    model
        .components()
        .get(endpoint.component())?
        .ports()
        .iter()
        .find(|port| port.id() == endpoint.port())
        .map(crate::model_tree::Port::port_type)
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
        ComponentPortBindings, NodeKind, PortData, SignalComponent, SimulationComponentKind,
        SimulationContext,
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
            _ports: &mut PortData<'_>,
        ) -> Result<(), MessageCollector> {
            Ok(())
        }

        fn simulate_one_timestep(
            &mut self,
            _context: &SimulationContext,
            _ports: &mut PortData<'_>,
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

        let mut sim_model = build_simulation_model_with(&flat, |_component, _ports| {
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
        assert_eq!(
            sim_model.nodes()[0].kind(),
            NodeKind::Signal(SignalKind::Scalar)
        );
        assert!(sim_model.nodes()[0].is_shared());
        let endpoints = sim_model.nodes()[0].endpoints();
        assert_eq!(endpoints.len(), 2);
        assert_eq!(endpoints[0].component(), &src_path);
        assert_eq!(endpoints[0].port().as_str(), "out");
        assert_eq!(endpoints[0].subport(), Some(0));
        assert_eq!(
            endpoints[0].port_type(),
            PortType::Output(SignalKind::Scalar)
        );
        assert_eq!(endpoints[1].component(), &dst_path);
        assert_eq!(endpoints[1].port().as_str(), "in");
        assert_eq!(endpoints[1].subport(), None);
        assert_eq!(
            endpoints[1].port_type(),
            PortType::Input(SignalKind::Scalar)
        );

        let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
        let bindings = ComponentPortBindings::from_model(&sim_model);
        let mut runtime_nodes: Vec<_> = sim_model
            .nodes()
            .iter()
            .map(|node| node.kind().default_data())
            .collect();
        let mut ports = PortData::new(bindings.get(&src_path).unwrap(), &mut runtime_nodes);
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
    fn build_simulation_model_creates_local_nodes_for_unconnected_single_ports() {
        let engine = ExpressionEngine::new();
        let comp_path = ComponentPath::new(ComponentKey::new("gain".into()).unwrap());

        let mut components = BTreeMap::new();
        let param_frozen =
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish());
        let var_frozen = VariableObjectFrozen::new(VariableObjectDefinition::builder().finish());
        let (parameters, _) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&param_frozen));
        let (variables, _) =
            engine.evaluate_variables(&parameters, &VariableObjectInputData::new(&var_frozen));

        components.insert(
            comp_path.clone(),
            FlatComponent::new(
                comp_path.clone(),
                BuiltinComponentKey::new(
                    PluginKey::new("signal".into()).unwrap(),
                    ComponentKey::new("gain".into()).unwrap(),
                    1,
                ),
                vec![
                    Port::new(
                        PortKey::new("output".into()).unwrap(),
                        PortType::Output(SignalKind::Scalar),
                        false,
                    ),
                    Port::new(
                        PortKey::new("inputs".into()).unwrap(),
                        PortType::InputMulti(SignalKind::Scalar),
                        false,
                    ),
                ],
                parameters,
                variables,
            ),
        );

        let flat = FlatModel::new(
            "Unconnected".into(),
            engine.globals().clone(),
            components,
            Vec::new(),
        );
        let sim_model = build_simulation_model_with(&flat, |_component, ports| {
            // Factory can resolve both single and unconnected multiport handles ahead of time.
            let _out = ports.port("output")?;
            let _inputs = ports.multi_port("inputs")?;
            Ok(SimulationComponent::from_signal(CountingSignal {
                steps: Arc::new(Mutex::new(0)),
            }))
        })
        .unwrap();

        assert_eq!(sim_model.nodes().len(), 1);
        assert!(!sim_model.nodes()[0].is_shared());
        assert_eq!(
            sim_model.nodes()[0].kind(),
            NodeKind::Signal(SignalKind::Scalar)
        );
        assert_eq!(
            sim_model.nodes()[0].endpoints()[0].port().as_str(),
            "output"
        );

        let bindings = ComponentPortBindings::from_model(&sim_model);
        let comp_bindings = bindings.get(&comp_path).unwrap();
        assert_eq!(comp_bindings.single_ports().len(), 1);
        assert!(!comp_bindings.single_ports()[0].is_connected());
        assert_eq!(comp_bindings.multi_ports().len(), 1);
        assert_eq!(comp_bindings.multi_ports()[0].key().as_str(), "inputs");
        assert_eq!(comp_bindings.multi_ports()[0].node_ids(), []);
        let inputs_handle = comp_bindings.multi_port("inputs").unwrap();
        let port_data = PortData::new(comp_bindings, &mut []);
        assert_eq!(port_data.multi_port_len(inputs_handle).unwrap(), 0);
    }

    #[test]
    fn build_simulation_model_reports_unregistered_and_factory_errors_with_object_paths() {
        let (flat, _, _) = sample_flat_model(("hydraulic", "accumulator"), ("signal", "missing"));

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
                    "built_in_registry_parameter_missing",
                    Some("subsystem/source/p_volume".to_string()),
                ),
            ]
        );
    }

    #[test]
    fn build_simulation_model_with_prefixes_nested_factory_error_paths() {
        let (flat, _, _) = sample_flat_model(("signal", "gain"), ("signal", "sink"));

        let errors = build_simulation_model_with(&flat, |component, _ports| {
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
