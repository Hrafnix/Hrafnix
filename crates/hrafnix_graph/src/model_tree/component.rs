use super::{BuiltInComponent, Port, UserComponent};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_keys::ComponentKey;
use hrafnix_shareable_string::{ShareableString, SharedStringStore};

/// A resolved component node in a model tree, either built-in or user-defined.
#[derive(Debug, Clone, PartialEq)]
pub enum Component {
    /// A resolved built-in component leaf node.
    BuiltIn(BuiltInComponent),
    /// A resolved user-defined component branch node.
    User(UserComponent),
}

impl Component {
    /// Returns the component identifier within its parent document.
    #[must_use]
    pub const fn id(&self) -> &ComponentKey {
        match self {
            Self::BuiltIn(component) => component.id(),
            Self::User(component) => component.id(),
        }
    }

    /// Returns the name shown in diagnostics.
    #[must_use]
    pub const fn display_name(&self) -> &ShareableString {
        match self {
            Self::BuiltIn(component) => component.display_name(),
            Self::User(component) => component.display_name(),
        }
    }

    /// Returns ordered functional ports.
    #[must_use]
    pub fn ports(&self) -> &[Port] {
        match self {
            Self::BuiltIn(component) => component.ports(),
            Self::User(component) => component.ports(),
        }
    }

    /// Returns frozen parameter definitions and expressions.
    #[must_use]
    pub const fn parameters(&self) -> &ParameterObjectFrozen {
        match self {
            Self::BuiltIn(component) => component.parameters(),
            Self::User(component) => component.parameters(),
        }
    }

    /// Interns nested values without changing the component's contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        match self {
            Self::BuiltIn(component) => component.launder(store),
            Self::User(component) => component.launder(store),
        }
    }
}

impl From<BuiltInComponent> for Component {
    fn from(component: BuiltInComponent) -> Self {
        Self::BuiltIn(component)
    }
}

impl From<UserComponent> for Component {
    fn from(component: UserComponent) -> Self {
        Self::User(component)
    }
}
