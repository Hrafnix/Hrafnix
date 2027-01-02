use super::component_deprecation::ComponentDeprecation;
use super::icon_definition::IconDefinition;
use super::port_definition::PortDefinition;
use crate::registry;
use hrafnix_datastore::compile_time::{
    ConstraintObjectCompileTime, ParameterObjectCompileTime, VariableObjectCompileTime,
};
use hrafnix_datastore::definition::ConstraintObjectDefinition;
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_domain::Icon;
use hrafnix_domain::constant::{
    ComponentInstance, GuiMetadata, Metadata, Port, Position, Rotation,
};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::source::ComponentSource;
use hrafnix_expression_engine::prelude::{
    ConstraintMessages, ExpressionEngine, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_keys::{ComponentKey, ConstBuiltinComponentKey, ConstPaletteCategoryKey};
use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_simulation_types::{ComponentPortBindings, SimulationComponent, ensure_finite};
use std::borrow::Cow;

/// Function that validates relationships between evaluated parameters and variables.
pub type ConstraintCheckFn =
    fn(&ParameterObjectComputedData, &VariableObjectComputedData) -> Result<(), MessageCollector>;

/// Function that constructs a [`SimulationComponent`] from evaluated parameters, variables,
/// and its pre-resolved [`ComponentPortBindings`].
pub type CreateComponentFn = fn(
    &ParameterObjectComputedData,
    &VariableObjectComputedData,
    &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector>;

/// Extracts an evaluated numeric parameter from `parameters`.
///
/// The expression engine already converts `NumberWithUnits` inputs into the `preferred_units`
/// declared on the component's definition, so factories read the evaluated `f64` directly.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `key` is missing, has a non-numeric type, or is not finite.
pub(crate) fn extract_number(
    parameters: &ParameterObjectComputedData,
    key: &str,
) -> Result<f64, MessageCollector> {
    use hrafnix_expression_engine::prelude::ComputedItem;

    let Some(item) = parameters.get(key) else {
        let mut errors = MessageCollector::new();
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_parameter_missing",
            )
            .with_object_path(Path::new(key))
            .build(),
        );
        return Err(errors);
    };

    match item {
        ComputedItem::Float(value) | ComputedItem::FloatWithUnit { value, .. } => {
            ensure_finite(&[(key, *value)])?;
            Ok(*value)
        }
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "built_in_registry_parameter_invalid_type",
                )
                .with_object_path(Path::new(key))
                .build(),
            );
            Err(errors)
        }
    }
}

/// Extracts an evaluated boolean parameter from `parameters`.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `key` is missing or not a boolean.
pub(crate) fn extract_bool(
    parameters: &ParameterObjectComputedData,
    key: &str,
) -> Result<bool, MessageCollector> {
    use hrafnix_expression_engine::prelude::ComputedItem;

    let Some(item) = parameters.get(key) else {
        let mut errors = MessageCollector::new();
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_parameter_missing",
            )
            .with_object_path(Path::new(key))
            .build(),
        );
        return Err(errors);
    };

    match item {
        ComputedItem::Boolean(value) => Ok(*value),
        ComputedItem::Integer(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "built_in_registry_parameter_invalid_type",
                )
                .with_object_path(Path::new(key))
                .build(),
            );
            Err(errors)
        }
    }
}

/// Extracts an evaluated integer parameter from `parameters`.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `key` is missing or not an integer.
pub(crate) fn extract_integer(
    parameters: &ParameterObjectComputedData,
    key: &str,
) -> Result<i64, MessageCollector> {
    use hrafnix_expression_engine::prelude::ComputedItem;

    let Some(item) = parameters.get(key) else {
        let mut errors = MessageCollector::new();
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_parameter_missing",
            )
            .with_object_path(Path::new(key))
            .build(),
        );
        return Err(errors);
    };

    match item {
        ComputedItem::Integer(value) => Ok(*value),
        ComputedItem::Boolean(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "built_in_registry_parameter_invalid_type",
                )
                .with_object_path(Path::new(key))
                .build(),
            );
            Err(errors)
        }
    }
}

/// Extracts an evaluated string, choice identifier, or path parameter from `parameters`.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `key` is missing or not string-like.
pub(crate) fn extract_string(
    parameters: &ParameterObjectComputedData,
    key: &str,
) -> Result<String, MessageCollector> {
    use hrafnix_expression_engine::prelude::ComputedItem;

    let Some(item) = parameters.get(key) else {
        let mut errors = MessageCollector::new();
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_parameter_missing",
            )
            .with_object_path(Path::new(key))
            .build(),
        );
        return Err(errors);
    };

    match item {
        ComputedItem::String(value)
        | ComputedItem::Identifier(value)
        | ComputedItem::Path(value) => Ok(value.as_str().to_owned()),
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::Table(_)
        | ComputedItem::TableWithUnits(_)
        | ComputedItem::Unit(_) => {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "built_in_registry_parameter_invalid_type",
                )
                .with_object_path(Path::new(key))
                .build(),
            );
            Err(errors)
        }
    }
}

/// Extracts an evaluated numeric table's rows from `parameters`.
///
/// # Errors
///
/// Returns a [`MessageCollector`] if `key` is missing or not a table.
pub(crate) fn extract_table_rows(
    parameters: &ParameterObjectComputedData,
    key: &str,
) -> Result<Vec<Vec<f64>>, MessageCollector> {
    use hrafnix_expression_engine::prelude::ComputedItem;

    let Some(item) = parameters.get(key) else {
        let mut errors = MessageCollector::new();
        errors.push(
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
                "built_in_registry_parameter_missing",
            )
            .with_object_path(Path::new(key))
            .build(),
        );
        return Err(errors);
    };

    match item {
        ComputedItem::Table(table) => Ok(table.rows().to_vec()),
        ComputedItem::TableWithUnits(table) => Ok(table.rows().to_vec()),
        ComputedItem::Boolean(_)
        | ComputedItem::Integer(_)
        | ComputedItem::Float(_)
        | ComputedItem::FloatWithUnit { .. }
        | ComputedItem::String(_)
        | ComputedItem::Identifier(_)
        | ComputedItem::Path(_)
        | ComputedItem::Unit(_) => {
            let mut errors = MessageCollector::new();
            errors.push(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "built_in_registry_parameter_invalid_type",
                )
                .with_object_path(Path::new(key))
                .build(),
            );
            Err(errors)
        }
    }
}

/// Placeholder factory for built-in components whose simulation implementation is not yet available.
pub(crate) fn unimplemented_component(
    _parameters: &ParameterObjectComputedData,
    _variables: &VariableObjectComputedData,
    _ports: &ComponentPortBindings,
) -> Result<SimulationComponent, MessageCollector> {
    let mut errors = MessageCollector::new();
    errors.push(
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "built_in_registry_simulation_not_implemented",
        )
        .build(),
    );
    Err(errors)
}

/// Static metadata shared by a built-in component version.
#[derive(Debug)]
pub struct BuiltInComponentDefinition {
    /// Plugin, component identifier, and version of this definition.
    key: ConstBuiltinComponentKey,
    /// Human-readable name of this component version.
    display_name: &'static str,
    /// Human-readable description of this component version.
    description: &'static str,
    /// Functional category for browsing and search.
    category_key: ConstPaletteCategoryKey,
    /// Minimum Hrafnix version required to use this component.
    minimum_version: MinimumVersion,
    /// Compile-time parameter schema.
    parameters: ParameterObjectCompileTime,
    /// Compile-time expression-variable schema, not simulation state or results.
    variables: VariableObjectCompileTime,
    /// Icon for this component.
    icon: IconDefinition,
    /// Ports of the component.
    ports: &'static [PortDefinition],
    /// Factory constructing the runtime simulation component from evaluated parameters and variables.
    create_component: CreateComponentFn,
    /// Translation catalog keys for additional palette search terms.
    search_terms: &'static [&'static str],
    /// Advisory removal notice for the component or this version.
    deprecation: Option<ComponentDeprecation>,
    /// Declarative boolean constraints evaluated against parameters and variables.
    constraints: ConstraintObjectCompileTime,
    /// Optional Rust validator for structural checks that cannot be expressed declaratively.
    check_constraints: Option<ConstraintCheckFn>,
}

impl BuiltInComponentDefinition {
    /// Backing constructor for [`built_in_component_definition!`].
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub(crate) const fn __new(
        key: ConstBuiltinComponentKey,
        display_name: &'static str,
        description: &'static str,
        category_key: ConstPaletteCategoryKey,
        minimum_version: MinimumVersion,
        parameters: ParameterObjectCompileTime,
        variables: VariableObjectCompileTime,
        icon: IconDefinition,
        ports: &'static [PortDefinition],
        create_component: CreateComponentFn,
        search_terms: &'static [&'static str],
        deprecation: Option<ComponentDeprecation>,
        constraints: ConstraintObjectCompileTime,
        check_constraints: Option<ConstraintCheckFn>,
    ) -> Self {
        if let Some(notice) = deprecation {
            assert!(
                notice.removal_version().is_newer_than(minimum_version),
                "planned removal must be newer than the component's minimum Hrafnix version"
            );
        }
        Self {
            key,
            display_name,
            description,
            category_key,
            minimum_version,
            parameters,
            variables,
            icon,
            ports,
            create_component,
            search_terms,
            deprecation,
            constraints,
            check_constraints,
        }
    }

    /// Returns the plugin, component identifier, and version.
    #[must_use]
    pub const fn key(&self) -> ConstBuiltinComponentKey {
        self.key
    }

    /// Creates a domain snapshot of this built-in with its default parameter values.
    #[must_use]
    pub fn instantiate(
        &self,
        id: ComponentKey,
        position: Position,
        rotation: Rotation,
    ) -> ComponentInstance {
        let metadata = Metadata::new(
            self.display_name().into(),
            self.description().into(),
            "".into(),
            self.minimum_version(),
        );
        let ports = self
            .ports()
            .iter()
            .map(|port| {
                Port::new(
                    port.id().into(),
                    port.display_name().into(),
                    port.port_type(),
                    port.gui_metadata(),
                    port.required(),
                )
            })
            .collect();
        ComponentInstance::new(
            id,
            ComponentSource::Builtin {
                key: self.key().into(),
            },
            metadata,
            position,
            rotation,
            GuiMetadata::new(self.icon().dimensions(), Icon::Builtin),
            ports,
            ParameterObjectFrozen::new(self.parameters().into_definition()),
            self.variables().into_definition(),
            self.constraint_definition().into_owned(),
            Vec::new(),
        )
    }

    /// Returns the functional category, independent of the component's registry key.
    #[must_use]
    pub const fn category_key(&self) -> ConstPaletteCategoryKey {
        self.category_key
    }

    /// Returns translation catalog keys for additional palette search terms.
    #[must_use]
    pub const fn search_terms(&self) -> &'static [&'static str] {
        self.search_terms
    }

    /// Returns the advisory notice declared on this definition, if any.
    ///
    /// Notices are not inherited from other versions and do not change lookup, search, or execution.
    #[must_use]
    pub const fn deprecation(&self) -> Option<ComponentDeprecation> {
        self.deprecation
    }

    /// Returns the translation catalog keys for the palette path: plugin first, then category.
    #[must_use]
    pub fn palette_translation_keys(&self) -> (String, String) {
        (
            self.key.plugin().translation_key(),
            self.category_key.translation_key(),
        )
    }

    /// Returns the component display name.
    #[must_use]
    pub const fn display_name(&self) -> &'static str {
        self.display_name
    }

    /// Returns the component description.
    #[must_use]
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Returns the minimum Hrafnix version required to use this component.
    #[must_use]
    pub const fn minimum_version(&self) -> MinimumVersion {
        self.minimum_version
    }

    /// Returns the component parameters.
    #[must_use]
    pub const fn parameters(&self) -> ParameterObjectCompileTime {
        self.parameters
    }

    /// Returns the component's expression-variable schema.
    #[must_use]
    pub const fn variables(&self) -> VariableObjectCompileTime {
        self.variables
    }

    /// Returns the component icon.
    #[must_use]
    pub const fn icon(&self) -> IconDefinition {
        self.icon
    }

    /// Returns the component ports.
    #[must_use]
    pub const fn ports(&self) -> &'static [PortDefinition] {
        self.ports
    }

    /// Returns the component's declarative boolean constraints.
    #[must_use]
    pub const fn constraints(&self) -> ConstraintObjectCompileTime {
        self.constraints
    }

    /// Returns the runtime form of [`Self::constraints`].
    ///
    /// Registered definitions borrow a copy built once on first use; unregistered
    /// definitions build a new one.
    #[must_use]
    pub fn constraint_definition(&self) -> Cow<'static, ConstraintObjectDefinition> {
        registry::cached_constraint_definition(self).map_or_else(
            || Cow::Owned(self.constraints.into_definition()),
            Cow::Borrowed,
        )
    }

    /// Checks declarative and structural constraints using a fresh [`ExpressionEngine`].
    ///
    /// Components without constraints return an empty [`MessageCollector`].
    #[must_use]
    pub fn check_constraints(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
    ) -> MessageCollector {
        let engine = ExpressionEngine::new();
        self.check_constraints_with_engine(&engine, parameters, variables)
    }

    /// Checks declarative and structural constraints using the provided [`ExpressionEngine`].
    #[must_use]
    pub fn check_constraints_with_engine(
        &self,
        engine: &ExpressionEngine,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
    ) -> MessageCollector {
        let mut errors = MessageCollector::new();
        if !self.constraints.is_empty() {
            errors.extend(engine.evaluate_constraints(
                parameters,
                variables,
                &self.constraint_definition(),
                ConstraintMessages::TranslationKeys,
                &Path::new("constraints"),
            ));
        }
        if let Some(check) = self.check_constraints
            && let Err(structural_errors) = check(parameters, variables)
        {
            errors.extend(structural_errors);
        }
        errors
    }

    /// Creates the runtime [`SimulationComponent`] for this definition from evaluated
    /// parameters, variables, and pre-resolved port bindings.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageCollector`] if component construction fails or is not yet implemented.
    pub fn create_component(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
        ports: &ComponentPortBindings,
    ) -> Result<SimulationComponent, MessageCollector> {
        (self.create_component)(parameters, variables, ports)
    }
}

/// Creates a [`BuiltInComponentDefinition`] from a component's static metadata.
///
/// Expansion is wrapped in a `const` block, so every argument must be a const-compatible
/// (`'static`) expression. The definition is validated at compile time even when the
/// result is bound with a plain `let` instead of `const`.
///
/// # Syntax
/// ```text
/// built_in_component_definition!(
///     key,
///     display_name,
///     description,
///     category = category_identifier,
///     minimum_version,
///     parameters,
///     variables,
///     icon,
///     ports,
///     create_component = factory_fn,
///     // Optional:
///     search_terms = ["palette_search_example"],
///     deprecation = ComponentDeprecation::new(
///         DeprecationScope::Version,
///         "The newer version fixes rounding errors.",
///         MinimumVersion::new(0, 3),
///         "Upgrade to version 2.",
///         Some(builtin_component_key!("example", "component", 2)),
///     ),
///     check_constraints = validator_fn,
/// )
/// ```
///
/// # Arguments
/// - `key`: [`ConstBuiltinComponentKey`] containing the plugin, component identifier,
///   and `u32` version, constructed with `hrafnix_keys::builtin_component_key!`.
/// - `display_name`: `&'static str` human-readable display name of this version.
/// - `description`: `&'static str` describing this component version.
/// - `category = ...`: a validated category identifier scoped to the component's plugin.
/// - `minimum_version`: [`MinimumVersion`] required to use this component,
///   independent of its registry key's version.
/// - `parameters`: [`ParameterObjectCompileTime`] schema for user-configurable values.
/// - `variables`: [`VariableObjectCompileTime`] schema for expressions evaluated
///   using globals and computed parameters, not simulation state or results.
/// - `icon`: [`IconDefinition`] describing the component's image and dimensions.
/// - `ports`: an array expression or `&'static [PortDefinition]` containing the
///   component's ports. Port identifiers must be unique and port locations must
///   fit within `icon.dimensions()`.
/// - `create_component = ...`: [`CreateComponentFn`] constructing the runtime
///   [`SimulationComponent`] from evaluated parameters and variables.
/// - `search_terms = [...]` (optional): translation keys for additional search terms.
///   Defaults to an empty array.
/// - `deprecation = ...` (optional): a [`ComponentDeprecation`] notice for the component
///   or this version. The removal release must be newer than `minimum_version`.
/// - `constraints = [...]` (optional): `ConstraintCompileTime` boolean expressions over
///   parameters and variables, each with a translation key reported when it is `false`.
///   Defaults to an empty array.
/// - `check_constraints = ...` (optional): [`ConstraintCheckFn`] for structural checks
///   that cannot be expressed declaratively.
///
/// # Examples
/// ```text
/// static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
///     builtin_component_key!("builtin", "adder", 1),
///     "Adder",
///     "Adds two scalar input values.",
///     category = "math",
///     MinimumVersion::new(0, 1),
///     const_parameter_object!(&[]),
///     const_variable_object!([]),
///     icon_definition!("<svg></svg>", (32, 32)),
///     [port_definition!(
///         "input",
///         "Input",
///         PortType::Input(SignalKind::Scalar),
///         (0, 16),
///         true,
///     )],
///     create_component = unimplemented_component,
/// );
///
/// assert_eq!(DEFINITION.key(), builtin_component_key!("builtin", "adder", 1));
/// assert_eq!(DEFINITION.display_name(), "Adder");
/// assert_eq!(DEFINITION.description(), "Adds two scalar input values.");
/// assert_eq!(DEFINITION.ports().len(), 1);
/// ```
macro_rules! built_in_component_definition {
    (
        $key:expr,
        $display_name:expr,
        $description:expr,
        category = $category:expr,
        $minimum_version:expr,
        $parameters:expr,
        $variables:expr,
        $icon:expr,
        [$($port:expr),* $(,)?],
        create_component = $create_component:expr
        $(, search_terms = [$($search_term:expr),* $(,)?])?
        $(, deprecation = $deprecation:expr)?
        $(, constraints = [$($constraint:expr),* $(,)?])?
        $(, check_constraints = $check_constraints:expr)? $(,)?
    ) => {
        built_in_component_definition!(
            $key,
            $display_name,
            $description,
            category = $category,
            $minimum_version,
            $parameters,
            $variables,
            $icon,
            &[$($port),*],
            create_component = $create_component
            $(, search_terms = [$($search_term),*])?
            $(, deprecation = $deprecation)?
            $(, constraints = [$($constraint),*])?
            $(, check_constraints = $check_constraints)?,
        )
    };
    (
        $key:expr,
        $display_name:expr,
        $description:expr,
        category = $category:expr,
        $minimum_version:expr,
        $parameters:expr,
        $variables:expr,
        $icon:expr,
        $ports:expr,
        create_component = $create_component:expr
        $(, search_terms = [$($search_term:expr),* $(,)?])?
        $(, deprecation = $deprecation:expr)?
        $(, constraints = [$($constraint:expr),* $(,)?])?
        $(, check_constraints = $check_constraints:expr)? $(,)?
    ) => {
        const {
            use $crate::definitions::built_in_component_definition::{
                BuiltInComponentDefinition, ConstraintCheckFn, CreateComponentFn,
            };
            use $crate::definitions::component_deprecation::ComponentDeprecation;
            use $crate::definitions::icon_definition::IconDefinition;
            use $crate::definitions::port_definition::PortDefinition;
            use ::hrafnix_datastore::compile_time::ConstraintObjectCompileTime;

            let key: ::hrafnix_keys::ConstBuiltinComponentKey = $key;
            let category_key = ::hrafnix_keys::ConstPaletteCategoryKey::new(
                key.plugin(),
                ::hrafnix_keys::component_key!($category),
            );
            let icon: IconDefinition = $icon;
            let dimensions = icon.dimensions();
            let ports: &'static [PortDefinition] = $ports;
            let create_component: CreateComponentFn = $create_component;
            let deprecation = {
                let value: Option<ComponentDeprecation> = None;
                $(
                    let _ = value;
                    let value = Some($deprecation);
                )?
                value
            };
            let constraints: ConstraintObjectCompileTime = {
                #[allow(clippy::disallowed_methods)]
                ConstraintObjectCompileTime::__new(&[$($($constraint),*)?])
            };
            let check_constraints: Option<ConstraintCheckFn> = {
                let value: Option<ConstraintCheckFn> = None;
                $(
                    let _ = value;
                    let value: Option<ConstraintCheckFn> = Some($check_constraints);
                )?
                value
            };
            let mut unchecked = ports;
            while let [port, remaining @ ..] = unchecked {
                let location = port.gui_metadata().location();
                assert!(
                    location.x() <= dimensions.width(),
                    "BuiltInComponentDefinition port x coordinate must not exceed icon width"
                );
                assert!(
                    location.y() <= dimensions.height(),
                    "BuiltInComponentDefinition port y coordinate must not exceed icon height"
                );
                let mut candidates = remaining;
                while let [candidate, rest @ ..] = candidates {
                    let mut left = port.id().as_str().as_bytes();
                    let mut right = candidate.id().as_str().as_bytes();
                    let equal = loop {
                        match (left, right) {
                            ([], []) => break true,
                            ([left_byte, left_rest @ ..], [right_byte, right_rest @ ..]) => {
                                if *left_byte != *right_byte {
                                    break false;
                                }
                                left = left_rest;
                                right = right_rest;
                            }
                            _ => break false,
                        }
                    };
                    assert!(!equal, "BuiltInComponentDefinition port ids must be unique");
                    candidates = rest;
                }
                unchecked = remaining;
            }

            #[allow(clippy::disallowed_methods)]
            BuiltInComponentDefinition::__new(
                key,
                $display_name,
                $description,
                category_key,
                $minimum_version,
                $parameters,
                $variables,
                icon,
                ports,
                create_component,
                &[$($($search_term),*)?],
                deprecation,
                constraints,
                check_constraints,
            )
        }
    };
}
pub(crate) use built_in_component_definition;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definitions::icon_definition::icon_definition;
    use crate::definitions::port_definition::port_definition;
    use hrafnix_domain::port::{PortType, SignalKind};
    use hrafnix_keys::builtin_component_key;

    static PORTS: &[PortDefinition] = &[
        port_definition!(
            "input",
            "Input",
            PortType::Input(SignalKind::Scalar),
            (0, 16),
            true
        ),
        port_definition!(
            "output",
            "Output",
            PortType::Output(SignalKind::Scalar),
            (32, 16),
            false
        ),
    ];

    static V1_DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
        builtin_component_key!("builtin", "example", 1),
        "Version one",
        "An example built-in component.",
        category = "math",
        MinimumVersion::new(0, 1),
        hrafnix_datastore::const_parameter_object!(&[]),
        hrafnix_datastore::const_variable_object!([]),
        icon_definition!("<svg></svg>", (32, 32)),
        PORTS,
        create_component = unimplemented_component,
    );

    #[test]
    fn definition_exposes_its_metadata() {
        let definition = &V1_DEFINITION;

        assert_eq!(
            definition.key(),
            builtin_component_key!("builtin", "example", 1)
        );
        assert_eq!(definition.display_name(), "Version one");
        assert_eq!(
            definition.category_key(),
            hrafnix_keys::palette_category_key!("builtin", "math")
        );
        assert_eq!(definition.description(), "An example built-in component.");
        assert_eq!(definition.minimum_version(), MinimumVersion::new(0, 1));
        assert_eq!(definition.parameters().count(), 0);
        assert_eq!(definition.variables().count(), 0);
        assert_eq!(definition.icon().svg_image(), "<svg></svg>");
        assert_eq!(definition.ports().len(), 2);
        assert_eq!(definition.deprecation(), None);
    }

    #[test]
    fn deprecation_records_migration_guidance_and_stays_local_to_the_definition() {
        use crate::prelude::DeprecationScope;

        const REPLACEMENT: ConstBuiltinComponentKey =
            builtin_component_key!("builtin", "example", 1);

        macro_rules! example_definition {
            ($version:expr, $notice:expr) => {
                built_in_component_definition!(
                    builtin_component_key!("builtin", "example", $version),
                    "Example",
                    "An example with a planned removal.",
                    category = "math",
                    MinimumVersion::new(0, 1),
                    hrafnix_datastore::const_parameter_object!([]),
                    hrafnix_datastore::const_variable_object!([]),
                    icon_definition!("<svg></svg>", (32, 32)),
                    [],
                    create_component = unimplemented_component,
                    deprecation = $notice,
                )
            };
        }

        let version = example_definition!(
            2,
            ComponentDeprecation::new(
                DeprecationScope::Version,
                "This version was superseded.",
                MinimumVersion::new(0, 3),
                "Switch to the supported version.",
                Some(REPLACEMENT),
            )
        );
        let notice = version.deprecation().unwrap();
        assert_eq!(notice.scope(), DeprecationScope::Version);
        assert_eq!(notice.reason(), "This version was superseded.");
        assert_eq!(notice.removal_version(), MinimumVersion::new(0, 3));
        assert_eq!(
            notice.suggested_action(),
            "Switch to the supported version."
        );
        assert_eq!(notice.suggested_component(), Some(REPLACEMENT));

        let component = example_definition!(
            3,
            ComponentDeprecation::new(
                DeprecationScope::Component,
                "The component is no longer maintained.",
                MinimumVersion::new(1, 0),
                "Remove it from the model.",
                None,
            )
        );
        let notice = component.deprecation().unwrap();
        assert_eq!(notice.scope(), DeprecationScope::Component);
        assert_eq!(notice.removal_version(), MinimumVersion::new(1, 0));
        assert_eq!(notice.suggested_component(), None);
        assert_eq!(V1_DEFINITION.key(), REPLACEMENT);
        assert_eq!(V1_DEFINITION.deprecation(), None);
    }

    #[test]
    fn definitions_preserve_full_width_versions_and_plugin_keys() {
        static DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("example_plugin", "example", u32::MAX),
            "Latest",
            "A component with a full-width version.",
            category = "math",
            MinimumVersion::new(u16::MAX, u16::MAX),
            hrafnix_datastore::const_parameter_object!([]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
        );

        assert_eq!(
            DEFINITION.key(),
            builtin_component_key!("example_plugin", "example", u32::MAX)
        );
        let runtime_key: hrafnix_keys::BuiltinComponentKey = DEFINITION.key().into();
        assert_eq!(runtime_key, DEFINITION.key());
        assert_eq!(runtime_key.version(), u32::MAX);
        assert_eq!(
            DEFINITION.minimum_version(),
            MinimumVersion::new(u16::MAX, u16::MAX)
        );
    }

    fn number(item: Option<&hrafnix_expression_engine::prelude::ComputedItem>) -> f64 {
        let Some(hrafnix_expression_engine::prelude::ComputedItem::Float(value)) = item else {
            panic!("the check must receive evaluated numbers");
        };
        *value
    }

    fn check_nonzero_denominators(
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
    ) -> Result<(), MessageCollector> {
        let a = number(parameters.get("p_a"));
        let b = number(parameters.get("p_b"));
        let difference = number(variables.get("v_difference"));
        let mut errors = MessageCollector::new();
        for denominator in [std::ops::Add::add(a, b), difference] {
            if denominator == 0.0 {
                errors.push(
                    hrafnix_message::message::MessageBuilder::new(
                        hrafnix_message::message::MessageLevel::Error,
                        hrafnix_message::message::MessageCategory::Component,
                        "expression_engine_evaluation_division_by_zero",
                    )
                    .build(),
                );
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    #[test]
    fn check_constraints_defaults_to_accepting_values_and_runs_custom_validators() {
        use hrafnix_datastore::editable::ItemEditable;
        use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
        use hrafnix_datastore::{const_item, const_number};
        use hrafnix_expression_engine::prelude::{
            ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
        };

        static CHECKED_DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("builtin", "checked", 1),
            "Checked",
            "Checks relationships between evaluated values.",
            category = "math",
            MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([
                (
                    "p_a",
                    const_item!(number = const_number!("A", default = "1.0"))
                ),
                (
                    "p_b",
                    const_item!(number = const_number!("B", default = "2.0"))
                ),
            ]),
            hrafnix_datastore::const_variable_object!([(
                "v_difference",
                const_item!(number = const_number!("Difference", default = "p_a - p_b")),
            )]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = unimplemented_component,
            check_constraints = check_nonzero_denominators,
        );

        let engine = ExpressionEngine::new();
        let evaluate = |a: &str, b: &str| {
            let mut parameters =
                ParameterObjectFrozen::new(CHECKED_DEFINITION.parameters().into_definition())
                    .thaw();
            for (key, expression) in [("p_a", a), ("p_b", b)] {
                parameters
                    .edit_item(key, |item| {
                        let ItemEditable::Number(number) = item else {
                            panic!("expected a number parameter");
                        };
                        number.set(expression);
                        Ok(())
                    })
                    .unwrap();
            }
            let variables =
                VariableObjectFrozen::new(CHECKED_DEFINITION.variables().into_definition());
            let (parameters, messages) =
                engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters.freeze()));
            assert!(messages.is_empty(), "{messages:?}");
            let (variables, messages) =
                engine.evaluate_variables(&parameters, &VariableObjectInputData::new(&variables));
            assert!(messages.is_empty(), "{messages:?}");
            (parameters, variables)
        };

        let (parameters, variables) = evaluate("1.0", "2.0");
        assert!(
            V1_DEFINITION
                .check_constraints(&parameters, &variables)
                .is_empty()
        );
        assert!(
            CHECKED_DEFINITION
                .check_constraints(&parameters, &variables)
                .is_empty()
        );

        for (a, b, expected_count) in [("1.0", "-1.0", 1), ("0.0", "-0.0", 2), ("2.0", "2.0", 1)] {
            let (parameters, variables) = evaluate(a, b);
            let errors = CHECKED_DEFINITION.check_constraints(&parameters, &variables);
            assert_eq!(errors.len(), 1, "expected exactly one distinct diagnostic");
            let error = errors.first().unwrap();
            assert_eq!(error.occurrence_count(), expected_count);
            assert_eq!(
                error.translate_data().message_key(),
                "expression_engine_evaluation_division_by_zero"
            );
        }
    }

    #[test]
    fn create_component_invokes_declared_factory_and_reports_unimplemented() {
        use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
        use hrafnix_datastore::{const_item, const_number};
        use hrafnix_expression_engine::prelude::{
            ExpressionEngine, ParameterObjectInputData, VariableObjectInputData,
        };
        use hrafnix_simulation_types::{
            PortData, SignalComponent, SimulationComponentKind, SimulationContext,
        };

        #[derive(Debug)]
        struct TestGain {
            gain: f64,
        }

        impl SignalComponent for TestGain {
            fn initialize(
                &mut self,
                _context: &SimulationContext,
                _ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                Ok(())
            }

            fn simulate_one_timestep(
                &mut self,
                _context: &SimulationContext,
                _ports: &mut PortData<'_>,
            ) -> Result<(), MessageCollector> {
                let _ = self.gain;
                Ok(())
            }
        }

        fn create_test_gain(
            parameters: &ParameterObjectComputedData,
            _variables: &VariableObjectComputedData,
            _ports: &ComponentPortBindings,
        ) -> Result<SimulationComponent, MessageCollector> {
            let gain = number(parameters.get("p_gain"));
            Ok(SimulationComponent::from_signal(TestGain { gain }))
        }

        static IMPLEMENTED_DEFINITION: BuiltInComponentDefinition = built_in_component_definition!(
            builtin_component_key!("builtin", "test_gain", 1),
            "Test Gain",
            "Constructs a signal component from computed parameters.",
            category = "math",
            MinimumVersion::new(0, 1),
            hrafnix_datastore::const_parameter_object!([(
                "p_gain",
                const_item!(number = const_number!("Gain", default = "2.5")),
            )]),
            hrafnix_datastore::const_variable_object!([]),
            icon_definition!("<svg></svg>", (32, 32)),
            [],
            create_component = create_test_gain,
        );

        let engine = ExpressionEngine::new();
        let parameters =
            ParameterObjectFrozen::new(IMPLEMENTED_DEFINITION.parameters().into_definition());
        let variables =
            VariableObjectFrozen::new(IMPLEMENTED_DEFINITION.variables().into_definition());
        let (parameters, messages) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters));
        assert!(messages.is_empty(), "{messages:?}");
        let (variables, messages) =
            engine.evaluate_variables(&parameters, &VariableObjectInputData::new(&variables));
        assert!(messages.is_empty(), "{messages:?}");

        let ports = ComponentPortBindings::new();
        let component = IMPLEMENTED_DEFINITION
            .create_component(&parameters, &variables, &ports)
            .unwrap();
        assert_eq!(component.kind(), SimulationComponentKind::Signal);

        let errors = V1_DEFINITION
            .create_component(&parameters, &variables, &ports)
            .unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors.first().unwrap().translate_data().message_key(),
            "built_in_registry_simulation_not_implemented"
        );
    }

    #[test]
    #[allow(clippy::unwrap_used)]
    fn extract_bool_handles_valid_missing_and_wrong_type() {
        use hrafnix_datastore::frozen::ParameterObjectFrozen;
        use hrafnix_datastore::{const_boolean, const_item, const_number};
        use hrafnix_expression_engine::prelude::{ExpressionEngine, ParameterObjectInputData};

        let params_def = hrafnix_datastore::const_parameter_object!([
            (
                "p_enabled",
                const_item!(boolean = const_boolean!("Enabled", default = true)),
            ),
            (
                "p_gain",
                const_item!(number = const_number!("Gain", default = "1.0")),
            ),
        ]);
        let engine = ExpressionEngine::new();
        let frozen = ParameterObjectFrozen::new(params_def.into_definition());
        let (computed, messages) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&frozen));
        assert!(messages.is_empty(), "{messages:?}");

        assert!(extract_bool(&computed, "p_enabled").unwrap());

        let missing = extract_bool(&computed, "p_missing").unwrap_err();
        assert_eq!(missing.len(), 1);
        assert_eq!(
            missing.first().unwrap().translate_data().message_key(),
            "built_in_registry_parameter_missing"
        );

        let wrong_type = extract_bool(&computed, "p_gain").unwrap_err();
        assert_eq!(wrong_type.len(), 1);
        assert_eq!(
            wrong_type.first().unwrap().translate_data().message_key(),
            "built_in_registry_parameter_invalid_type"
        );
    }
}
