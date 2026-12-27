use super::{Component, Connection, InterfaceComponent, Port};
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_domain::source::ComponentSource;
use hrafnix_keys::ComponentKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt;

/// A resolved immutable user-component node within a model tree.
///
/// [`Clone`], [`PartialEq`], [`Drop`], [`fmt::Debug`], and [`Self::launder`] are iterative or
/// shallow so arbitrarily deep trees do not overflow the stack.
pub struct UserComponent {
    /// Identifier within the containing document.
    id: ComponentKey,
    /// Name shown in diagnostics.
    display_name: ShareableString,
    /// Definition provenance.
    source: ComponentSource,
    /// Exposed functional ports.
    ports: Vec<Port>,
    /// Ordered nested resolved components.
    components: Vec<Component>,
    /// Exposed-port internal connection points.
    interface_components: Vec<InterfaceComponent>,
    /// Internal connections.
    connections: Vec<Connection>,
    /// Parameter definitions and frozen expressions.
    parameters: ParameterObjectFrozen,
    /// Variable definitions.
    variable_definition: VariableObjectDefinition,
    /// Declarative boolean constraints.
    constraint_definition: ConstraintObjectDefinition,
}

impl UserComponent {
    /// Creates an immutable resolved user-component node.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        id: ComponentKey,
        display_name: ShareableString,
        source: ComponentSource,
        ports: Vec<Port>,
        components: Vec<Component>,
        interface_components: Vec<InterfaceComponent>,
        connections: Vec<Connection>,
        parameters: ParameterObjectFrozen,
        variable_definition: VariableObjectDefinition,
        constraint_definition: ConstraintObjectDefinition,
    ) -> Self {
        Self {
            id,
            display_name,
            source,
            ports,
            components,
            interface_components,
            connections,
            parameters,
            variable_definition,
            constraint_definition,
        }
    }

    /// Creates an empty user-component node with empty definitions.
    #[must_use]
    pub fn empty(id: ComponentKey, display_name: ShareableString, source: ComponentSource) -> Self {
        Self::new(
            id,
            display_name,
            source,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            ParameterObjectFrozen::new(ParameterObjectDefinition::builder().finish()),
            VariableObjectDefinition::builder().finish(),
            ConstraintObjectDefinition::builder().finish(),
        )
    }

    /// Returns the component identifier within its parent document.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        &self.id
    }

    /// Returns the name shown in diagnostics.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        &self.display_name
    }

    /// Returns definition provenance.
    #[must_use]
    pub const fn source(&self) -> &ComponentSource {
        &self.source
    }

    /// Returns exposed functional ports.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// Returns ordered nested resolved components.
    #[must_use]
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// Returns internal exposed-port connection points.
    #[must_use]
    pub fn interface_components(&self) -> &[InterfaceComponent] {
        &self.interface_components
    }

    /// Returns ordered internal connections.
    #[must_use]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// Returns frozen parameter definitions and expressions.
    #[must_use]
    pub const fn parameters(&self) -> &ParameterObjectFrozen {
        &self.parameters
    }

    /// Returns parameter definitions.
    #[must_use]
    pub const fn parameter_definition(&self) -> &ParameterObjectDefinition {
        self.parameters.definition()
    }

    /// Returns variable definitions.
    #[must_use]
    pub const fn variable_definition(&self) -> &VariableObjectDefinition {
        &self.variable_definition
    }

    /// Returns declarative constraint definitions.
    #[must_use]
    pub const fn constraint_definition(&self) -> &ConstraintObjectDefinition {
        &self.constraint_definition
    }

    /// Interns nested values without changing the component's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        let mut stack = vec![self];
        while let Some(user) = stack.pop() {
            user.launder_without_components(store);
            for component in &mut user.components {
                match component {
                    Component::BuiltIn(builtin) => builtin.launder(store),
                    Component::User(child) => stack.push(child),
                }
            }
        }
    }

    /// Interns this node's own fields without recursing into nested components.
    fn launder_without_components(&mut self, store: &SharedStringStore) {
        self.id.launder(store);
        self.display_name = store.launder(&self.display_name);
        self.source.launder(store);
        self.parameters.launder(store);
        self.variable_definition.launder(store);
        self.constraint_definition.launder(store);
        for port in &mut self.ports {
            port.launder(store);
        }
        for interface in &mut self.interface_components {
            interface.launder(store);
        }
        for connection in &mut self.connections {
            connection.launder(store);
        }
    }

    /// Clones this node's own fields with an empty child list sized for `self.components`.
    fn clone_without_components(&self) -> Self {
        Self {
            id: self.id.clone(),
            display_name: self.display_name.clone(),
            source: self.source.clone(),
            ports: self.ports.clone(),
            components: Vec::with_capacity(self.components.len()),
            interface_components: self.interface_components.clone(),
            connections: self.connections.clone(),
            parameters: self.parameters.clone(),
            variable_definition: self.variable_definition.clone(),
            constraint_definition: self.constraint_definition.clone(),
        }
    }

    /// Compares this node's own fields without recursing into nested components.
    fn eq_without_components(&self, other: &Self) -> bool {
        self.id == other.id
            && self.display_name == other.display_name
            && self.source == other.source
            && self.ports == other.ports
            && self.interface_components == other.interface_components
            && self.connections == other.connections
            && self.parameters == other.parameters
            && self.variable_definition == other.variable_definition
            && self.constraint_definition == other.constraint_definition
    }
}

impl Clone for UserComponent {
    fn clone(&self) -> Self {
        let mut root = self.clone_without_components();
        let mut stack: Vec<(Self, std::slice::Iter<'_, Component>)> = Vec::new();
        let mut current_children = self.components.iter();

        loop {
            if let Some(child) = current_children.next() {
                match child {
                    Component::BuiltIn(component) => {
                        if let Some((parent, _)) = stack.last_mut() {
                            parent
                                .components
                                .push(Component::BuiltIn(component.clone()));
                        } else {
                            root.components.push(Component::BuiltIn(component.clone()));
                        }
                    }
                    Component::User(component) => {
                        stack.push((
                            component.clone_without_components(),
                            std::mem::replace(&mut current_children, component.components.iter()),
                        ));
                    }
                }
            } else if let Some((finished, parent_children)) = stack.pop() {
                current_children = parent_children;
                if let Some((parent, _)) = stack.last_mut() {
                    parent.components.push(Component::User(finished));
                } else {
                    root.components.push(Component::User(finished));
                }
            } else {
                return root;
            }
        }
    }
}

impl PartialEq for UserComponent {
    fn eq(&self, other: &Self) -> bool {
        let mut stack = vec![(self, other)];
        while let Some((left, right)) = stack.pop() {
            if !left.eq_without_components(right) || left.components.len() != right.components.len()
            {
                return false;
            }
            for (left_child, right_child) in left.components.iter().zip(&right.components) {
                match (left_child, right_child) {
                    (Component::BuiltIn(a), Component::BuiltIn(b)) => {
                        if a != b {
                            return false;
                        }
                    }
                    (Component::User(a), Component::User(b)) => {
                        stack.push((a, b));
                    }
                    _ => return false,
                }
            }
        }
        true
    }
}

impl Drop for UserComponent {
    fn drop(&mut self) {
        let mut stack = std::mem::take(&mut self.components);
        while let Some(component) = stack.pop() {
            if let Component::User(mut user) = component {
                stack.append(&mut user.components);
            }
        }
    }
}

/// Shallow [`fmt::Debug`] view of a nested child: built-ins in full, user components summarized.
struct ChildSummary<'a>(&'a Component);

impl fmt::Debug for ChildSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Component::BuiltIn(component) => f.debug_tuple("BuiltIn").field(component).finish(),
            Component::User(component) => f
                .debug_struct("User")
                .field("id", &component.id)
                .field("source", &component.source)
                .field("components", &component.components.len())
                .finish_non_exhaustive(),
        }
    }
}

/// Shallow [`fmt::Debug`] view of a nested child list without allocating.
struct ChildSummaries<'a>(&'a [Component]);

impl fmt::Debug for ChildSummaries<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.0.iter().map(ChildSummary))
            .finish()
    }
}

impl fmt::Debug for UserComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserComponent")
            .field("id", &self.id)
            .field("display_name", &self.display_name)
            .field("source", &self.source)
            .field("ports", &self.ports)
            .field("components", &ChildSummaries(&self.components))
            .field("interface_components", &self.interface_components)
            .field("connections", &self.connections)
            .field("parameters", &self.parameters)
            .field("variable_definition", &self.variable_definition)
            .field("constraint_definition", &self.constraint_definition)
            .finish()
    }
}
