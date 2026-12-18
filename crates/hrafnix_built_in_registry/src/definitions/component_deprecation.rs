use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_keys::ConstBuiltinComponentKey;

/// Identifies what is planned for removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeprecationScope {
    /// The component as a whole, regardless of its registry version.
    Component,
    /// Only the exact component version carrying this notice.
    Version,
}

/// Advisory deprecation metadata local to the definition that declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentDeprecation {
    /// Whether the notice concerns the component or just this version.
    scope: DeprecationScope,
    /// Explanation for the deprecation.
    reason: &'static str,
    /// First Hrafnix release planned to omit support.
    removal_version: MinimumVersion,
    /// Guidance for migrating away from the deprecated component or version.
    suggested_action: &'static str,
    /// Exact replacement component and version, if one is recommended.
    suggested_component: Option<ConstBuiltinComponentKey>,
}

impl ComponentDeprecation {
    /// Creates a deprecation notice with an optional replacement component and version.
    ///
    /// # Panics
    ///
    /// Panics if the reason or suggested action is empty.
    #[must_use]
    pub const fn new(
        scope: DeprecationScope,
        reason: &'static str,
        removal_version: MinimumVersion,
        suggested_action: &'static str,
        suggested_component: Option<ConstBuiltinComponentKey>,
    ) -> Self {
        assert!(!reason.is_empty(), "deprecation needs a reason");
        assert!(
            !suggested_action.is_empty(),
            "deprecation needs a suggested action"
        );
        Self {
            scope,
            reason,
            removal_version,
            suggested_action,
            suggested_component,
        }
    }

    /// Returns what is deprecated.
    #[must_use]
    pub const fn scope(&self) -> DeprecationScope {
        self.scope
    }

    /// Returns why support is being removed.
    #[must_use]
    pub const fn reason(&self) -> &'static str {
        self.reason
    }

    /// Returns the planned Hrafnix removal release, not a component registry version.
    #[must_use]
    pub const fn removal_version(&self) -> MinimumVersion {
        self.removal_version
    }

    /// Returns the recommended migration action.
    #[must_use]
    pub const fn suggested_action(&self) -> &'static str {
        self.suggested_action
    }

    /// Returns the exact suggested replacement, if any.
    #[must_use]
    pub const fn suggested_component(&self) -> Option<ConstBuiltinComponentKey> {
        self.suggested_component
    }
}
