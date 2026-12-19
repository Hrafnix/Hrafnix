use crate::definition::{ConstraintDefinition, ConstraintObjectDefinition};

/// Compile-time representation of a declarative boolean constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintCompileTime {
    /// Boolean expression evaluated against parameters and variables.
    expression: &'static str,
    /// Translation key (built-in definitions) or author-written text (documents) reported on failure.
    message: &'static str,
}

impl ConstraintCompileTime {
    /// Hidden backing constructor for `const_constraint!(expression, message)`.
    ///
    /// This is an implementation detail; call `const_constraint!` instead.
    ///
    /// # Panics
    ///
    /// Panics if `expression` or `message` is empty or whitespace-only.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(expression: &'static str, message: &'static str) -> Self {
        assert!(
            !expression.trim_ascii().is_empty(),
            "constraint expression must not be empty"
        );
        assert!(
            !message.trim_ascii().is_empty(),
            "constraint message must not be empty"
        );
        Self {
            expression,
            message,
        }
    }

    /// Returns the boolean expression string.
    #[must_use]
    pub const fn expression(&self) -> &'static str {
        self.expression
    }

    /// Returns the translation key (built-ins) or author-written text (documents).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }

    /// Converts this compile-time constraint into a runtime definition.
    #[must_use]
    pub fn into_definition(self) -> ConstraintDefinition {
        ConstraintDefinition::new(self.expression, self.message)
    }
}

/// Compile-time representation of an ordered list of declarative constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintObjectCompileTime {
    /// Ordered constraints contained in this compile-time object.
    items: &'static [ConstraintCompileTime],
}

impl ConstraintObjectCompileTime {
    /// Hidden backing constructor for `const_constraint_object!(items)`.
    ///
    /// This is an implementation detail; call `const_constraint_object!` instead.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(items: &'static [ConstraintCompileTime]) -> Self {
        Self { items }
    }

    /// Returns an empty compile-time constraint object.
    #[must_use]
    pub const fn empty() -> Self {
        Self { items: &[] }
    }

    /// Returns the ordered constraints.
    #[must_use]
    pub const fn items(&self) -> &'static [ConstraintCompileTime] {
        self.items
    }

    /// Returns the number of constraints.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` when no constraints are declared.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns an iterator over the constraints.
    pub fn iter(&self) -> impl Iterator<Item = &ConstraintCompileTime> + '_ {
        self.items.iter()
    }

    /// Converts this compile-time constraint object into a runtime definition.
    #[must_use]
    pub fn into_definition(self) -> ConstraintObjectDefinition {
        self.items
            .iter()
            .fold(ConstraintObjectDefinition::builder(), |builder, item| {
                builder.with(item.into_definition())
            })
            .finish()
    }
}

/// Creates a [`ConstraintCompileTime`] validated at compile time.
///
/// # Syntax
/// ```text
/// const_constraint!(expression, message)
/// ```
///
/// # Examples
/// ```rust
/// use hrafnix_datastore::prelude::*;
///
/// const CHECK: ConstraintCompileTime = const_constraint!(
///     "p_lower <= p_upper",
///     "lower_exceeds_upper"
/// );
/// assert_eq!(CHECK.expression(), "p_lower <= p_upper");
/// assert_eq!(CHECK.message(), "lower_exceeds_upper");
/// ```
#[macro_export]
macro_rules! const_constraint {
    ($expression:expr, $message:expr $(,)?) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::ConstraintCompileTime::__new($expression, $message)
        }
    };
}

/// Creates a [`ConstraintObjectCompileTime`] from a slice or list of [`ConstraintCompileTime`] items.
///
/// # Syntax
/// ```text
/// const_constraint_object!(items)
/// const_constraint_object!([const_constraint!(...), ...])
/// ```
///
/// # Examples
/// ```rust
/// use hrafnix_datastore::prelude::*;
///
/// const CONSTRAINTS: ConstraintObjectCompileTime = const_constraint_object!([
///     const_constraint!("p_lower <= p_upper", "lower_exceeds_upper"),
/// ]);
/// assert_eq!(CONSTRAINTS.count(), 1);
///
/// let definition = CONSTRAINTS.into_definition();
/// assert_eq!(definition.count(), 1);
/// ```
#[macro_export]
macro_rules! const_constraint_object {
    ([$($item:expr),* $(,)?] $(,)?) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::ConstraintObjectCompileTime::__new(&[$($item),*])
        }
    };
    ($items:expr $(,)?) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::compile_time::ConstraintObjectCompileTime::__new($items)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_time_constraints_convert_to_runtime_definition() {
        const CONSTRAINTS: ConstraintObjectCompileTime = const_constraint_object!([
            const_constraint!("p_a <= p_b", "a_exceeds_b"),
            const_constraint!("abs(p_c) > 0.0", "c_must_be_nonzero"),
        ]);

        assert_eq!(CONSTRAINTS.count(), 2);
        assert!(!CONSTRAINTS.is_empty());

        let definition = CONSTRAINTS.into_definition();
        assert_eq!(definition.count(), 2);
        let items: Vec<_> = definition.iter().collect();
        assert_eq!(items[0].expression(), "p_a <= p_b");
        assert_eq!(items[0].message(), "a_exceeds_b");
        assert_eq!(items[1].expression(), "abs(p_c) > 0.0");
        assert_eq!(items[1].message(), "c_must_be_nonzero");
    }

    #[test]
    fn empty_compile_time_constraint_object_is_empty() {
        const EMPTY: ConstraintObjectCompileTime = const_constraint_object!([]);
        assert!(EMPTY.is_empty());
        assert_eq!(EMPTY.count(), 0);
        assert!(EMPTY.into_definition().is_empty());
    }

    #[test]
    #[should_panic(expected = "constraint expression must not be empty")]
    fn whitespace_only_expression_panics() {
        let _ = ConstraintCompileTime::__new("   \t\n ", "err");
    }

    #[test]
    #[should_panic(expected = "constraint message must not be empty")]
    fn whitespace_only_message_panics() {
        let _ = ConstraintCompileTime::__new("p_a <= p_b", "  \t ");
    }
}
