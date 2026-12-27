use super::{Component, Node};
use hrafnix_expression_engine::GlobalObjectComputedData;
use hrafnix_keys::ComponentPath;
use hrafnix_shareable_string::ShareableString;
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;
use std::collections::BTreeMap;

/// A model flattened into evaluated built-in components wired through shared nodes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Model {
    /// Name shown in diagnostics.
    display_name: ShareableString,
    /// Evaluated global settings.
    global_settings: GlobalObjectComputedData,
    /// Built-in components keyed by their hierarchical component path.
    components: BTreeMap<ComponentPath, Component>,
    /// Shared simulation nodes between built-in port attachments.
    nodes: Vec<Node>,
}

impl Model {
    /// Creates a flattened model.
    #[must_use]
    pub(crate) const fn new(
        display_name: ShareableString,
        global_settings: GlobalObjectComputedData,
        components: BTreeMap<ComponentPath, Component>,
        nodes: Vec<Node>,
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
    pub(crate) const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns the evaluated global settings.
    #[must_use]
    pub(crate) const fn global_settings(&self) -> &GlobalObjectComputedData {
        &self.global_settings
    }

    /// Returns built-in components keyed by their hierarchical component path.
    #[must_use]
    pub(crate) const fn components(&self) -> &BTreeMap<ComponentPath, Component> {
        &self.components
    }

    /// Returns the built-in component at `path`, if present.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn component(&self, path: &ComponentPath) -> Option<&Component> {
        self.components.get(path)
    }

    /// Returns shared simulation nodes between built-in port attachments.
    #[must_use]
    pub(crate) fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Interns nested values without changing the snapshot's contents.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
        self.display_name = store.launder(&self.display_name);
        self.global_settings.launder(store);
        self.components = std::mem::take(&mut self.components)
            .into_iter()
            .map(|(mut path, mut component)| {
                path.launder(store);
                component.launder(store);
                (path, component)
            })
            .collect();
        for node in &mut self.nodes {
            node.launder(store);
        }
    }
}
