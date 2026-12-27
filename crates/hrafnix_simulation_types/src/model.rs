//! Executable simulation model containing constructed components and shared simulation nodes.

use crate::component::SimulationComponent;
use crate::node::SimulationNode;
use hrafnix_expression_engine::GlobalObjectComputedData;
use hrafnix_keys::ComponentPath;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::collections::BTreeMap;

/// A simulation-ready model with constructed [`SimulationComponent`] instances wired through
/// shared simulation nodes.
#[derive(Debug)]
pub struct SimulationModel {
    /// Name shown in diagnostics.
    display_name: ShareableString,
    /// Evaluated global settings.
    global_settings: GlobalObjectComputedData,
    /// Constructed simulation components keyed by their hierarchical component path.
    components: BTreeMap<ComponentPath, SimulationComponent>,
    /// Shared simulation nodes between component port attachments.
    nodes: Vec<SimulationNode>,
}

impl SimulationModel {
    /// Creates a simulation model from its metadata, constructed components, and shared nodes.
    #[must_use]
    pub const fn new(
        display_name: ShareableString,
        global_settings: GlobalObjectComputedData,
        components: BTreeMap<ComponentPath, SimulationComponent>,
        nodes: Vec<SimulationNode>,
    ) -> Self {
        Self {
            display_name,
            global_settings,
            components,
            nodes,
        }
    }

    /// Returns the name shown in diagnostics.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns the evaluated global settings.
    #[must_use]
    pub const fn global_settings(&self) -> &GlobalObjectComputedData {
        &self.global_settings
    }

    /// Returns constructed simulation components keyed by their hierarchical component path.
    #[must_use]
    pub const fn components(&self) -> &BTreeMap<ComponentPath, SimulationComponent> {
        &self.components
    }

    /// Returns mutable access to constructed simulation components keyed by their path.
    #[must_use]
    pub const fn components_mut(&mut self) -> &mut BTreeMap<ComponentPath, SimulationComponent> {
        &mut self.components
    }

    /// Returns the simulation component at `path`, if present.
    #[must_use]
    pub fn component(&self, path: &ComponentPath) -> Option<&SimulationComponent> {
        self.components.get(path)
    }

    /// Returns mutable access to the simulation component at `path`, if present.
    #[must_use]
    pub fn component_mut(&mut self, path: &ComponentPath) -> Option<&mut SimulationComponent> {
        self.components.get_mut(path)
    }

    /// Returns shared simulation nodes between component port attachments.
    #[must_use]
    pub fn nodes(&self) -> &[SimulationNode] {
        &self.nodes
    }

    /// Interns nested strings and keys without changing the model's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.display_name = store.launder(&self.display_name);
        self.global_settings.launder(store);
        self.components = std::mem::take(&mut self.components)
            .into_iter()
            .map(|(mut path, component)| {
                path.launder(store);
                (path, component)
            })
            .collect();
        for node in &mut self.nodes {
            node.launder(store);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::SimulationComponentKind;
    use crate::context::{PortData, SimulationContext};
    use crate::node::SimulationEndpoint;
    use crate::traits::SignalComponent;
    use hrafnix_expression_engine::prelude::ExpressionEngine;
    use hrafnix_keys::{ComponentKey, PortKey};
    use hrafnix_message::message_collector::MessageCollector;
    use std::sync::{Arc, Mutex};

    #[derive(Debug)]
    struct TestSignalComponent {
        steps: Arc<Mutex<u32>>,
    }

    impl SignalComponent for TestSignalComponent {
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
            *self.steps.lock().unwrap() += 1;
            Ok(())
        }
    }

    #[test]
    fn simulation_model_lookup_mutation_and_laundering_preserve_values() {
        let engine = ExpressionEngine::new();
        let src_path = ComponentPath::from_parts(
            ComponentKey::new("subsystem".into()).unwrap(),
            vec![ComponentKey::new("source".into()).unwrap()],
        );
        let dst_path = ComponentPath::new(ComponentKey::new("sink".into()).unwrap());

        let src_steps = Arc::new(Mutex::new(0));
        let dst_steps = Arc::new(Mutex::new(0));

        let mut components = BTreeMap::new();
        components.insert(
            src_path.clone(),
            SimulationComponent::from_signal(TestSignalComponent {
                steps: Arc::clone(&src_steps),
            }),
        );
        components.insert(
            dst_path.clone(),
            SimulationComponent::from_signal(TestSignalComponent {
                steps: Arc::clone(&dst_steps),
            }),
        );

        let node = SimulationNode::new(vec![
            SimulationEndpoint::new(src_path.clone(), PortKey::new("out".into()).unwrap(), None),
            SimulationEndpoint::new(dst_path.clone(), PortKey::new("in".into()).unwrap(), None),
        ]);

        let mut model = SimulationModel::new(
            "Simulation Test Model".into(),
            engine.globals().clone(),
            components,
            vec![node.clone()],
        );

        assert_eq!(model.display_name().as_str(), "Simulation Test Model");
        assert_eq!(model.global_settings(), engine.globals());
        assert_eq!(model.nodes(), &[node]);
        assert_eq!(model.components().len(), 2);
        assert_eq!(
            model.component(&src_path).unwrap().kind(),
            SimulationComponentKind::Signal
        );
        assert_eq!(
            model.component(&dst_path).unwrap().kind(),
            SimulationComponentKind::Signal
        );

        let context = SimulationContext::new(0.0, 0.001, 0.0, 1.0);
        let mut ports = PortData::new();
        assert!(
            model
                .component_mut(&src_path)
                .unwrap()
                .simulate_one_timestep(&context, &mut ports)
                .is_ok()
        );
        assert_eq!(*src_steps.lock().unwrap(), 1);
        assert_eq!(*dst_steps.lock().unwrap(), 0);

        for component in model.components_mut().values_mut() {
            assert!(
                component
                    .simulate_one_timestep(&context, &mut ports)
                    .is_ok()
            );
        }
        assert_eq!(*src_steps.lock().unwrap(), 2);
        assert_eq!(*dst_steps.lock().unwrap(), 1);

        let store = SharedStringStore::new();
        let model_name = store.get("Simulation Test Model");
        let subsystem_key = store.get("subsystem");
        let source_key = store.get("source");
        let out_port = store.get("out");

        assert!(!model.display_name().ptr_eq(&model_name));
        model.launder(&store);
        assert!(model.display_name().ptr_eq(&model_name));

        let (laundered_path, _) = model.components().get_key_value(&src_path).unwrap();
        assert!(
            laundered_path
                .root()
                .as_shareable_string()
                .ptr_eq(&subsystem_key)
        );
        assert!(
            laundered_path
                .last()
                .as_shareable_string()
                .ptr_eq(&source_key)
        );
        assert!(
            model.nodes()[0].endpoints()[0]
                .component()
                .root()
                .as_shareable_string()
                .ptr_eq(&subsystem_key)
        );
        assert!(
            model.nodes()[0].endpoints()[0]
                .port()
                .as_shareable_string()
                .ptr_eq(&out_port)
        );
    }
}
