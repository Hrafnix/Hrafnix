use crate::evaluation::expression::evaluator::{evaluate_boolean_expression, evaluator};
use crate::evaluation::expression::function_definition::{FunctionDefinition, FunctionDefinitions};
use crate::evaluation::expression::function_definitions_default::default_function_definitions;
use crate::evaluation::expression::globals_default::default_globals;
use crate::expression::ast::ast_helper::string_to_expression;
use crate::expression::requirements::MissingRequirements;
use crate::{
    GlobalObjectComputedData, GlobalObjectInputData, ParameterObjectComputedData,
    ParameterObjectInputData, VariableObjectComputedData, VariableObjectInputData,
};
use hrafnix_datastore::definition::ConstraintObjectDefinition;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_shareable_string::ShareableString;
use std::collections::{BTreeMap, HashSet};

/// Selects how a failed constraint's `message` is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintMessages {
    /// `message` is a registered translation key, used directly as the diagnostic key.
    TranslationKeys,
    /// `message` is author-written text, reported through
    /// `expression_engine_evaluation_constraint_failed` as the `message` parameter.
    Text,
}

/// The `Engine` struct represents the core evaluation engine for processing expressions. It is designed to handle various types of expressions and provide a framework for evaluating them efficiently.
/// The engine can be extended with additional features and optimizations as needed.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionEngine {
    /// The pre-evaluated global computed data shared across all evaluations.
    globals: GlobalObjectComputedData,
    /// The registered callable functions available during expression evaluation.
    functions: FunctionDefinitions,
}

impl Default for ExpressionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ExpressionEngine {
    /// Creates a new instance of the `Engine`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            globals: default_globals(),
            functions: default_function_definitions(),
        }
    }

    /// Registers a callable function that can be invoked from within an expression
    /// using the syntax `name(arg, ...)`.
    ///
    /// Registering a function with a name that already exists replaces the previous
    /// definition.
    ///
    /// # Errors
    ///
    /// Returns an error if `func`'s name is empty or only whitespace.
    pub fn register_function(&mut self, func: FunctionDefinition) -> Result<(), Message> {
        if func.name().as_str().trim().is_empty() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_function_name_empty",
            )
            .build());
        }

        self.functions.insert(func);
        Ok(())
    }

    /// Evaluates the provided global input data and updates the engine's state with the computed results.
    ///
    /// Returns every error and warning encountered while evaluating `globals`, grouping identical
    /// diagnostics by occurrence count. The engine's globals are replaced only when no errors occur.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use = "evaluation messages report errors and warnings"]
    pub fn evaluate_globals(&mut self, globals: &GlobalObjectInputData) -> MessageCollector {
        let default_globals = default_globals();
        let (computed_data, messages) =
            evaluator(default_globals.data(), &self.functions, globals.data());

        if !messages.has_errors() {
            let mut data = default_globals.data().clone();
            data.extend(computed_data);
            self.globals = GlobalObjectComputedData::new(data);
        }

        messages
    }

    /// Evaluates the provided parameters against the engine's current global state.
    ///
    /// Returns the computed values for every parameter that evaluated successfully, along with
    /// every error and warning, grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use]
    pub fn evaluate_parameters(
        &self,
        parameters: &ParameterObjectInputData,
    ) -> (ParameterObjectComputedData, MessageCollector) {
        let (computed_data, messages) =
            evaluator(self.globals.data(), &self.functions, parameters.data());
        (ParameterObjectComputedData::new(computed_data), messages)
    }

    /// Evaluates the provided variables against the engine's current global state.
    ///
    /// Returns the computed values for every variable that evaluated successfully, along with
    /// every error and warning, grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use]
    pub fn evaluate_variables(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectInputData,
    ) -> (VariableObjectComputedData, MessageCollector) {
        if variables.data().is_empty() {
            return (
                VariableObjectComputedData::new(BTreeMap::new()),
                MessageCollector::new(),
            );
        }
        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());

        let (computed_data, messages) = evaluator(&data, &self.functions, variables.data());
        (VariableObjectComputedData::new(computed_data), messages)
    }

    /// Extends the engine's global state with the provided parameters, variables, and global input data.
    /// This method evaluates the provided data and updates the engine's state accordingly.
    ///
    /// Returns every error and warning encountered while evaluating `globals`, grouping identical
    /// diagnostics by occurrence count. The engine's globals are extended only when no errors occur.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use = "evaluation messages report errors and warnings"]
    pub fn extend_globals(
        &mut self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
        globals: &GlobalObjectInputData,
    ) -> MessageCollector {
        if globals.data().is_empty() {
            return MessageCollector::new();
        }
        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());
        data.extend(variables.data().clone());

        let (computed_data, messages) = evaluator(&data, &self.functions, globals.data());

        if !messages.has_errors() {
            self.globals
                .extend(GlobalObjectComputedData::new(computed_data));
        }
        messages
    }

    /// Evaluates the provided child parameters against the engine's current global state, parameters, and variables.
    ///
    /// Returns the computed values for every child parameter that evaluated successfully, along
    /// with every error and warning, grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use]
    pub fn evaluate_child_parameters(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
        child_parameters: &ParameterObjectInputData,
    ) -> (ParameterObjectComputedData, MessageCollector) {
        if child_parameters.data().is_empty() {
            return (
                ParameterObjectComputedData::new(BTreeMap::new()),
                MessageCollector::new(),
            );
        }
        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());
        data.extend(variables.data().clone());

        let (computed_data, messages) = evaluator(&data, &self.functions, child_parameters.data());
        (ParameterObjectComputedData::new(computed_data), messages)
    }

    /// Evaluates declarative boolean constraints against the engine's globals, evaluated
    /// parameters, and evaluated variables.
    ///
    /// Every diagnostic uses [`MessageCategory::Constraint`] and the item path
    /// `<item_path>/<index>` of the constraint that produced it. A constraint whose expression
    /// evaluates to `false` is reported according to `messages`, with the failing expression as
    /// the `expression` parameter and extra detail. Parse, evaluation, or non-boolean type
    /// errors keep their original diagnostic.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use = "evaluation messages report errors and warnings"]
    pub fn evaluate_constraints(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
        constraints: &ConstraintObjectDefinition,
        messages: ConstraintMessages,
        item_path: &Path,
    ) -> MessageCollector {
        if constraints.is_empty() {
            return MessageCollector::new();
        }
        if parameters.data().is_empty() && variables.data().is_empty() {
            return self.evaluate_constraints_with_data(
                self.globals.data(),
                constraints,
                messages,
                item_path,
            );
        }

        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());
        data.extend(variables.data().clone());
        self.evaluate_constraints_with_data(&data, constraints, messages, item_path)
    }

    /// Evaluates declarative boolean constraints against only the engine's globals.
    ///
    /// Every diagnostic uses [`MessageCategory::Constraint`] and the item path
    /// `<item_path>/<index>` of the constraint that produced it. A constraint whose expression
    /// evaluates to `false` is reported according to `messages`, with the failing expression as
    /// the `expression` parameter and extra detail. Parse, evaluation, or non-boolean type
    /// errors keep their original diagnostic.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    #[must_use = "evaluation messages report errors and warnings"]
    pub fn evaluate_global_constraints(
        &self,
        constraints: &ConstraintObjectDefinition,
        messages: ConstraintMessages,
        item_path: &Path,
    ) -> MessageCollector {
        if constraints.is_empty() {
            return MessageCollector::new();
        }
        self.evaluate_constraints_with_data(self.globals.data(), constraints, messages, item_path)
    }

    /// Evaluates declarative boolean constraints against a prebuilt evaluation scope.
    fn evaluate_constraints_with_data(
        &self,
        data: &BTreeMap<ShareableString, crate::ComputedItem>,
        constraints: &ConstraintObjectDefinition,
        messages: ConstraintMessages,
        item_path: &Path,
    ) -> MessageCollector {
        let mut errors = MessageCollector::new();
        for (index, constraint) in constraints.iter().enumerate() {
            let builder =
                match evaluate_boolean_expression(data, &self.functions, constraint.expression()) {
                    Ok(true) => continue,
                    Ok(false) => match messages {
                        ConstraintMessages::TranslationKeys => MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Constraint,
                            constraint.message().clone(),
                        ),
                        ConstraintMessages::Text => MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Constraint,
                            "expression_engine_evaluation_constraint_failed",
                        )
                        .with_param("message", constraint.message().clone()),
                    }
                    .with_param("expression", constraint.expression().clone())
                    .with_extra_detail(constraint.expression().clone()),
                    Err(error) => error
                        .into_builder()
                        .with_category(MessageCategory::Constraint),
                };
            errors.push(
                builder
                    .with_item_path(item_path.clone().with_segment(index.to_string()))
                    .build(),
            );
        }

        errors
    }

    /// Checks for missing requirements in the provided expression based on the current state of the engine.
    /// It verifies if all required globals, parameters, variables, and functions are present.
    ///
    /// For indexed references, checks that the parent exists and collects any
    /// globals, parameters, variables, or functions used in the indices without
    /// evaluating them. Unprefixed index names and quoted strings are treated as
    /// literals. Index validity is checked during evaluation.
    ///
    /// # Errors
    ///
    /// Returns an error if any required global, parameter, variable, or function is missing.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn check_missing_requirements(
        &self,
        parameters: Option<&ParameterObjectInputData>,
        variables: Option<&VariableObjectInputData>,
        new_globals: Option<&GlobalObjectInputData>,
        expression: &ShareableString,
    ) -> Result<(), MessageCollector> {
        let mut item_keys: HashSet<ShareableString> = self.globals.data().keys().cloned().collect();

        if let Some(parameters) = parameters {
            item_keys.extend(parameters.data().keys().cloned());
        }
        if let Some(variables) = variables {
            item_keys.extend(variables.data().keys().cloned());
        }
        if let Some(globals) = new_globals {
            item_keys.extend(globals.data().keys().cloned());
        }

        let function_keys: HashSet<ShareableString> = self.functions.keys().cloned().collect();

        let expression = string_to_expression(expression)?;

        let missing_requirements =
            MissingRequirements::new(&expression, &item_keys, &function_keys);

        if !missing_requirements.missing_requirements_exist() {
            return Ok(());
        }

        let mut errors = MessageCollector::new();

        if missing_requirements.missing_globals() {
            for global in missing_requirements.globals() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_global",
                    )
                    .with_param("global", global)
                    .build(),
                );
            }
        }

        if missing_requirements.missing_parameters() {
            for parameter in missing_requirements.parameters() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_parameter",
                    )
                    .with_param("parameter", parameter)
                    .build(),
                );
            }
        }

        if missing_requirements.missing_variables() {
            for variable in missing_requirements.variables() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_variable",
                    )
                    .with_param("variable", variable)
                    .build(),
                );
            }
        }

        if missing_requirements.missing_functions() {
            for function in missing_requirements.functions() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_function",
                    )
                    .with_param("function", function)
                    .build(),
                );
            }
        }

        Err(errors)
    }

    /// Returns a reference to the global computed data of the engine.
    #[must_use]
    pub const fn globals(&self) -> &GlobalObjectComputedData {
        &self.globals
    }

    /// Returns a reference to the registered function definitions of the engine.
    #[must_use]
    pub const fn functions(&self) -> &FunctionDefinitions {
        &self.functions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_datastore::definition::{
        ConstraintDefinition, NumberDefinition, ParameterObjectDefinition, VariableObjectDefinition,
    };
    use hrafnix_datastore::frozen::{ParameterObjectFrozen, VariableObjectFrozen};
    use hrafnix_keys::{parameter_key, variable_key};

    #[test]
    fn evaluate_constraints_accepts_passing_and_reports_failing_constraints() {
        let engine = ExpressionEngine::new();
        let parameters = ParameterObjectFrozen::new(
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_min"),
                    NumberDefinition::new_with_default("Min", "5.0"),
                )
                .with(
                    parameter_key!("p_max"),
                    NumberDefinition::new_with_default("Max", "2.0"),
                )
                .finish(),
        );
        let variables = VariableObjectFrozen::new(
            VariableObjectDefinition::builder()
                .with(
                    variable_key!("v_sum"),
                    NumberDefinition::new_with_default("Sum", "p_min + p_max"),
                )
                .finish(),
        );
        let (computed_parameters, parameter_messages) =
            engine.evaluate_parameters(&ParameterObjectInputData::new(&parameters));
        assert!(parameter_messages.is_empty());
        let (computed_variables, variable_messages) = engine.evaluate_variables(
            &computed_parameters,
            &VariableObjectInputData::new(&variables),
        );
        assert!(variable_messages.is_empty());

        let passing = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new(
                "v_sum > 0.0",
                "sum_must_be_positive",
            ))
            .finish();
        assert!(
            engine
                .evaluate_constraints(
                    &computed_parameters,
                    &computed_variables,
                    &passing,
                    ConstraintMessages::TranslationKeys,
                    &Path::new("constraints"),
                )
                .is_empty()
        );

        let failing = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new(
                "p_min <= p_max",
                "min_exceeds_max",
            ))
            .with(ConstraintDefinition::new("p_min + p_max", "non_boolean"))
            .finish();
        let errors = engine.evaluate_constraints(
            &computed_parameters,
            &computed_variables,
            &failing,
            ConstraintMessages::TranslationKeys,
            &Path::new("global_settings").with_segment("constraints"),
        );
        let keys: Vec<_> = errors
            .iter()
            .map(|msg| msg.translate_data().message_key().as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "min_exceeds_max",
                "expression_engine_evaluation_constraint_must_be_boolean",
            ]
        );
        assert!(
            errors
                .iter()
                .all(|msg| msg.category() == MessageCategory::Constraint)
        );
        let item_paths: Vec<_> = errors
            .iter()
            .map(|msg| msg.item_path().map(ToString::to_string))
            .collect();
        assert_eq!(
            item_paths,
            vec![
                Some("global_settings/constraints/0".to_owned()),
                Some("global_settings/constraints/1".to_owned())
            ]
        );
        let violation = errors.first().unwrap();
        assert_eq!(
            violation.translate_data().message_params()["expression"],
            "p_min <= p_max"
        );
        assert_eq!(
            violation.extra_detail().map(ShareableString::as_str),
            Some("p_min <= p_max")
        );

        let text = ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new(
                "p_min <= p_max",
                "Minimum must not exceed maximum.",
            ))
            .finish();
        let errors = engine.evaluate_constraints(
            &computed_parameters,
            &computed_variables,
            &text,
            ConstraintMessages::Text,
            &Path::new("constraints"),
        );
        let violation = errors.first().unwrap();
        assert_eq!(violation.category(), MessageCategory::Constraint);
        assert_eq!(
            violation.translate_data().message_key().as_str(),
            "expression_engine_evaluation_constraint_failed"
        );
        assert_eq!(
            violation.translate_data().message_params()["message"],
            "Minimum must not exceed maximum."
        );
    }
}
