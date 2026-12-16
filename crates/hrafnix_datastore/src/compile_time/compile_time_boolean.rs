use crate::definition::BooleanDefinition;

/// Compile-time representation of a boolean parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BooleanCompileTime {
    /// Human-readable description of this boolean parameter.
    description: &'static str,
    /// Label displayed when the value is `true`.
    true_description: &'static str,
    /// Label displayed when the value is `false`.
    false_description: &'static str,
    /// Default value for this boolean parameter.
    default_value: &'static str,
}

impl BooleanCompileTime {
    /// Hidden backing constructor for `const_boolean!(description)`.
    ///
    /// This is an implementation detail; call `const_boolean!` instead.
    /// `description` names the parameter and this arm creates a boolean with no
    /// default value.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(description: &'static str) -> Self {
        Self {
            description,
            true_description: "True",
            false_description: "False",
            default_value: "",
        }
    }

    /// Hidden backing constructor for `const_boolean!(description, default = default_value)`.
    ///
    /// This is an implementation detail; call `const_boolean!` instead.
    /// `description` names the parameter and `default_value` selects the initial
    /// `true`/`false` state.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_default(description: &'static str, default_value: bool) -> Self {
        Self {
            description,
            true_description: "True",
            false_description: "False",
            default_value: if default_value { "true" } else { "false" },
        }
    }

    /// Hidden backing constructor for `const_boolean!(description, true_description = ..., false_description = ...)`.
    ///
    /// This is an implementation detail; call `const_boolean!` instead.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_descriptions(
        description: &'static str,
        true_description: &'static str,
        false_description: &'static str,
    ) -> Self {
        Self {
            description,
            true_description,
            false_description,
            default_value: "",
        }
    }

    /// Hidden backing constructor for `const_boolean!(description, true_description = ..., false_description = ..., default = ...)`.
    ///
    /// This is an implementation detail; call `const_boolean!` instead.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_descriptions_and_default(
        description: &'static str,
        true_description: &'static str,
        false_description: &'static str,
        default_value: bool,
    ) -> Self {
        Self {
            description,
            true_description,
            false_description,
            default_value: if default_value { "true" } else { "false" },
        }
    }

    /// Returns the IDs of the choices.
    #[must_use]
    pub const fn ids() -> [&'static str; 2] {
        ["true", "false"]
    }

    /// Returns the label displayed when the value is `true`.
    #[must_use]
    pub const fn true_description(&self) -> &'static str {
        self.true_description
    }

    /// Returns the label displayed when the value is `false`.
    #[must_use]
    pub const fn false_description(&self) -> &'static str {
        self.false_description
    }

    /// Returns the descriptions of the choices.
    #[must_use]
    pub const fn descriptions(&self) -> [&'static str; 2] {
        [self.true_description, self.false_description]
    }

    /// Returns the description of the parameter.
    #[must_use]
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Returns the default value of the parameter.
    #[must_use]
    pub const fn default_value(&self) -> &'static str {
        self.default_value
    }

    /// Converts this compile-time boolean into a runtime definition.
    #[must_use]
    pub fn into_definition(self) -> BooleanDefinition {
        BooleanDefinition::new_with_descriptions_and_default(
            self.description,
            self.true_description,
            self.false_description,
            self.default_value,
        )
    }
}

/// Creates a two-state [`BooleanCompileTime`] parameter.
///
/// Choice IDs are `"true"` and `"false"`, labeled `"True"` and `"False"` by default,
/// or custom labels when `true_description` and `false_description` are supplied.
/// The optional default is a `bool`.
///
/// See the [`compile_time`](crate::compile_time) module for shared argument rules.
///
/// # Syntax
/// ```text
/// const_boolean!(description)
/// const_boolean!(description, default = default_value)
/// const_boolean!(description, true_description = true_label, false_description = false_label)
/// const_boolean!(description, true_description = true_label, false_description = false_label, default = default_value)
/// ```
///
/// # Examples
/// ```rust
/// use hrafnix_datastore::compile_time::BooleanCompileTime;
/// use hrafnix_datastore::prelude::*;
///
/// const ENABLE_FEATURE: BooleanCompileTime =
///     const_boolean!("Enable feature", default = true);
/// assert_eq!(ENABLE_FEATURE.description(), "Enable feature");
/// assert_eq!(ENABLE_FEATURE.default_value(), "true");
///
/// let _definition = ENABLE_FEATURE.into_definition();
/// ```
#[macro_export]
macro_rules! const_boolean {
    ($description:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::BooleanCompileTime::__new($description)
        }
    };
    ($description:expr, default = $default_value:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::BooleanCompileTime::__new_with_default(
                $description,
                $default_value,
            )
        }
    };
    (
        $description:expr,
        true_description = $true_description:expr,
        false_description = $false_description:expr
    ) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::BooleanCompileTime::__new_with_descriptions(
                $description,
                $true_description,
                $false_description,
            )
        }
    };
    (
        $description:expr,
        true_description = $true_description:expr,
        false_description = $false_description:expr,
        default = $default_value:expr
    ) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::BooleanCompileTime::__new_with_descriptions_and_default(
                $description,
                $true_description,
                $false_description,
                $default_value,
            )
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::disallowed_methods)]
    fn hidden_constructors_run_at_runtime() {
        let without_default = BooleanCompileTime::__new(std::hint::black_box("Enabled"));
        let default_true =
            BooleanCompileTime::__new_with_default(std::hint::black_box("Visible"), true);
        let default_false =
            BooleanCompileTime::__new_with_default(std::hint::black_box("Hidden"), false);

        assert_eq!(without_default.description(), "Enabled");
        assert_eq!(without_default.default_value(), "");
        assert_eq!(default_true.description(), "Visible");
        assert_eq!(default_true.default_value(), "true");
        assert_eq!(default_false.default_value(), "false");
    }
}
