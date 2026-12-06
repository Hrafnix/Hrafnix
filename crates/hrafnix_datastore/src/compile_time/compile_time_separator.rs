use crate::definition::SeparatorDefinition;

/// Compile-time representation of a separator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeparatorCompileTime {
    /// Human-readable description for this compile-time value.
    description: &'static str,
}

impl SeparatorCompileTime {
    /// Hidden backing constructor for `const_separator!(description)`.
    ///
    /// This is an implementation detail; call `const_separator!` instead.
    /// `description` names the layout-only visual divider.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(description: &'static str) -> Self {
        Self { description }
    }

    /// Returns the description.
    #[must_use]
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Converts this compile-time separator into a runtime definition.
    #[must_use]
    pub fn into_definition(self) -> SeparatorDefinition {
        SeparatorDefinition::new(self.description)
    }
}

/// Creates a layout-only [`SeparatorCompileTime`] divider with no stored value.
///
/// See the [`compile_time`](crate::compile_time) module for shared argument rules.
///
/// # Syntax
/// ```text
/// const_separator!(description)
/// ```
///
/// # Examples
/// ```rust
/// use hrafnix_datastore::compile_time::SeparatorCompileTime;
/// use hrafnix_datastore::prelude::*;
///
/// const DIVIDER: SeparatorCompileTime = const_separator!("General settings");
/// assert_eq!(DIVIDER.description(), "General settings");
///
/// let _definition = DIVIDER.into_definition();
/// ```
#[macro_export]
macro_rules! const_separator {
    ($description:expr) => {
        const { $crate::compile_time::SeparatorCompileTime::__new($description) }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn hidden_constructor_runs_at_runtime() {
        let separator = SeparatorCompileTime::__new(std::hint::black_box("Advanced"));

        assert_eq!(separator.description(), "Advanced");
    }
}
