use super::{BuiltInComponent, Port, UserComponent};
use hrafnix_keys::ComponentKey;
#[cfg(test)]
use hrafnix_shareable_string::SharedStringStore;

/// A resolved component node in a model tree, either built-in or user-defined.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Component {
    /// A resolved built-in component leaf node.
    BuiltIn(BuiltInComponent),
    /// A resolved user-defined component branch node.
    User(UserComponent),
}

impl Component {
    /// Returns the component identifier within its parent document.
    #[must_use]
    pub(crate) const fn id(&self) -> &ComponentKey {
        match self {
            Self::BuiltIn(component) => component.id(),
            Self::User(component) => component.id(),
        }
    }

    /// Returns ordered functional ports.
    #[must_use]
    pub(crate) fn ports(&self) -> &[Port] {
        match self {
            Self::BuiltIn(component) => component.ports(),
            Self::User(component) => component.ports(),
        }
    }

    /// Interns nested values without changing the component's contents.
    #[cfg(test)]
    pub(crate) fn launder(&mut self, store: &SharedStringStore) {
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
