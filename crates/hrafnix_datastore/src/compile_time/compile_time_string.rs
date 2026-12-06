use crate::definition::StringDefinition;

/// Compile-time representation of a string parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StringCompileTime {
    /// Human-readable description for this compile-time value.
    description: &'static str,
    /// Default value for this compile-time value.
    default_value: &'static str,
}

impl StringCompileTime {
    /// Hidden backing constructor for `const_string!(description)`.
    ///
    /// This is an implementation detail; call `const_string!` instead.
    /// `description` names the parameter and this arm creates a string with no
    /// default value.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(description: &'static str) -> Self {
        Self {
            description,
            default_value: "",
        }
    }

    /// Hidden backing constructor for `const_string!(description, default = default_value)`.
    ///
    /// This is an implementation detail; call `const_string!` instead.
    /// `description` names the parameter and `default_value` supplies the default
    /// text returned when the parameter is unset.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_with_default(
        description: &'static str,
        default_value: &'static str,
    ) -> Self {
        Self {
            description,
            default_value,
        }
    }

    /// Returns the description.
    #[must_use]
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Returns the default value.
    #[must_use]
    pub const fn default_value(&self) -> &'static str {
        self.default_value
    }

    /// Converts this compile-time string into a runtime definition.
    #[must_use]
    pub fn into_definition(self) -> StringDefinition {
        if self.default_value.is_empty() {
            StringDefinition::new(self.description)
        } else {
            StringDefinition::new_with_default(self.description, self.default_value)
        }
    }
}

/// Creates a free-form [`StringCompileTime`] parameter with an optional text default.
///
/// See the [`compile_time`](crate::compile_time) module for shared argument rules.
///
/// # Syntax
/// ```text
/// const_string!(description)
/// const_string!(description, default = default_value)
/// ```
///
/// # Examples
/// ```rust
/// use hrafnix_datastore::compile_time::StringCompileTime;
/// use hrafnix_datastore::prelude::*;
///
/// const NAME: StringCompileTime = const_string!("Name", default = "Untitled");
/// assert_eq!(NAME.default_value(), "Untitled");
///
/// let _definition = NAME.into_definition();
/// ```
#[macro_export]
macro_rules! const_string {
    ($description:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::StringCompileTime::__new($description)
        }
    };
    ($description:expr, default = $default_value:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::StringCompileTime::__new_with_default(
                $description,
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
        let without_default = StringCompileTime::__new(std::hint::black_box("Name"));
        let with_default = StringCompileTime::__new_with_default(
            std::hint::black_box("Title"),
            std::hint::black_box("Untitled"),
        );

        assert_eq!(without_default.description(), "Name");
        assert_eq!(without_default.default_value(), "");
        assert_eq!(with_default.description(), "Title");
        assert_eq!(with_default.default_value(), "Untitled");
    }
}
